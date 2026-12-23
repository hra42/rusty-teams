//! Fork: macOS self-update, modelled on Zed's. The release `.app` zip comes from this
//! fork's GitHub releases (`release_feed`), is checked against GitHub's sha256 digest,
//! then must be notarized and signed by the same team with the same bundle id as the
//! running app. Installing `rsync`s it over the running bundle in place, so the path,
//! Dock and Login Items entries stay, and relaunches once this process has exited.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use gpui_kit::{App, Task};

use crate::release_feed::{self, AvailableUpdate};
use crate::release_signature;

/// Upstream has its own macOS updater (`updater::install_and_relaunch`), without a notarization
/// or team check. It stays off here.
pub const REPLACES_UPSTREAM: bool = true;

const STAGING_PREFIX: &str = "burrow-update-";

/// The downloaded and verified `.app`, waiting for "Restart now".
static STAGED: Mutex<Option<Staged>> = Mutex::new(None);

struct Staged {
    tag: String,
    app: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Signature {
    identifier: String,
    team: String,
}

/// The `.app` that holds `exe`, when it sits in `X.app/Contents/MacOS/`.
fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let shaped = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    shaped.then(|| bundle.to_owned())
}

pub fn running_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    bundle_of(&exe)
}

/// `Identifier=` and `TeamIdentifier=` from `codesign -dv`. Ad-hoc and unsigned
/// builds have no team, so they never update themselves.
fn parse_signature(details: &str) -> Option<Signature> {
    let field = |name: &str| {
        details
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
            .filter(|value| !value.is_empty() && *value != "not set")
            .map(str::to_owned)
    };
    Some(Signature {
        identifier: field("Identifier=")?,
        team: field("TeamIdentifier=")?,
    })
}

fn signature(app: &Path) -> Option<Signature> {
    let output = Command::new("/usr/bin/codesign")
        .args(["-dv", "--verbose=2"])
        .arg(app)
        .output()
        .ok()?;
    // codesign prints the details on stderr.
    parse_signature(&String::from_utf8_lossy(&output.stderr))
}

fn running_signature() -> Option<&'static Signature> {
    static RUNNING: OnceLock<Option<Signature>> = OnceLock::new();
    RUNNING
        .get_or_init(|| running_bundle().as_deref().and_then(signature))
        .as_ref()
}

/// Creating a file is the real test: ownership, ACLs and read-only volumes all count.
fn writable(directory: &Path) -> bool {
    tempfile::tempfile_in(directory).is_ok()
}

/// True when this copy can replace itself: a Developer ID signed `.app` the user can
/// write, not run from a translocated or read-only place (a disk image, a Downloads
/// folder still in quarantine). Otherwise the dialog opens the release page instead.
pub fn updatable() -> bool {
    let Some(bundle) = running_bundle() else {
        return false;
    };
    !bundle.to_string_lossy().contains("/AppTranslocation/")
        && writable(&bundle)
        && writable(&bundle.join("Contents"))
        && running_signature().is_some()
}

fn run(command: &mut Command, what: &str) -> Result<(), String> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{what}: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let detail = String::from_utf8_lossy(&output.stderr);
    Err(format!("{what} failed: {}", detail.trim()))
}

fn staging_directory(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("{STAGING_PREFIX}{tag}"))
}

/// Unpacks the zip into a fresh folder beside it and returns the one `.app` inside.
fn unpack(archive: &Path) -> Result<PathBuf, String> {
    let directory = archive.with_file_name("unpacked");
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    run(
        Command::new("/usr/bin/ditto")
            .args(["-x", "-k"])
            .arg(archive)
            .arg(&directory),
        "unpacking the update",
    )?;
    let _ = std::fs::remove_file(archive);
    let mut apps = std::fs::read_dir(&directory)
        .map_err(|error| error.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"));
    match (apps.next(), apps.next()) {
        (Some(app), None) => Ok(app),
        _ => Err("the update does not hold exactly one app".to_owned()),
    }
}

/// The new app must be intact, notarized, and from the same team and bundle id.
fn verify(app: &Path) -> Result<(), String> {
    run(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(app),
        "checking the update's signature",
    )?;
    let running = running_signature().ok_or("this copy is not signed for updates")?;
    let new = signature(app).ok_or("the update is not signed by a developer team")?;
    if new != *running {
        return Err(format!(
            "the update is signed as {} ({}), this app as {} ({})",
            new.identifier, new.team, running.identifier, running.team
        ));
    }
    run(
        Command::new("/usr/sbin/spctl")
            .args(["--assess", "--type", "execute"])
            .arg(app),
        "checking the update's notarization",
    )
}

/// Downloads, verifies and stages `update`, counting bytes in `progress`.
pub fn download(
    update: AvailableUpdate,
    progress: Arc<AtomicU64>,
    cx: &App,
) -> Task<Result<(), String>> {
    let client = cx.http_client();
    cx.background_executor().spawn(async move {
        if staged_tag().as_deref() == Some(update.tag.as_str()) {
            progress.store(update.asset.size, Ordering::Relaxed);
            return Ok(());
        }
        let staging = staging_directory(&update.tag);
        std::fs::create_dir_all(&staging).map_err(|error| error.to_string())?;
        // An interrupted download stays here, so "Retry" resumes it.
        let archive = staging.join("update.zip");
        let file =
            release_feed::download_asset(&client, &update.asset, &archive, &progress).await?;
        let checked = release_signature::map_binary(&file)
            .and_then(|bytes| release_feed::verify_download(&update.asset, &bytes))
            .and_then(|()| unpack(&archive))
            .and_then(|app| verify(&app).map(|()| app));
        let app = match checked {
            Ok(app) => app,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&staging);
                return Err(error);
            }
        };
        *STAGED.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(Staged {
            tag: update.tag,
            app,
        });
        Ok(())
    })
}

pub fn staged_tag() -> Option<String> {
    STAGED
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .as_ref()
        .map(|staged| staged.tag.clone())
}

/// Removes staging folders a previous run left behind ("Later", then quit).
pub fn clean_leftovers() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(STAGING_PREFIX)
        {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Copies the staged app over the running bundle and starts a helper that opens it
/// again once this process is gone. The caller quits right after.
pub fn install_and_relaunch() -> Result<(), String> {
    let staged = STAGED
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .take()
        .ok_or("no update is downloaded")?;
    let bundle = running_bundle().ok_or("this app does not run from an app bundle")?;
    // Trailing slashes copy the contents; --delete drops files the new version removed.
    // rsync writes each file beside its target and renames it in, so the running
    // binary keeps its old inode until the process exits.
    let mut source = staged.app.clone().into_os_string();
    source.push("/");
    let mut target = bundle.clone().into_os_string();
    target.push("/");
    run(
        Command::new("/usr/bin/rsync")
            .args(["-a", "--delete"])
            .arg(&source)
            .arg(&target),
        "installing the update",
    )?;
    let _ = std::fs::remove_dir_all(staging_directory(&staged.tag));
    let script = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; exec /usr/bin/open "$2""#;
    Command::new("/bin/sh")
        .args(["-c", script, "burrow-relaunch"])
        .arg(std::process::id().to_string())
        .arg(&bundle)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("relaunching: {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_executable_inside_an_app_bundle_has_a_bundle() {
        assert_eq!(
            bundle_of(Path::new("/Applications/Burrow.app/Contents/MacOS/teams")),
            Some(PathBuf::from("/Applications/Burrow.app"))
        );
        assert_eq!(bundle_of(Path::new("/usr/local/bin/teams")), None);
        assert_eq!(
            bundle_of(Path::new("/tmp/target/release/teams")),
            None,
            "a cargo build is not a bundle"
        );
    }

    #[test]
    fn signature_needs_an_identifier_and_a_team() {
        let signed = "Executable=/Applications/Burrow.app/Contents/MacOS/teams\n\
                      Identifier=com.hra42.burrow\nFormat=app bundle with Mach-O thin (arm64)\n\
                      TeamIdentifier=35BFRZZ32B\n";
        assert_eq!(
            parse_signature(signed),
            Some(Signature {
                identifier: "com.hra42.burrow".to_owned(),
                team: "35BFRZZ32B".to_owned(),
            })
        );
        let ad_hoc = "Identifier=teams\nSignature=adhoc\nTeamIdentifier=not set\n";
        assert_eq!(parse_signature(ad_hoc), None);
        assert_eq!(parse_signature(""), None);
    }
}
