# Fork notes

Burrow is a fork of Rusty Teams. It tracks `danieldaeschle/rusty-teams` and removes Microsoft-enforced UI. It
deliberately differs from `GUARDRAILS.md` where listed below.

## Syncing upstream

```sh
git fetch upstream
git checkout main && git merge --ff-only v<version>   # main mirrors upstream's release, no fork commits
git checkout <fork branch> && git rebase main   # fork patches stay on top
```

Keep fork patches small and in the UI layer. Leave upstream's transport code
(`crates/chatsvc/src/copilot.rs`, `compose_copilot.rs`, `crates/core/src/copilot.rs`)
untouched even when unused, so merges stay conflict-free. Mark each changed spot with a
`// Fork:` comment so conflicts are easy to spot.

## Patches

| Change | Files |
|---|---|
| No Microsoft Copilot. The chat assistant pane and the composer rewrite run only on a native agent (Settings > Agents, «Write with»). An empty or stale choice falls back to the first chat agent. Without one, both entry points are hidden (demo mode keeps its canned rewrite), whatever the Copilot licence says: `writer_available` ignores it. | `crates/ui/agents-state/src/agents/mod.rs`, `crates/ui/agents/src/agents/settings_section.rs`, `crates/ui/conversation/src/views/conversation/copilot.rs`, `crates/ui/conversation/src/views/conversation/chat_header_actions.rs`, `crates/ui/composer/src/views/composer/rewrite.rs`, `rewrite_hint` in `crates/ui/base/locales/*.yml` |
| API agents only. "Add agent" offers OpenAI, OpenRouter, Anthropic and OpenAI-compatible. The «On this computer» CLI scan and the «Session folders» list are hidden. On load, saved command agents (Claude Code, Copilot CLI, Codex, Cursor, Antigravity, custom commands) and the actions bound to them are dropped. Upstream's CLI code stays in place but nothing reaches it (runner tests still use it, so the load filter skips tests). | `crates/ui/agents/src/agents/settings_section.rs`, `crates/ui/agents-state/src/agents/store.rs` |
| OpenRouter: the model picker offers five pinned models (`PINNED_MODELS`), and a new agent starts on `mistralai/mistral-5-nano`, and a Reasoning picker lists the efforts the chosen model supports, read from OpenRouter's `/models` (`reasoning.supported_efforts`). The choice is saved as `reasoning_effort` on the OpenAI backend and sent as `reasoning.effort` (`reasoning_effort` for other OpenAI-style endpoints). Changing the model clears it. | `crates/agents/src/openrouter.rs` (new), `crates/agents/src/{lib,chat,profile,settings}.rs`, `crates/ui/agents/src/agents/settings_{section,forms}.rs`, `reasoning*` keys in `crates/ui/base/locales/*.yml` |
| Always available. Upstream's setting «Show me as Away after» starts on Never instead of 5 minutes, so Teams never sets Away (yellow) for lack of input. A status the user picks still wins, and another time can be chosen in Settings > General. Only the presence is affected: marking messages as read still follows real input. `ALWAYS_ACTIVE` holds the default. | `crates/ui/base/src/user_activity.rs` |
| macOS first, no Windows. The README lists macOS and Linux only, and releases no longer build or publish Windows `.exe` files. The Windows and WSL code is still in the tree, behind build checks, and never runs on macOS. | `README.md`, `.github/workflows/build.yml` |
| macOS signing and notarization. `scripts/macos/sign-and-notarize.sh` signs with a Developer ID certificate, notarizes, staples and checks Gatekeeper. `build-macos.sh` calls it when an identity is set, and `MACOS_BUNDLE_ID` overrides the bundle id. CI signs when the secrets exist. Setup is in `docs/macos-signing.md`. | `scripts/macos/sign-and-notarize.sh`, `scripts/macos/import-certificate.sh` (new), `scripts/build-macos.sh`, `.github/workflows/build.yml`, `docs/macos-signing.md` (new) |
| Own name: Burrow. The visible name (window title, menu, locales, theme, `Burrow.app`, Info.plist, release zip `burrow-<version>-macos-arm64.zip`) is Burrow, to keep the Microsoft «Teams» trademark out of the product name. The bundle id defaults to `com.hra42.burrow`. Internal ids stay as upstream has them (crate and binary names, `rusty-teams` window id, `RustyTeams` data folder, `rusty-teams` theme id) so sign-ins survive and merges stay small. The Help menu opens this fork's README. CI skips upstream's Homebrew cask bump. Moss green replaces the rust orange in the icon and in the «Burrow» theme accent (`crates/ui/ui-kit/src/theme/schemes.rs`). New icon: a burrow mound shaped like a chat bubble (`teams-rust.svg` is the source; the PNGs and `.ico` are rendered from it, file names kept). | `crates/ui/base/src/lib.rs` (`APP_NAME`), `crates/ui/ui-kit/src/theme/schemes.rs`, `crates/ui/base/locales/*.yml`, `crates/app/src/app_menu.rs`, `crates/ui/viewers/src/video_player/mpv_ffi.rs`, `crates/calling/src/awake.rs`, `crates/ui/base/src/autostart.rs` (login item id), `flake.nix` (keeps upstream's bundle id), `crates/chatsvc/src/google_calendar/loopback.rs`, `scripts/build-macos.sh`, `scripts/macos/*.sh`, `.github/workflows/build.yml`, `README.md`, `crates/app/assets/icon/*` |
| macOS updates itself, like Zed. The release feed reads this fork's GitHub releases. A signed, writable `Burrow.app` downloads `burrow-<version>-macos-arm64.zip`, checks GitHub's SHA-256, then requires it to be notarized and signed by the same team and bundle id, `rsync`s it over the running bundle and relaunches. It reuses upstream's update dialog. Upstream's own macOS updater (since 0.13.0, no notarization or team check) stays off (`REPLACES_UPSTREAM`). Copies it cannot write open the release page. `repository.rs` names this fork for updates, release pages and Help; bug reports go to upstream (`ISSUES_REPOSITORY`), because this fork has no issue tracker. Linux and Windows no longer look for updates (`checks_releases`). Releases also get a notarized disk image (`MACOS_DMG`). A signed local build bakes in `TEAMS_RELEASE_TAG=v<Cargo version>`. | `crates/ui/base/src/mac_update.rs` (new), `crates/ui/base/src/{lib,release_feed,repository,support,updater}.rs`, `crates/ui/settings/src/linux_update.rs`, `crates/app/build.rs`, `scripts/build-macos.sh`, `scripts/macos/sign-and-notarize.sh`, `.github/workflows/build.yml`, `docs/macos-signing.md`, `README.md` |

## Later

- Remove the Windows and WSL code itself: `cfg(windows)` code (~280 places), the `webview` crate, `Environment::Wsl`, the WSL MCP install, the browser's WSL platform, WSL locale keys, Windows scripts and docs, and the Windows job in `test.yml`. Expect merge conflicts with upstream afterwards.
- Docs written for upstream still mention Windows or WSL: `CONTRIBUTING.md`, `ROADMAP.md`, `docs/agent-actions.md` (also describes the removed command-line agents), `docs/build-windows.md`, and the website under `site/`.
- `Casks/rusty-teams.rb` is upstream's cask. A Burrow cask needs its own file (or tap) pointing at this fork's releases.
