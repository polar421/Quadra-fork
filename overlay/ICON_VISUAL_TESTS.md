# Icon visual tests

Date: 2026-11-29

## Environment

| Item | Value |
| --- | --- |
| Host | KDE Plasma Wayland, KWin 6.8 |
| Primary output | DP-1, 1920×1080, scale 1.00 (restored after the scale matrix) |
| Secondary output | HDMI-A-1, 1600×900, scale 1.00 |
| Overlay design surface | 1600×900, fitted to the output; 1.2× internal layout on DP-1 at 100% |
| Renderer | iced 0.14 / wgpu, native SVG rasterization |
| Build | `quadra-overlay` debug binary from the final source tree |
| Test data | Normal overlay data; the host had no active Roblox match, so Servers/Badges show their honest empty state and the Games panel shows real public thumbnails |

The user's `overlay.toml` and the installed AppImage were not modified. Theme
and display-scale runs used temporary config copies under `/tmp`; display scale
was changed with `kscreen-doctor` and explicitly restored.

## Build and static checks

| Check | Result |
| --- | --- |
| `cargo fmt -p quadra-overlay -- --check` | Pass (after a formatting-only rustfmt pass) |
| `cargo test -p quadra-overlay` | **34 passed, 0 failed** (including the focus-state test) |
| `cargo build -p quadra-overlay` | Pass |
| `cargo build --release -p quadra-overlay` | Pass (final source; optimized build, 2m55s) |
| SVG parse test (`usvg` 0.45) | All 60 assets parse |
| SVG-load / render errors in overlay logs | None observed |
| `bash -n build/appimage/build.sh` | Pass; packaging installs the notices, Fluent MIT text and every referenced license text under `/usr/share/licenses/quadra/` |
| AppImage packaging | Pass; rebuilt to a temporary output path, launched there offline, and the installed AppImage was deliberately left untouched |

The only compiler warning is unrelated pre-existing dead code
(`cli::windowed` is never used). No icon or SVG warning is emitted.

## Before and after

The before capture used the running pre-change overlay binary; the after capture
used the final debug binary. Both are native 1920×1080 screenshots of the same
display and state. No icons were enlarged for the evidence.

| Image | Description |
| --- | --- |
| `docs/icons-before-1920x1080.png` | Old inline line-art icons, full overlay |
| `docs/icons-after-1920x1080.png` | Fluent icons, full overlay |
| `docs/icons-before-settings.png` | Settings panel before, 1:1 crop |
| `docs/icons-after-settings.png` | Settings panel after, 1:1 crop |
| `docs/icons-before-after-settings.png` | Before (left) / after (right), native pixels |
| `docs/icons-before-after-header-2x.png` | Settings-header detail, 2× nearest-neighbor inspection; not used as the primary evidence |

The Settings comparison shows the old faint pin and close marks against the
final gear, pin and dismiss glyphs. The full captures also show the dock,
history controls, empty states, game favorite stars and the notification
preview.

### Active/filled states

The test configuration already has the Servers panel pinned. In the after
capture:

- the Servers title glyph is Filled and its pin control is accent-colored;
- favorite stars in the Games panel are Filled warning-colored glyphs;
- the toast uses a Filled badge glyph;
- the open privacy popover uses the Filled/accent eye control.

Regular vs. Filled pairing is therefore visible in the same screenshot rather
than only in an isolated icon sheet.

## Display scaling

The overlay keeps its 1600×900 design surface fitted to the output. KWin reports
the OS scale and the overlay's layout scale compensates so the physical icon
footprint stays approximately 19 px: 16 design px at 1.2 internal scale, 15.36 at
1.25/0.96, 12.8 at 1.5/0.8 and 9.6 at 2.0/0.6, before the corresponding device
pixel ratio. That is why the controls remain a similar physical size rather than
becoming enormous at 125% or vanishing at 200%.

| OS scale | Result | Evidence |
| --- | --- | --- |
| 100% | Pass; default 1.2 internal layout; crisp, no clipping or blank glyphs | `docs/icons-after-1920x1080.png` |
| 125% | Pass; no blur, uneven stroke, distortion or icon clipping | `docs/icons-scale-125.jpg` |
| 150% | Pass; no blur, uneven stroke, distortion or icon clipping | `docs/icons-scale-150.jpg` |
| 200% | Pass for visible controls; no blur, uneven stroke or distortion | `docs/icons-scale-200.jpg` |

At 200% the Settings panel's lower notification area extends below the viewport
because the existing fixed layout is taller than the logical screen. That is a
layout/scroll limitation, not icon clipping or SVG scaling; all visible icons
remain sharp. No fractional KDE scale other than 125% was available from this
output's scale list; 125% is the fractional Wayland case tested. All scales were
restored to 1.00 and the output modes remained DP-1 mode 2 / HDMI-A-1 mode 35.

## Theme matrix

Eight built-in palettes were generated from `data/themes/*.css`, mapped through
the same fields used by Quadra's “Apply theme” path. Each capture is the Settings
panel at 1:1 on DP-1. No theme changed the registered asset set; only theme
tokens changed.

| Theme | Background type | Result | Capture |
| --- | --- | --- | --- |
| Grid Dark | Dark slate | Pass | `docs/icons-theme-grid-dark.jpg` |
| Grid Light | Light gray | Pass; dark icons remain distinct | `docs/icons-theme-grid-light.jpg` |
| Monochrome | Black / white | Pass; maximum-contrast monochrome | `docs/icons-theme-monochrome.jpg` |
| Aurora | Dark violet, pink accent | Pass | `docs/icons-theme-aurora.jpg` |
| Ember | Dark brown, orange accent | Pass | `docs/icons-theme-ember.jpg` |
| Paper | Warm light, teal accent | Pass; dark icons on light surfaces | `docs/icons-theme-paper.jpg` |
| Phosphor | Near-black green, phosphor accent | Pass | `docs/icons-theme-phosphor.jpg` |
| Prism | Dark indigo, violet accent | Pass | `docs/icons-theme-prism.jpg` |

Contact sheet: `docs/icons-themes-grid.jpg`.

**Follow Quadra** resolves to the active Quadra theme rather than being a
separate palette; the eight built-in palettes cover its possible targets.
**Custom** is represented by every generated theme above because each temp
config sets individual color values rather than a preset. **Fishstrap** is an
animation style (`AnimationStyle::Fishstrap`), not a color theme, so it has no
separate icon palette; it inherits the selected theme colors.

Success, warning, danger and muted tokens are used by the icon registry. The
warning token is visible in the favorite stars; the toast badge uses its
semantic color; text, secondary, tertiary and accent tokens are visible across
the header and action controls. A deliberate live error state was not forced, so
the warning/error icon on a failing data panel was code-reviewed rather than
captured.

A separate `--preview` launch was inspected at 1:1 to verify the server-card
metadata icons: the preview uptime row now uses the official Timer (`Uptime`)
asset instead of borrowing the latency gauge, while performance keeps the bars
icon and the version row keeps the server icon. The preview run logged no SVG
or rendering errors.

## Functional checks and limits

The icon change touched drawing, sizing, tooltips and semantic selection. The
focus follow-up adds `Message::FocusNext`/`FocusPrevious`, Tab/Shift+Tab
handling, and the `focus::focusable` wrapper; icon actions, panel actions,
launch paths and persistence are unchanged. `icon_button` still sends the same
message through `.on_press(...)`; Enter and Space send that message when the
control is focused.

Not exercised in this automated pass:

- Hover, pressed and tooltip appearance. This host's automation does not
  synthesize pointer or keyboard input, and no real user input was driven to
  avoid interfering with the desktop. Tooltip labels and positions are
  implemented in `widgets.rs`; title-bar tooltips use a below-button position so
  they are not clipped at the top of the screen.
- Real keyboard input for focus and activation. The focus ring was captured by
  invoking iced's `focus_next` operation from a temporary screenshot-only task,
  then that hook was removed. Tab/Shift+Tab and Enter/Space were not driven by
  synthetic input; their paths are compiled and the focus state has a unit test.
- Screen-reader accessible names. iced 0.14 has no accessibility tree; the
  labels remain tooltip-only. The exact limitation and upgrade/fork options are
  documented in `ICON_RENDERING.md`.
- Clicking every control to re-verify behavior. The callbacks and messages were
  not edited, and the test suite still passes; interactive click-through is left
  for manual verification.
- A live Roblox error panel and a live private-server join. These were not
  available during the screenshot run.
- The AppImage's full Quadra main window. The packaged overlay was launched
  offline with preview data; the main window was only checked with `--help`.

## Reproducing

```sh
cd iced-ui
cargo fmt -p quadra-overlay -- --check
cargo test -p quadra-overlay
cargo build -p quadra-overlay
cargo build --release -p quadra-overlay
./target/debug/quadra-overlay
```

For a capture, Spectacle's active-window mode was used after the overlay was
focused. Display-scale checks used:

```sh
kscreen-doctor output.DP-1.scale.1.25
# launch the overlay, capture, then restore:
kscreen-doctor output.DP-1.scale.1
```
