/// Fork: updates, the release page and Help point at this fork.
/// The project on GitHub. `scripts/move-repository.sh` changes it when the repository moves.
pub const REPOSITORY: &str = "hra42/rusty-teams";
/// GitHub keeps this number when the repository moves to another owner or gets another name.
pub const REPOSITORY_ID: u64 = 1501440755;

/// Fork: this fork has no issue tracker, problems are reported upstream.
pub const ISSUES_REPOSITORY: &str = "danieldaeschle/rusty-teams";

/// The address of `path` in the repository, such as `releases`.
pub fn repository_url(path: &str) -> String {
    format!("https://github.com/{REPOSITORY}/{path}")
}
