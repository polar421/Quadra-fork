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

This is a working native overlay with live Roblox server, badge, game, history
and online-friend data. The limits below are documented rather than hidden.

| Area | State |
| --- | --- |
| Transparent, undecorated overlay window | Working; compositor blur requested |
| Floating panels, title bars, pin / close / drag, saved layout | Working |
| Bottom dock, friend privacy popover | Working |
| Toasts (corner / floating, slide / side-slide / fade / pop / none) | Working |
| Settings (shortcut, display, panel opacity, toast position / radius / size / opacity / duration) | Working, persisted |
| Notes (autosave, atomic write, recovery copy) | Working, persisted |
| KWin placement on the chosen display, keep-above / maximize and global shortcut via DBus | Working, opt-in script |
| Roblox public servers | **Live** from `games.roblox.com` for the game detected in Quadra's log |
| Roblox badges | **Live** metadata and earned dates from `badges.roblox.com` |
| Roblox games / favorites | **Live** experience search plus favorites from `games.roblox.com`; local favorites are persisted |
| Game history | **Live** from Quadra's local `server-history.json` |
| Roblox artwork | **Live** user and friend headshots, badge icons and experience thumbnails, bounded TTL cache |
| Join actions | Public servers, private servers and history rows launch Roblox deep links |
| Friend data / presence | **Live** online friends and presence from the authenticated session |
| Embedded browser panel | **Fallback** address bar plus system-browser opening; no embedded WebKit |
| Private servers | **Live** names and occupancy; joins use the authenticated access code without displaying it |

The server, badge, game and history panels use Roblox and Quadra data in the
normal build. They show loading, empty and error states instead of inventing
values. The old preview dataset is still available for screenshots and design
work, but only when the process is started with `--preview`.

## Artwork

Avatars, badge icons and experience thumbnails are fetched asynchronously from
Roblox's public thumbnail endpoints when the matching ID is known. Responses
are limited to 2 MiB each and checked against trusted Roblox image hosts before
they are decoded. A global in-memory cache keeps up to 24 MiB for ten minutes
and evicts least-recently-used entries. Images are not written to disk. While a
request is in flight the panel shows a gradient
fallback; entries without a known public ID keep a deterministic fallback tile.
Preview mode uses real public place and badge IDs where available, so a preview
capture can show genuine artwork without pretending the data is live.

The signed-in account avatar and online friend headshots are available to the
dock. The public server API does not expose the identities of players in a
server, so live server cards do not populate player avatar stacks.

## Icons

The overlay's control icons are official Microsoft Fluent System Icons, bundled
as unmodified 24 px Regular and Filled SVGs under `assets/icons/fluent/` and
embedded with `include_str!`. They require no network access and no Node.js or
web runtime. `src/icons.rs` is the semantic registry; UI code refers to
`Icon::Settings`, `Icon::Pin`, `Icon::Warning` and similar names rather than SVG
paths. Regular is the default, while filled variants communicate selected,
pinned, visible and favorite states. Theme colors are applied at render time
through iced's SVG tint, with whole-pixel icon and panel sizing to keep glyphs
crisp at 100/125/150/200% display scaling and fractional KDE Wayland scales.

See `FLUENT_ICON_MAPPING.md`, `ICON_RENDERING.md`, `ICON_LICENSES.md`, and
`ICON_AUDIT.md` for the registry, rendering model, licensing and the pre-change
audit. Icon-only controls have action-specific tooltips; the underlying actions
are unchanged.

## Themes

Overlay appearance is a preset system, separate from Quadra's own CSS themes.
Fishstrap is a permanent built-in preset with a graphite Fluent surface hierarchy,
white text and a jade accent. It is saved as `preset = "fishstrap"` and needs no
CSS import. See [../FISHSTRAP_OVERLAY_THEME.md](../FISHSTRAP_OVERLAY_THEME.md).

## Live data and the Roblox session

Quadra already owns the authenticated Roblox session in its prefix. The overlay
does not create a second login and does not ship a cookie. It reads the existing
`.ROBLOSECURITY` value from Quadra's cookie store only when it needs an
authenticated request:

- Public servers and game metadata: no authentication.
- Badge metadata: no authentication.
- Badge earned dates and favorites: the existing Roblox session.
- Private servers: the existing Roblox session. Access codes stay in memory and
  are only placed into the local `roblox://` launch URI. They are absent from
  logs, settings, panel text and debug output.
- Online friends and presence: the existing Roblox session.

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
shown again, when a panel's Refresh button is pressed, and every 30 seconds
while the overlay is visible. Polling stops while the overlay is hidden.

## Running

From the repository root:

```sh
cargo run -p quadra-overlay
cargo run -p quadra-overlay -- --preview
```

The window is a 1600×900 transparent, undecorated surface. Wayland places it
on the active output. With the KWin script enabled it is moved to the display
selected in Settings (the primary display by default), maximized, kept above
other windows and excluded from the taskbar; the overlay also re-places and
maximizes itself right after its window opens. The
window also asks the compositor for blur and always-on-top placement; both
requests depend on the compositor and are not guaranteed on Wayland.

Optional environment variables:

- `QUADRA_OVERLAY_CONFIG` — alternate path for `overlay.toml` (tests use this).
- `QUADRA_OVERLAY_DATA_DIR` — an extra Quadra data directory for
  `logs/roblox.log` and prefix discovery (useful for tests or a custom install).
- `QUADRA_OVERLAY_SIZE=1920x1080` — initial window size.
- `QUADRA_OVERLAY_WINDOWED=1` — make the window resizable (development).
- `QUADRA_OVERLAY_HIDDEN=1` — reserved for launching without showing the shell.

`--preview` uses the original Fishstrap-style sample dataset and labels it
**Preview data**. Without it, the panes use the live sources above.

The AppImage recipe builds and deploys both `quadra` and `quadra-overlay` into
the same AppDir, with the overlay's own graphics dependencies resolved by
linuxdeploy. Building locally does not overwrite an installed Quadra AppImage.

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

Quadra's **Settings → Overlay → Install KWin script** action writes
`~/.local/share/kwin/scripts/quadra-overlay/` (`metadata.json` and
`contents/code/main.js`) with the shortcut currently in the field. Quadra does
not edit `kwinrc` and does not enable the script silently:

1. Open *System Settings → KWin → KWin Scripts*.
2. Enable **Quadra Overlay**.
3. Keep the overlay process running, or start it from Quadra.

The default shortcut is `Ctrl + Alt + L`. The checked-in copy of the script is
`kwin/quadra-overlay.kwin.js`; the app generates the same script with the
user's shortcut and selected display.

The script moves the overlay to the display selected in the Settings panel
(**Primary** by default) and maximizes it, sets keep-above, and calls `Toggle`
over DBus. The selected output is stored as `display` in `overlay.toml` (an
output name such as `DP-1`); an empty value means "follow the primary display".
If the selected output is disconnected, the script falls back to the primary
display until it comes back. It does not identify Roblox by PID
yet; the overlay window is only created while Quadra's overlay process is
running.

## Files and privacy

- Settings: `~/.config/quadra/overlay.toml` (or `QUADRA_OVERLAY_CONFIG`).
- Notes: `~/.config/quadra/overlay-notes.txt` with `overlay-notes.txt.bak` as
  the previous successful save and `overlay-notes.saved-at` for the timestamp.
- Writes are atomic (temporary file + `fsync` + rename).
- This build stores no Roblox cookies, does not log request headers, and does
  not store private-server access codes in settings, notes or logs.
- Hiding history entries is local to the overlay (`overlay.toml`); it does not
  edit or delete Quadra's `server-history.json`.
- External links use `xdg-open`; no URL from an untrusted source is opened.

## Visual comparison

`--screenshot` waits for the panels to settle, captures the focused overlay
window with Spectacle and exits. Spectacle captures the active window, so the
overlay must have focus when the delay expires:

```sh
cargo run -p quadra-overlay -- --preview --screenshot /tmp/quadra-overlay.png
```

The output is a 1600×900 PNG with an alpha channel; pixels outside the panels
and dock are transparent. Side-by-side copies are in `docs/`:

- `docs/reference-1600x900.png` — the supplied Fishstrap reference.
- `docs/quadra-overlay-1600x900.png` — the current shell as a transparent
  capture, so it can be inspected over any desktop.
- `docs/quadra-overlay-flat-1600x900.png` — the same capture over a neutral
  presentation gradient for easy comparison.
- `docs/quadra-overlay-before-1600x900.png` — the previous capture, which still
  contained the synthetic brown backdrop.
- `docs/compare-before-after-1600x900.png` — the previous capture on the left
  and the current flat capture on the right.
- `docs/compare-1600x900.png` — the current flat capture on the left and the
  Fishstrap reference on the right.
- `docs/icons-before-1920x1080.png` and `docs/icons-after-1920x1080.png` — the
  full overlay before and after the Fluent icon replacement, at 1920×1080.
- `docs/icons-before-settings.png`, `docs/icons-after-settings.png` and
  `docs/icons-before-after-settings.png` — 1:1 Settings-panel comparisons.
- `docs/icons-before-after-header-2x.png` — 2× nearest-neighbor inspection
  crop of the Settings header; the 1:1 captures remain the primary evidence.
- `docs/icons-themes-grid.jpg` and the individual
  `docs/icons-theme-<theme>.jpg` captures — all eight built-in palettes.
- `docs/icons-scale-125.jpg`, `docs/icons-scale-150.jpg` and
  `docs/icons-scale-200.jpg` — KDE display-scale checks on DP-1.

The checked-in capture is preview data, not a claim that every live panel is
populated. No Roblox match was running on the capture host, so the flat image
has a presentation backdrop rather than gameplay. The transparent PNG is the
actual window output. Panel geometry (Servers 32,48 524×340; Badges 580,48
460×312; Games 1064,48 506×370; Notes 32,420 364×456; History 692,544 372×238;
Settings 1222,420 348×448; privacy popover 506,636 182×202; dock centred at the
bottom) matches measurements from the reference image.

## Known limitations

- Live Servers and Badges require a confirmed join in Quadra's log. Opening
  Roblox without joining a game leaves them in the no-active-game state; there
  is no PID/window matching for the overlay itself yet.
- Friend presence depends on Roblox's online-friends endpoint, which can be
  intermittent. The overlay shows only what that endpoint returns; it does not
  invent friends, presence or join targets.
- Public server cards show Roblox's player count, ping, server FPS and a short
  job id. The API returns no player identities, so avatar stacks are not shown.
- Artwork is fetched when an ID is known. Preview entries without a public ID
  keep the fallback tile; live server cards cannot show player avatars because
  the public API returns no player identities.
- Private-server join is offered only when the authenticated listing includes a
  valid access code. A live private join was not exercised on the capture host
  because no Roblox match was running.
- Server regions are not available from the public server API, so the region
  chip is omitted in the live build.
- Fullscreen coexistence depends on KWin's keep-above handling; direct scanout
  fullscreen may still cover the overlay on some drivers.
- Without KWin, Wayland chooses the output for a new window and the overlay
  cannot move itself. On KWin it re-places itself on the selected output
  (`Primary` by default, or the output name chosen in Settings) just after
  mapping; KWin places the new toplevel on the active output first, so a launch
  from another output can show it there for a moment. The display is chosen per
  overlay; per-panel outputs are not implemented.
- `--screenshot` delegates to Spectacle's active-window capture. If focus moves
  during the five-second settle delay, the capture can be a different window.
- The browser panel does not embed WebKit; its address bar opens an http(s)
  address in the system browser. Embedded navigation and history controls are
  deliberately not presented as working.
- Wayland does not let the client place itself; panel positions are logical
  coordinates inside the overlay window, not independent native surfaces.
- The window requests compositor blur (`window::Settings.blur`, forwarded by
  winit). KWin 6.8 no longer exposes the legacy `org_kde_kwin_blur` protocol
  that winit 0.30 speaks, and iced 0.14 does not yet expose
  `ext_background_effect_manager_v1`; on this host the result is the
  translucent gradient glass used in the screenshots. A compositor exposing the
  legacy protocol can apply the request. No client-side blur shader is used.

## Third-party attribution

See `THIRD_PARTY_NOTICES.md`, `ICON_LICENSES.md` and `licenses/`. The design is
derived from Fishstrap's overlay (MIT, copyright returnrqt / Fishstrap
contributors) and the pinned WPF UI revision (MIT, Leszek Pomianowski and WPF
UI contributors). Control icons are Microsoft Fluent System Icons (MIT,
copyright Microsoft Corporation). Quadra is not affiliated with or endorsed by
Fishstrap, WPF UI, Microsoft or RoValra.
