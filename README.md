<p align="center">
  <img src="docs/readme/quadra-icon.png" alt="Quadra app icon" width="112">
</p>

<h1 align="center">Quadra <sub>personal fork</sub></h1>

<p align="center">
  A native Linux bootstrapper for the macOS Roblox Player and Roblox Studio clients,<br>
  with an iced interface and a KDE Plasma overlay.
</p>

<p align="center">
  <a href="https://github.com/polar421/Quadra-fork/tree/iced-ui"><img alt="Buildable branch: iced-ui" src="https://img.shields.io/badge/buildable_branch-iced--ui-6f42c1?style=flat-square"></a>
  <img alt="Personal fork" src="https://img.shields.io/badge/status-personal_fork-e5486f?style=flat-square">
  <img alt="Platform: Linux" src="https://img.shields.io/badge/platform-Linux-2ea44f?style=flat-square">
  <img alt="License: GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-blue?style=flat-square">
  <img alt="UI: iced 0.14" src="https://img.shields.io/badge/UI-iced_0.14-5c6bc0?style=flat-square">
</p>

> [!IMPORTANT]
> This is a **personal fork** of [QuadraHQ/Quadra](https://github.com/QuadraHQ/Quadra), not an official Quadra release. The buildable source is the [`iced-ui`](https://github.com/polar421/Quadra-fork/tree/iced-ui) branch. `main` is the imported workspace snapshot, not a buildable source tree.

![Quadra home screen: Roblox and Studio switch, Play button, and version information](docs/readme/home.png)

<details>
<summary><strong>Contents</strong></summary>

- [What this fork is](#what-this-fork-is)
- [The overlay at a glance](#the-overlay-at-a-glance)
- [Screenshots](#screenshots)
- [Repository model](#repository-model)
- [Install](#install)
- [Build from source](#build-from-source)
- [The overlay](#the-overlay)
- [Status and limitations](#status-and-limitations)
- [Troubleshooting](#troubleshooting)
- [Development](#development)
- [License and acknowledgements](#license-and-acknowledgements)

</details>

## What this fork is

Quadra installs, updates, and runs the macOS Roblox Player and Roblox Studio clients on Linux through [Rosemary](https://github.com/microlift/rosemary). It handles the launcher, account and sign-in flow, settings, mods, FastFlags, sounds, cursors, fonts, VR, and the data around a Roblox session.

This fork keeps that product and adds two things on the **`iced-ui`** branch:

- **An iced interface** replacing the earlier GTK4 interface, with the launcher, settings, accounts, mods, and VR paths intact. The UI is built in Rust with iced 0.14 on wgpu, with a software-renderer fallback.
- **A native overlay** for KDE Plasma Wayland: Servers, Badges, Games, Notes, History, Settings, and a bottom dock. The normal build reads Roblox and Quadra data through Quadra's existing authenticated session; `--preview` keeps the original sample dataset for visual work.

Quadra is a Linux application. It is not an official Roblox product, is not affiliated with Roblox Corporation, and does not run natively on Windows or macOS.

## The overlay at a glance

| Area | What is implemented |
| --- | --- |
| Servers | Public and private server lists for the game detected in Quadra's log, with join actions |
| Badges | Badge metadata and earned dates |
| Games | Experience search, favorites, and artwork |
| History | Local game history from Quadra's `server-history.json` |
| Notes | Autosaving notes with an atomic write and a recovery copy |
| Settings | Shortcut, panel opacity, toasts, and window settings, persisted |
| Window behaviour | Floating panels, pin/close/drag, saved layout, toasts, and a bottom dock |
| KDE integration | Optional KWin script for keep-above, maximize, and a global shortcut |

The overlay is a separate transparent native window, not an injected Roblox plugin. Its live panels show loading, empty, and error states instead of inventing values. Servers and Badges only have data after a confirmed game join in Quadra's log.

[![Quadra overlay Servers panel in preview mode, with the preview-data label visible](docs/readme/servers.jpg)](docs/readme/overlay-preview.jpg)

*Servers panel in `--preview` mode, cropped to the panel so the labels are larger than in the full five-panel capture. Tap or click the image for the full layout. The preview label and the sample dataset are real parts of the capture; this is not a live match. The normal build uses the live sources described in [`overlay/README.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/overlay/README.md).*

<details>
<summary><strong>Full overlay layout</strong> (Servers, Badges, Games, Notes, Settings)</summary>

![Full overlay layout in preview mode](docs/readme/overlay-preview.jpg)

</details>

## Screenshots

### Settings

Settings keeps the existing Quadra areas: General, Mods, VR, and Advanced. This is the iced Settings surface; the overlay-specific controls are documented below.

![Settings page with General, Mods, VR, and Advanced tabs](docs/readme/settings.png)

### Themes

The overlay has a theme picker and eight built-in palettes. This `--preview` capture compares them in the overlay Settings panel; the images are sample data, not a live match.

![Eight overlay palettes shown in the Settings panel](docs/readme/themes.jpg)

## Repository model

| Ref | What it contains | Use it for |
| --- | --- | --- |
| [`iced-ui`](https://github.com/polar421/Quadra-fork/tree/iced-ui) | The complete Rust workspace: `quadra`, `quadra-overlay`, `quadra-web-window`, and `overlay-config` | Building and running this fork |
| [`main`](https://github.com/polar421/Quadra-fork/tree/main) | The workspace snapshot created when the project was imported; `quadra`, `rosemary-fork`, and `src` are recorded as gitlinks | Workspace history, not a build |

The overlay's status, privacy model, KWin setup, capture workflow, and known limitations are documented in [`overlay/README.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/overlay/README.md). Third-party attribution is in [`overlay/THIRD_PARTY_NOTICES.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/overlay/THIRD_PARTY_NOTICES.md).

## Install

This repository does not document a fork-specific installer or release. To run this fork, build from the `iced-ui` branch.

The upstream one-line installer installs **upstream Quadra**, not this fork:

```sh
curl -fsSL https://quadrahq.org/install.sh | bash
```

Use it only if you want upstream Quadra. It does not install the iced branch or the overlay described here.

## Build from source

### Requirements

- Linux with a Wayland or X11 desktop
- Git and a current stable Rust toolchain (the CI uses `dtolnay/rust-toolchain@stable`; this tree uses Rust edition 2024)
- A C compiler and `clang` (clang is also used for VR support; without it Quadra builds without VR)
- `pkg-config`, `curl`, and the packaging tools listed in the AppImage script if you build the AppImage

The iced UI loads Wayland/X11, xkbcommon, and the GPU driver at runtime; GUI development headers are not required for the core build.

### Build and run

```sh
git clone --branch iced-ui https://github.com/polar421/Quadra-fork.git
cd Quadra-fork
cargo build --release --locked
./target/release/quadra
```

For a development build:

```sh
cargo run
```

### Run the overlay

```sh
cargo run -p quadra-overlay
cargo run -p quadra-overlay -- --preview
```

The overlay expects KDE Plasma Wayland for its KWin keep-above and global-shortcut integration. Without the optional KWin script, the compositor chooses where the window appears and whether it stays above other windows.

### Packaging

The checked-in AppImage recipe builds both the app and the overlay:

```sh
./build/appimage/build.sh
```

The output is `build/appimage/Quadra-x86_64.AppImage`. The recipe downloads its own `linuxdeploy` tools and needs the packaging dependencies listed in the script and the AppImage workflow. The Flatpak manifest is at [`build/flatpak/org.quadrahq.Quadra.yml`](https://github.com/polar421/Quadra-fork/blob/iced-ui/build/flatpak/org.quadrahq.Quadra.yml).

## The overlay

The overlay is a separate workspace crate, `quadra-overlay`. It uses Quadra's existing authenticated session instead of creating a second login and does not ship a cookie.

- The `.ROBLOSECURITY` value is read from Quadra's cookie store only when an authenticated request is needed, sent only to `*.roblox.com` over HTTPS, and never written to overlay settings or notes.
- Private-server access codes stay in memory and are placed only into the local `roblox://` launch URI. They are not shown in panel text, settings, or logs.
- The current game is detected from a confirmed join in Quadra's `roblox.log`. A leave or replication disconnect clears it; history alone never creates a live session.
- Polling runs on launch, when a stale panel is opened, when the overlay is shown again, on Refresh, and every 30 seconds while the overlay is visible. It stops while the overlay is hidden.
- `--preview` uses the original sample dataset and labels it **Preview data**. It is for screenshots and design work; the normal build uses the live sources.

### KWin setup

The Settings panel's **Install shortcut** button writes the optional script to `~/.local/share/kwin/scripts/quadra-overlay/` using the shortcut in the field. Quadra does not edit `kwinrc` or enable the script silently.

1. Open **System Settings → KWin → KWin Scripts**.
2. Enable **Quadra Overlay**.
3. Keep the overlay process running, or start it from Quadra.

The default shortcut is <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>L</kbd>. The script maximizes the overlay on the output Wayland selected for the window, keeps it above other windows, and calls `Toggle` over DBus. Independent per-display placement is not implemented. See [`overlay/README.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/overlay/README.md) for the DBus interface, environment variables, and the full privacy model.

## Status and limitations

**Implemented and buildable from `iced-ui`**

- The iced Home, Servers, Settings, Mods, VR, and Advanced areas
- The overlay shell, panels, dock, notes, toasts, settings, and saved layout
- Live public-server, badge, game, favorite, history, artwork, and online-friend paths in the normal build
- Preview mode for visual work
- The optional KWin keep-above and shortcut script
- GPL-3.0-only licensing and the third-party notices

**Experimental or host-dependent**

- Live Servers and Badges require a confirmed join in Quadra's log. Opening Roblox without joining a game leaves them in the honest no-active-game state.
- Friend presence depends on Roblox's online-friends endpoint and can be intermittent.
- Fullscreen coexistence depends on KWin's keep-above handling; direct scanout may still cover the overlay on some drivers.
- Compositor blur is a request, not a guarantee; the screenshots show the translucent fallback rather than claiming that every compositor applies blur.
- The private-server join path is implemented, but it has not been exercised in every environment; the README capture uses preview data, not a live private join.
- The browser panel is a fallback: its address bar opens an `http(s)` address in the system browser. It does not embed WebKit.
- Public server cards cannot show player avatars because the public API does not expose player identities; server regions are also unavailable from that API.

**Not provided**

- Official Quadra releases, installers, or endorsement
- Windows or macOS builds
- A promise that every compositor provides blur, placement, or keep-above behaviour
- Per-panel output placement or an embedded browser

## Troubleshooting

### The overlay is not visible or is on the wrong display

Use KDE Plasma Wayland and enable the **Quadra Overlay** KWin script. Wayland chooses the output for a new window; the script maximizes on that output but does not implement independent per-display placement. Without KWin, the compositor decides where the window appears and whether it stays above other windows.

### The overlay has no server or badge data

Start Roblox through Quadra and join a game. Servers and Badges use a confirmed join in `roblox.log`; opening Roblox without joining a game is intentionally empty. For a visual check, run `cargo run -p quadra-overlay -- --preview`, which labels the sample data as preview data.

### The build cannot find a Rust toolchain or system libraries

Install a current stable Rust toolchain, a C compiler, `pkg-config`, and `clang`. The CI configuration in [`.github/workflows/check.yml`](https://github.com/polar421/Quadra-fork/blob/iced-ui/.github/workflows/check.yml) lists the packages used for the check job. For the AppImage, use the dependencies in the AppImage workflow and the build script.

### The window is running but the app did not launch Roblox

Check `~/.local/share/quadra/logs/` and use **Show Logs** on the Home page. The fork does not add a second login path; sign-in and Roblox installation remain Quadra's responsibility.

## Development

The workspace contains `quadra`, `quadra-overlay`, `quadra-web-window`, and `overlay-config`.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The CI workflow is the source of truth for these checks; run them in a clean checkout when diagnosing a failure.

The overlay tests can be run separately:

```sh
cargo test -p quadra-overlay
```

Read [`AGENTS.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/AGENTS.md) before changing the UI, and [`CONTRIBUTING.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/CONTRIBUTING.md) and [`AI_USAGE_POLICY.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/AI_USAGE_POLICY.md) before contributing. Human contributors open and author their own pull requests and commits.

## License and acknowledgements

Quadra is licensed under **GPL-3.0-only**. See [`LICENSE`](https://github.com/polar421/Quadra-fork/blob/iced-ui/LICENSE).

The overlay is an independent Linux port of a design that originated in [Fishstrap](https://github.com/fishstrap/fishstrap). It also uses or adapts:

- [WPF UI](https://github.com/fishstrap/wpfui) — MIT, inspected for styling only; no WPF UI code runs on Linux
- [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) — MIT
- [Inter](https://github.com/rsms/inter) — SIL Open Font License 1.1
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) — SIL Open Font License 1.1
- [iced](https://github.com/iced-rs/iced) and [wgpu](https://github.com/gfx-rs/wgpu) — the UI and rendering stack

Quadra is not affiliated with or endorsed by Fishstrap, WPF UI, Microsoft, RoValra, or Roblox Corporation. Roblox and the Roblox logo are trademarks of Roblox Corporation. The complete attribution is in [`overlay/THIRD_PARTY_NOTICES.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/overlay/THIRD_PARTY_NOTICES.md).

<p align="center"><sub>Personal fork of QuadraHQ/Quadra · built on Linux · not an official release</sub></p>
