# Quadra overlay

A native Rust/iced recreation of the Fishstrap Roblox overlay for Linux and KDE
Plasma Wayland. It is a workspace crate (`quadra-overlay`) inside the Quadra
repository and is designed to ship with Quadra rather than as a separate app.

Visual reference: the Fishstrap overlay screenshot supplied with the task and
the overlay implementation in
[fishstrap/fishstrap#1507](https://github.com/fishstrap/fishstrap/pull/1507).
The pinned WPF UI revision used by Fishstrap was inspected for styling only; no
WPF UI code runs on Linux.

## Status

This is the **visual shell milestone plus working window plumbing**. It is not
yet a complete Roblox integration, and it does not claim to be one.

| Area | State |
| --- | --- |
| Transparent, undecorated overlay window | Working |
| Floating panels, title bars, pin / close / drag, saved layout | Working |
| Bottom dock, friend privacy popover | Working |
| Toasts (corner / floating, slide / side-slide / fade / pop / none) | Working |
| Settings (shortcut, toast position / radius / size / opacity / duration) | Working, persisted |
| Notes (autosave, atomic write, recovery copy) | Working, persisted |
| KWin keep-above / maximize and global shortcut via DBus | Working, opt-in script |
| Roblox public servers | **Live** from `games.roblox.com` for the game detected in Quadra's log |
| Roblox badges | **Live** metadata and earned dates from `badges.roblox.com` |
| Roblox games / favorites | **Live** favorites from `games.roblox.com`, plus games recorded by Quadra |
| Game history | **Live** from Quadra's local `server-history.json` |
| Friend data / presence | **Not implemented**; the dock shows real server occupancy instead |
| Embedded browser panel | **Not implemented**; opens the system browser |
| Private servers | **Live** names and occupancy; access codes are never read or shown |

The server, badge, game and history panels use Roblox and Quadra data in the
normal build. They show loading, empty and error states instead of inventing
values. The old preview dataset is still available for screenshots and design
work, but only when the process is started with `--preview`.

## Live data and the Roblox session

Quadra already owns the authenticated Roblox session in its prefix. The overlay
does not create a second login and does not ship a cookie. It reads the existing
`.ROBLOSECURITY` value from Quadra's cookie store only when it needs an
authenticated request:

- Public servers and game metadata: no authentication.
- Badge metadata: no authentication.
- Badge earned dates and favorites: the existing Roblox session.
- Private servers: the existing Roblox session; the overlay discards access
  codes and private-server join tokens.

The cookie is sent only to `*.roblox.com` over HTTPS, is never logged, and is
never written to the overlay settings or notes. The overlay treats a rejected
session as signed out and shows how to sign in through Quadra instead of
retrying with bad credentials. It does not write cookie rotations back into
Roblox's store.

The current game is detected only from a confirmed join in Quadra's
`roblox.log`, which is recreated on each launch, and is cleared by a leave or
replication disconnect. `server-history.json` fills the History panel and can
supply a missing session start time, but it never creates a live session. If
Roblox is open without an active match, Servers and Badges show the honest
no-active-game state instead of the last history entry. Data is fetched on
launch, when a data panel is opened after it gets stale, when the overlay is
shown again, and when a panel's Refresh button is pressed. There is no
background polling loop.

## Running

From the repository root:

```sh
cargo run -p quadra-overlay
cargo run -p quadra-overlay -- --preview
```

The window is a 1600×900 transparent surface at the top-left of the primary
display. With the KWin script enabled it is maximized, kept above other windows
and excluded from the taskbar.

Optional environment variables:

- `QUADRA_OVERLAY_CONFIG` — alternate path for `overlay.toml` (tests use this).
- `QUADRA_OVERLAY_DATA_DIR` — an extra Quadra data directory for
  `logs/roblox.log` and prefix discovery (useful for tests or a custom install).
- `QUADRA_OVERLAY_SIZE=1920x1080` — initial window size.
- `QUADRA_OVERLAY_WINDOWED=1` — make the window resizable (development).
- `QUADRA_OVERLAY_HIDDEN=1` — reserved for launching without showing the shell.

`--preview` uses the original Fishstrap-style sample dataset and labels it
**Preview data**. Without it, the panes use the live sources above.

### Toggle the overlay

The app owns the DBus name `org.quadrahq.QuadraOverlay`:

```sh
cargo run -p quadra-overlay -- --toggle
gdbus call --session \
  --dest org.quadrahq.QuadraOverlay \
  --object-path /org/quadrahq/QuadraOverlay \
  --method org.quadrahq.QuadraOverlay.Toggle
```

`Toggle`, `Show`, `Hide` and `Ping` are available on that interface. Closing the
overlay minimizes the window, releases keyboard focus and stops the animation
timer; it does not touch the Roblox process.

### KWin script

The Settings panel's **Install shortcut** button writes
`~/.local/share/kwin/scripts/quadra-overlay/` (`metadata.json` and
`contents/code/main.js`) with the shortcut currently in the field. Quadra does
not edit `kwinrc` and does not enable the script silently:

1. Open *System Settings → KWin → KWin Scripts*.
2. Enable **Quadra Overlay**.
3. Keep the overlay process running, or start it from Quadra.

The default shortcut is `Ctrl + Alt + L`. The checked-in copy of the script is
`kwin/quadra-overlay.kwin.js`; the app generates the same script with the
user's shortcut.

The script maximizes the overlay, sets keep-above, and calls `Toggle` over
DBus. It does not identify Roblox by PID yet; the overlay window is only
created while Quadra's overlay process is running.

## Files and privacy

- Settings: `~/.config/quadra/overlay.toml` (or `QUADRA_OVERLAY_CONFIG`).
- Notes: `~/.config/quadra/overlay-notes.txt` with `overlay-notes.txt.bak` as
  the previous successful save and `overlay-notes.saved-at` for the timestamp.
- Writes are atomic (temporary file + `fsync` + rename).
- This build stores no Roblox cookies, does not log request headers, and does
  not retain private-server tokens or access codes.
- External links use `xdg-open`; no URL from an untrusted source is opened.

## Visual comparison

`--screenshot` renders the shell offscreen-ready at 1600×900, captures the
window with Spectacle and exits:

```sh
cargo run -p quadra-overlay -- --preview --screenshot /tmp/quadra-overlay.png
```

The screenshot uses a neutral dark backdrop because there is no Roblox scene in
the process. Side-by-side copies are in `docs/`:

- `docs/reference-1600x900.png` — the supplied Fishstrap reference.
- `docs/quadra-overlay-1600x900.png` — this shell captured with `--screenshot`.

The checked-in screenshot is a preview-data capture, not a claim that every
live panel is populated. Panel geometry (Servers 32,48 524×340; Badges 580,48 460×312;
Games 1064,48 506×370; Notes 32,420 364×456; History 692,544 372×238; Settings
1222,420 348×448; privacy popover 506,636 182×202; dock centred at the bottom)
matches measurements from the reference image.

## Known limitations

- Live Servers and Badges require a confirmed join in Quadra's log. Opening
  Roblox without joining a game leaves them in the no-active-game state; there
  is no PID/window matching for the overlay itself yet.
- Presence and friend lists are not implemented. The dock shows the signed-in
  account and the current server's real occupancy instead.
- Public server cards show Roblox's player count, ping, server FPS and a short
  job id. The API returns no player identities, so avatar stacks are not shown.
- Badge artwork and game thumbnails are not downloaded; the panels use the
  badge/game name and a deterministic letter tile. No fake art is shown.
- Private-server access codes and join tokens are deliberately discarded, so
  the panel lists private servers without a join action.
- Joining a server from the overlay is not implemented; use Quadra's existing
  server and join flows.
- Server regions are not available from the public server API, so the region
  chip is omitted in the live build.
- Fullscreen coexistence depends on KWin's keep-above handling; direct scanout
  fullscreen may still cover the overlay on some drivers.
- Multi-monitor placement uses the primary display. Per-display placement is not
  implemented.
- The browser panel does not embed WebKit; it explains the limitation and can
  open roblox.com in the system browser.
- Wayland does not let the client place itself; panel positions are logical
  coordinates inside the overlay window, not independent native surfaces.
- Acrylic is alpha transparency plus KWin's own blur rules; the app does not
  apply a live blur shader.

## Third-party attribution

See `THIRD_PARTY_NOTICES.md` and `licenses/`. The design is derived from
Fishstrap's overlay (MIT, copyright returnrqt / Fishstrap contributors) and the
pinned WPF UI revision (MIT, Leszek Pomianowski and WPF UI contributors).
Quadra is not affiliated with or endorsed by Fishstrap, WPF UI or RoValra.
