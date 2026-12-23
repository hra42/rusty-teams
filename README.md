<div align="center">

<img src="crates/app/assets/icon/teams-fast-256.png" alt="Burrow logo" width="112">

# Burrow

**A native, private chat client for Microsoft Teams accounts, written in Rust. Built for macOS, also runs on Linux.**

[![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/UI-GPUI-c4642d)](https://www.gpui.rs/)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Linux-3b3b3b)](#platforms)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)

[Install](#install) · [Features](#features) · [How it works](#how-it-works) · [Fork changes](FORK.md)

</div>

> [!NOTE]
> Unofficial and not affiliated with, endorsed by or sponsored by Microsoft. Microsoft Teams is a trademark of Microsoft Corporation, named here only to say which service Burrow works with. Burrow uses the same web APIs as the Teams web app, which can change at any time.
>
> Burrow is a fork of [Rusty Teams](https://github.com/danieldaeschle/rusty-teams) by Daniel Däschle (MIT). [FORK.md](FORK.md) lists what differs.

## Install

Download `burrow-<version>-macos-arm64.dmg` from the [releases](https://github.com/hra42/rusty-teams/releases), open it and drag Burrow to Applications. The app is signed and notarized, so it opens without a Gatekeeper warning, and it updates itself: it offers each new release and installs it on restart. It needs an Apple Silicon Mac with macOS 14 or later.

Then sign in with your work account: nothing to register, so it works in company tenants too.

To build it yourself, see [Build from source](#build-from-source) and [docs/macos-signing.md](docs/macos-signing.md).

## Features

<details>
<summary><b>Chats and channels</b></summary>

- Pin order, chat folders, hidden teams, Muted and Meeting chats sections
- Channel posts as in Teams: one card per post, latest replies, inline reply, posts with a subject
- Channel tabs, Shared tab, per-channel notifications
- Read receipts, typing indicator, presence, own status and status message
- Activity feed for messages, @mentions and reactions
- Offline full-text search, `Ctrl+K` switcher

</details>

<details>
<summary><b>Messages and composer</b></summary>

- Send, edit, delete, react, quote-reply, forward, save, pin, @mentions
- Images, files, link previews, GIFs, stickers, Adaptive Cards
- Rich text with Markdown shortcuts, emoji picker, `:thumbsup:`-style shortcodes
- Scheduled send (`Ctrl+Shift+Enter`), drafts survive a restart
- Teams keyboard shortcuts, `Ctrl+.` lists them all

</details>

<details>
<summary><b>Calls and meetings</b> <i>(still unstable)</i></summary>

Expect dropped audio or video, failed joins and crashes. For an important call, keep Teams web or the official app at hand.

- 1:1 and group calls, incoming call toast, missed calls in Activity
- Join meetings from their chat: lobby, roster, speaking indicator
- Video, screen sharing, background blur, live captions
- Organizer controls: admit, mute, pin, spotlight, remove
- Mini window while you read other chats

</details>

<details>
<summary><b>Calendar</b></summary>

- Outlook calendar, optionally merged with Google Calendar accounts

</details>

<details>
<summary><b>Agents (MCP)</b></summary>

- Local MCP server, off by default (Settings > MCP and CLI)
- Choose which chats and channels agents can read, with their pictures and attached files. With write access, they can also send messages, edit or delete your messages, and add or remove your reactions.
- You review each change by default. You can [skip review temporarily in one chat](docs/agent-actions.md#message-permissions).
- One-click setup for Claude Code, Codex CLI, Copilot CLI, VS Code and Cursor
- Hand a message to a coding-agent CLI from the message toolbar
- Read your chats in scripts with the [`teams` command](docs/command-line.md), under the same access rules
- Keep theme, colours and zoom in a [settings file](docs/settings-file.md) with your dotfiles

</details>

<details>
<summary><b>App</b></summary>

- Opt-in updates on Linux
- Guest orgs: switch between your home and guest tenants, with unread counts
- Single instance, tray icon

</details>

After each call, a pseudonymized call report is saved to the app data folder `call-reports` (newest 30). Settings > Devices turns it off.

## Platforms

| | macOS | Linux |
|---|---|---|
| Supported | macOS 14+ on Apple Silicon only (no Intel builds) | x86_64 and ARM64 on Wayland |
| Download | `.dmg`, `.app` | `.tar.gz`, AppImage, deb, rpm, Arch package, Flatpak |
| Sign-in | Your browser, headless | Your browser, headless |
| Tray | Menu bar | StatusNotifierItem |
| Updates | Asks, then downloads and restarts | Does not check |

<details>
<summary><b>Sign-in on Linux and macOS</b></summary>

- Uses your default browser if it is Chromium- or Firefox-based, else the first one installed: Chrome, Chromium, Edge, Brave, Brave Origin, Helium, Vivaldi, Firefox, Zen, LibreWolf, Floorp.
- Settings > General > Teams session browser picks another one.
- The browser runs headless with its own profile and only shows a window when Teams asks you to sign in.
- `--endpoint` connects to a Chrome you started yourself.
- On macOS, if clicking Chrome in the Dock opens no window after Burrow starts, quit both apps and run `open --env TEAMS_CHROME_FIRST=1 -a "Burrow"`. For that run, Burrow starts Google Chrome hidden before its own headless Chrome if Chrome is closed. This can restore personal tabs. The two profiles stay separate.
- On macOS, Burrow starts Firefox, Zen, LibreWolf or Floorp in the background first when that app is closed, so the Dock icon still opens your own browser. This can restore personal tabs. The two profiles stay separate.
- `--chrome-approval` attaches to a Chrome you already have running. Turn on remote debugging in Chrome first: `chrome://inspect/#remote-debugging`. Keep a Teams tab open, start the app with `--chrome-approval`, then click Allow in Chrome's dialog. The app connects over 127.0.0.1 and does not close your browser. `--chrome-user-data <dir>` picks another profile. Experimental.

</details>

<details>
<summary><b>Linux details</b></summary>

- **X11:** best-effort fallback only, not a supported Linux session. Before working on an X11-only fix, check the [X11 contribution policy](CONTRIBUTING.md#linux-x11).
- **Install:** on first start the app offers to install itself to `~/.local/share/rusty-teams/teams` and add a menu entry. Settings > General can install, replace or remove it. A deb, rpm, Flatpak, Nix or AppImage install brings its own menu entry, so the app neither offers nor shows the install there; a copy installed before can still be removed.
- **Tray:** any StatusNotifierItem host, also from the Flatpak: KDE Plasma natively, GNOME with the AppIndicator extension, a Quickshell bar on Hyprland.
- **Window id:** `rusty-teams`, for window manager rules.
- **Screen sharing on Wayland:** uses the desktop ScreenCast portal (KDE, GNOME, Hyprland).
- **Runtime:** calls need glib.

</details>

<details>
<summary><b>Google Calendar</b></summary>

1. Settings > Calendar accounts > Connect Google.
2. Finish sign-in in the browser. If Google says the app is not verified, choose Advanced, then continue.
3. Pick the home calendar and optional extra calendars to write new meetings to.

Release builds include an OAuth client. To use your own, paste its client ID and secret on the same page. Local builds without a built-in client read `TEAMS_GOOGLE_CLIENT_ID` and `TEAMS_GOOGLE_CLIENT_SECRET`.

</details>

## How it works

Burrow signs you in through a hidden Teams web page and borrows that page's tokens for its API calls.

It never sees your password: the Microsoft session stays in the sign-in browser profile, and Google Calendar refresh tokens go to the OS keyring. The app starts from a local cache, then syncs live over the Teams realtime socket.

```text
┌─ Burrow (Rust) ──────────────────────────────────────────────────┐
│                                                                  │
│  app        window: sidebar, conversation, composer, calls       │
│  app-state  session that the window reads and writes             │
│  core       sync engine and the draft model                      │
│  store      SQLite cache and search                              │
│  calling    signaling and libwebrtc                              │
│  graph      Microsoft Graph                                      │
│  chatsvc    realtime, pins, folders, receipts                    │
│  session    requests inside the Teams page                       │
│  mcp        local MCP server                                     │
│                                                                  │
└─────────────────────────────────┬────────────────────────────────┘
                                  │
                                  │  DevTools protocol (CDP)
                                  ▼
┌─ Hidden browser page on teams.cloud.microsoft, own profile ──────┐
│                                                                  │
│  macOS, Linux   your browser, headless, over a pipe (browser)    │
│                                                                  │
└─────────────────────────────────┬────────────────────────────────┘
                                  │
                                  │  HTTPS, sent from Rust with the page's MSAL tokens
                                  ▼
┌───────┐  ┌────────────────────┐  ┌──────────┐  ┌────────────────┐
│ Graph │  │ Chat service (ic3) │  │ Presence │  │ Trouter socket │
└───────┘  └────────────────────┘  └──────────┘  └────────────────┘
```

<details>
<summary><b>Sign-in and tokens</b></summary>

1. A hidden browser page loads Teams web with its own profile. On Linux, an identity broker on the session bus (Intune broker or Himmelblau) provides SSO, so device-based conditional access passes.
2. If Teams asks for a login, the login window shows itself. Afterwards the page stays parked in the background.
3. A small script (`crates/session/assets/fetch.js`) picks the matching token from the page's MSAL cache and refreshes it when needed.
4. Rust sends the requests itself and keeps access tokens in memory only, never logged. The Microsoft session persists in the sign-in browser profile: its MSAL cache is on disk and its cache-key cookie is kept for 90 days (`crates/session/src/msal_key.rs`). `TEAMS_PAGE_FETCH=1` sends everything through the page instead.
5. The Trouter socket is opened from Rust too, so the page can stay parked during a call.

Google Calendar refresh tokens use the OS keyring, keyed by account id; access tokens stay in memory. Existing plaintext Google tokens are removed from calendar metadata only after their keyring write succeeds. If the keyring is unavailable, the existing tokens remain in the private database and migration retries after restart. Inactive organizations keep their legacy plaintext tokens until that organization's calendar accounts are loaded. Connecting a Google account requires an available keyring.

</details>

<details>
<summary><b>Data flow</b></summary>

| Step | What happens |
|---|---|
| Start | The UI renders from the SQLite cache right away |
| Sync | `core` fetches chats and channels from Graph with delta queries, pins and folders from the chat service |
| Live | `chatsvc` keeps the Trouter socket open. An event only says "something changed", the content is then fetched fresh |
| Write | Sends, edits and reactions go out through Graph or the chat service, then the cache updates |
| Search | Local FTS5 index over cached messages |

The SQLite cache migrates forward only. A newer build can raise its schema version (for example schema 44 adds section icons) and an older build then refuses that database with a schema-too-new error. To go back to an older build, keep using the newer build for that data folder, or restore a copy of `cache.sqlite3` (with its `-wal` and `-shm` files, if present) taken before the newer build started; deleting the database also starts signed out and loses local-only cached state.

</details>

<details>
<summary><b>Crates</b></summary>

| Crate | Job |
|---|---|
| `app` | Binary `teams`: main window, sign-in, loaded orgs, quitting |
| `app-agents-state` | Agent runs, MCP server state, proposals, activity center |
| `app-state` | Session the window reads and writes: chats, rows, call actions |
| `app-call-model` | Call window state: tiles, roster, stage, captions |
| `app-conversation` | The open chat or channel: messages, posts, reactions, proposals |
| `app-composer` | Message composer, toolbars, attachments |
| `app-call` | Call and meeting windows, pre-join, calls page |
| `app-calendar` | Calendar views, event dialog, meeting proposals |
| `app-calendar-state` | Calendar grid, preferences, accounts, changes to events |
| `app-sidebar` | Rail, chat and channel list, activity panel, status menu |
| `app-notify` | Notification center, toasts and call cards |
| `app-settings` | Settings dialog |
| `app-agents` | Agents panel, start dialog and settings |
| `app-people` | Profile card, switcher, new chat, chat and channel menus |
| `app-viewers` | Image, video and text viewer, Mermaid diagrams |
| `app-cards` | Adaptive cards and task dialogs |
| `app-widgets` | Shared views that read the app state: avatar, title bar, shortcuts |
| `app-ui-kit` | Theme, emoji, message text, layout, plain widgets |
| `app-desktop` | Tray, badge, toasts, sounds, one running instance |
| `app-demo` | Sample content of the demo |
| `app-base` | Languages, formatting, diagnostics, downloads, updater |
| `agents` | Local coding-agent CLIs: profiles, actions, running a prompt |
| `core` | Sync engine, draft model, people ranking, cards |
| `store` | SQLite cache, migrations, search, image file cache |
| `calling` | Native calls: Teams signaling, SDP translation, libwebrtc audio and video |
| `mcp` | Local MCP server and the route of the `teams` command |
| `command-line` | The `teams` command |
| `graph` | Typed Microsoft Graph client with batching and paging |
| `chatsvc` | Teams chat service: Trouter realtime, pins, folders, receipts |
| `session` | `Transport` trait, CDP session, in-page fetch |
| `browser` | Chrome lifecycle and watchdog for the CDP transport |

</details>

## Build from source

```bash
cargo run --release -p app
```

`cargo run -p app -- --demo` starts with demo data and no account.

<details>
<summary><b>Build dependencies and scripts</b></summary>

Linux needs clang 21+ (from [apt.llvm.org](https://apt.llvm.org) if your distro ships an older one), mold and these libraries:

```bash
sudo apt install clang mold sccache pkg-config libclang-dev libglib2.0-dev libfontconfig-dev \
  libasound2-dev libpulse-dev libva-dev libxkbcommon-dev libxkbcommon-x11-dev libx11-dev \
  libxcb1-dev libxext-dev libxfixes-dev libxdamage-dev libxrandr-dev libxcomposite-dev \
  libwayland-dev libpipewire-0.3-dev
```

Building a macOS `.app` requires the Xcode Command Line Tools and [rustup](https://rustup.rs/). The build script uses `rustup` to add the Rust target for the selected Mac architecture.

| Task | Command |
|---|---|
| Tests | `cargo test` |
| macOS `.app` for Apple Silicon | `scripts/build-macos.sh crates/app teams` |
| macOS `.app` for Intel Macs (unsupported source build) | `MACOS_TARGET=x86_64-apple-darwin scripts/build-macos.sh crates/app teams` |
| Linux packages in `dist/release` (deb and rpm need [nfpm](https://nfpm.goreleaser.com)) | `packaging/linux/package.sh` |
| Against Chrome on a debug port | `cargo run -p app -- --endpoint http://127.0.0.1:9222` |
| Attach to a running Chrome 144+ session (enable `chrome://inspect/#remote-debugging` first, click Allow once) | `cargo run -p app -- --chrome-approval` |
| Sign-in Chrome with its debug port, for `scripts/*.mjs` (any program on the computer can then drive the session) | `TEAMS_DEBUG_PORT=1 cargo run -p app` |

</details>

## Contributors

Want to help? Start with [CONTRIBUTING.md](CONTRIBUTING.md). [AGENTS.md](AGENTS.md) maps each area to its files.

### Maintainers

<a href="https://github.com/danieldaeschle">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/assets/img/maintainers-danieldaeschle-dark.svg">
    <img src="site/assets/img/maintainers-danieldaeschle-light.svg" width="200" alt="Daniel Däschle, creator and maintainer">
  </picture>
</a><a href="https://github.com/d0dg3r">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/assets/img/maintainers-d0dg3r-dark.svg">
    <img src="site/assets/img/maintainers-d0dg3r-light.svg" width="200" alt="Joe Mild, maintainer">
  </picture>
</a>

### Everyone who contributed

<a href="https://github.com/danieldaeschle/rusty-teams/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=danieldaeschle/rusty-teams" alt="Contributors to Rusty Teams">
</a>

## License

[MIT](LICENSE)

## Star History

<a href="https://www.star-history.com/?repos=danieldaeschle%2Frusty-teams&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=danieldaeschle/rusty-teams&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=danieldaeschle/rusty-teams&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=danieldaeschle/rusty-teams&type=date&legend=bottom-right" />
 </picture>
</a>
