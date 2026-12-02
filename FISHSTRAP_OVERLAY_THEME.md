# Fishstrap Overlay Theme

Fishstrap is now a permanent, built-in theme for the Quadra native overlay. It is a
first-class `ThemePreset`, not a CSS import, a renamed Grid Dark, or a main-app theme.

Applying it changes every overlay surface at once: panels, title strips, cards,
search/input fields, segmented controls, buttons, icon buttons, menus, popovers,
toasts, the privacy popover, selection states, borders and the bottom dock. The
main Quadra application's own `Theme` list and Appearance page are unchanged.

Selecting the card stages the preset and updates the Overlay preview immediately;
Apply commits it to the already-open overlay, exactly like every other built-in
preset. Selection never changes the saved appearance preferences.

## Design references

- The supplied Fishstrap overlay reference screenshot, especially its graphite
  panel bodies, dark title strips, translucent layering, white type, green accent
  and compact Fluent controls.
- [Fishstrap](https://github.com/fishstrap/fishstrap) and
  [Fishstrap overlay PR #1507](https://github.com/fishstrap/fishstrap/pull/1507).
- [WPFUI](https://github.com/lepoco/wpfui), particularly its Fluent dark surface
  hierarchy: `#FF202020` application background, white and translucent white text,
  low-alpha white cards, layer fills and surface strokes.

The result uses the WPFUI/Fishstrap surface hierarchy rather than copying WPF
controls: a graphite application base, elevated card surfaces, low-contrast gray
borders, white primary text, muted gray secondary text and a restrained jade accent.
Geometry remains Quadra's own: the preview card uses a compact 0.7 scale of the
8 px reference corners (5.6 px content, 7.6 px outer), 1 px reference borders, an
8 px spacing rhythm and a soft shadow. The live overlay
continues to honor the user's existing radius, border, opacity, font and animation
preferences, as every overlay theme already does. Selecting a theme never changes
those preferences, so a Fishstrap visit cannot leak geometry into Dark, Phosphor or
any other preset.

Typography stays on the overlay's bundled Inter, a close stand-in for Fluent's Segoe
UI, unless the user picks another installed font. The Fluent System Icons keep their
Regular and Filled variants and take their tint from the active palette.

## Palette

The single source of truth is `overlay-config/src/fishstrap.rs`. The palette module
is consumed by both the overlay runtime and the main app's Overlay settings card, so
there is no second copy of the values.

| Token | Value | Used for |
| --- | --- | --- |
| `PANEL` | `#202020` | Window and panel base |
| `HEADER` | `#1c1c1c` | Panel title strips |
| `SURFACE` | `#2d2d2d` | Cards, badges, game tiles and elevated content |
| `ELEVATED` | `#333333` | Raised content in the preview, selected segment fills in the live overlay and the middle notification sample bar |
| `TEXT` | `#ffffff` | Primary text and Fluent icons |
| `TEXT_SECONDARY` | `#c7c7c7` | Secondary labels and metadata |
| `TEXT_DISABLED` | `#8a8a8a` | Disabled control labels in the live overlay and preview |
| `ACCENT` | `#3b8f6a` | Selection, active navigation, sliders, checks and highlights |
| `BORDER` | `#6b6b6b` | Panel and card rims (alpha applied by the existing border tokens) |
| `BUTTON` | `#323232` | Buttons and control backgrounds |
| `BUTTON_HOVER` | `#3e3e3e` | Hovered and pressed controls |
| `DOCK` | `#181818` | Bottom dock surface |
| `NOTIFICATION` | `#262626` | Toasts, menus and popovers |
| `SHADOW` | `#000000` | Elevation shadow |
| `CORNER_RADIUS` | `8.0` | Fishstrap reference geometry |
| `BORDER_WIDTH` | `1.0` | Fishstrap reference rim width |
| `SPACING` | `8.0` | Fishstrap reference spacing unit |
| `ELEVATION` | `4.0` | Fishstrap reference shadow blur/elevation |

Measured contrast against the panel: primary text 16.29:1, secondary text 9.64:1,
accent 4.13:1. The accent is used for UI state, selection fills and iconography;
primary labels stay on the high-contrast text tokens.

## Implementation

| File | Change |
| --- | --- |
| `overlay-config/src/fishstrap.rs` | Central Fishstrap tokens and the `theme()` builder |
| `overlay-config/src/lib.rs` | `ThemePreset::Fishstrap`, its `ALL` entry, label, persistence test |
| `src/pages/settings/overlay.rs` | Grid card, dedicated Fishstrap preview, grid selection, switch/palette tests |
| `overlay/src/style.rs` | Fishstrap-scoped `HEADER`/`ELEVATED`/`TEXT_DISABLED` consumption, rim/active-state coverage and regression tests |
| `src/backend/overlay.rs` | Correct `Ping` reply type so the app detects a running overlay |

The theme is registered between Prism and Custom, so the existing three-column grid
keeps its established order and Fishstrap appears in the final built-in row next to
Custom. The selector is the existing overlay Appearance page at
**Quadra → Settings → Overlay → Overlay Appearance**; the in-game Settings panel is
the live overlay's own layout/opacity panel, matching the existing architecture, and
has no duplicate theme registry. Fishstrap is serialized as `preset = "fishstrap"` in
`~/.config/quadra/overlay.toml` and is saved by the same Apply path as every other
preset. The overlay reloads the running palette through the existing DBus reload
path; the app now reads the service's `Ping` reply correctly, so Apply reports the
live refresh instead of saying it will apply on next open. No CSS file, network
access or first-run setup is involved.

### Reference comparison

| Aspect | Fishstrap / WPFUI reference | Quadra implementation |
| --- | --- | --- |
| Base surface | `#202020` Fluent application background | `PANEL` `#202020` |
| Elevated content | Low-alpha white cards over the base, reading around `#2d2d2d` | `SURFACE` `#2d2d2d`, `ELEVATED` `#333333` |
| Text | White primary, translucent white secondary | `#ffffff` primary, `#c7c7c7` secondary |
| Accent | Muted green check/selection identity | `#3b8f6a` selection, checks, sliders, active navigation |
| Corners | Compact Fluent radii, roughly 8 px | Compact 0.7 scale of the 8 px reference (5.6 px content, 7.6 px outer); live overlay respects the user's radius setting |
| Rims | Subtle surface strokes | `#6b6b6b` token with the existing border-opacity control |
| Navigation | Left rail with active selection | Fluent rail in the card preview; existing overlay nav and segmented controls use the accent |
| Elevation | Soft dark elevation | `SHADOW`/`ELEVATION` tokens; preview uses a soft 4 px shadow, live panels use the existing shadow switch |
| Motion | Fishstrap lifts, scales and fades | Existing `AnimationStyle::Fishstrap` remains available and is the overlay default |

The overlay does not port WPF controls: buttons, toggles, sliders, fields, menus,
popovers and tooltips remain the native Rust/Iced widgets and the Fluent icon set.
The live style layer consumes `ELEVATED` for selected segment fills,
`TEXT_DISABLED` for disabled button states and `HEADER` for the panel title strip,
so those tokens are not preview-only. In Fishstrap, the Settings notification
preview's sample bars follow the palette; other presets keep their previous
orange/dark/yellow samples.

The card has its own composition rather than reusing the generic preview: a compact
Fluent title strip, a left navigation rail with an active green item, elevated content
cards and a dock strip. It uses the Fishstrap palette, its own compact 5.6 px/1 px
preview geometry (the 8 px reference scaled to fit the card) and elevation token, and
the same card dimensions, selection checkmark and grid behavior as the existing
themes. The preview deliberately shows the theme's
reference geometry even when the live overlay is set to square corners, so the card
still communicates Fishstrap's identity.

### Reference samples

Colours sampled from the supplied Fishstrap overlay screenshot line up with the
tokens: panel bodies sit around `#222222`, elevated cards around `#292929` to
`#2d2d2d`, the dock around `#1f1f1f`, and the green selection range runs from a muted
`#3d753a` to bright `#93dab4` highlights. The palette keeps the muted end as its accent
(`#3b8f6a`) so selection and progress states stay readable without turning neon.

## Screenshots

All screenshots were captured from the running binaries on a headless Weston
compositor (a 1600 × 900 output for the overlay and a 1600 × 1200 output for the
taller settings window, with an isolated XDG config, a private DBus session and
Xwayland). The overlay was started with `--preview`, so game, history, badge, server
and notification values are clearly mock preview data and not live Roblox data; the
Notes editor is intentionally empty and is not saved.

### Appearance grid with Fishstrap

![Appearance grid showing Fishstrap](fishstrap-overlay-screenshots/appearance-grid.png)

### Fishstrap selected

![Fishstrap selected with checkmark](fishstrap-overlay-screenshots/appearance-fishstrap-selected.png)

### Applied state

![Fishstrap applied with confirmation](fishstrap-overlay-screenshots/appearance-applied.png)

### Servers panel

![Fishstrap Servers panel](fishstrap-overlay-screenshots/overlay-servers.png)

### Notes panel

![Fishstrap Notes panel](fishstrap-overlay-screenshots/overlay-notes.png)

### Bottom dock

![Fishstrap bottom dock](fishstrap-overlay-screenshots/overlay-dock.png)

### Several panels open

![Fishstrap overlay with several panels](fishstrap-overlay-screenshots/overlay-multiple-panels.png)

The Settings panel capture also shows the notification preview and the same graphite
and jade treatment:

![Fishstrap Settings and notifications](fishstrap-overlay-screenshots/overlay-settings.png)

The main window's Grid Dark chrome is unchanged in every capture; only the Overlay
settings content and the native overlay use Fishstrap.

## Verification

Commands run in this worktree:

```text
cargo fmt --all -- --check

cargo test -p overlay-config --locked
    13 passed

cargo test -p quadra-overlay --locked
    54 passed

cargo test -p quadra --bin quadra --locked
    242 passed, 2 ignored

cargo build --release --locked
    built target/release/quadra

cargo build -p quadra-overlay --release --locked
    built target/release/quadra-overlay
```

The final release pair was exercised together under headless Weston with a private
DBus session: selecting Fishstrap, Apply, the saved `preset = "fishstrap"`, the
overlay repaint, `Ping`, and restart retention all passed. A second release run at
35% panel opacity confirmed that the title strip fades with the panel body.

The tests cover:

- the Fishstrap preset round-tripping through `overlay.toml` with its own colors;
- Fishstrap's palette being valid, readable and distinct from the default palette;
- Fishstrap appearing in `ThemePreset::ALL` alongside every existing theme;
- selecting Fishstrap, switching to Dark and switching back restoring the Fishstrap
  palette while corner radius and border width stay untouched;
- the existing built-in palettes remaining valid;
- the overlay's rim/active-state test including Fishstrap;
- the live style resolving Fishstrap's `HEADER`, `ELEVATED` and `TEXT_DISABLED`
  tokens for title strips, selected segment fills and disabled quiet, icon, dock
  and light buttons;
- the Fishstrap title strip taking the panel opacity, and the notification preview
  samples switching to the palette only for Fishstrap;
- the preset gate keeping previous disabled-control colours and title-strip
  gradient for every non-Fishstrap preset, so the Fishstrap treatment does not
  alter existing themes;
- the main app's and overlay's pre-existing theme import/export, layout, animation,
  dock, notes and notification tests.

Manual checks against the running overlay:

1. Fishstrap appears in the Overlay Appearance grid as a permanent card.
2. The card shows the dedicated Fishstrap preview and the label `Fishstrap`.
3. One click selects it, shows the checkmark and focus ring, and changes the live
   preview to graphite/jade.
4. Apply wrote `preset = "fishstrap"` and the full saved Fishstrap palette to the
   isolated overlay config while leaving `appearance.corner_radius = 10.0` and
   `appearance.border_width = 1.5` unchanged. The extended constants (`HEADER`,
   `ELEVATED`, `TEXT_DISABLED`, geometry) are derived design tokens, not extra saved
   fields.
5. Apply reported "Applied to the overlay and saved." and the already-open overlay
   changed in place, with no restart.
6. Restarting the overlay from that saved config retained the Fishstrap appearance.
7. The Servers, Badges, Games, Notes, Game history, Settings and Privacy panels, the
   dock, darker title strips, icon buttons, segmented controls, search fields,
   sliders and the notification preview's accent bars all rendered from the same
   graphite/jade palette.
8. Switching to Phosphor in the grid applied to the open overlay immediately, and
   switching back to Fishstrap restored the graphite/jade palette in place. The
   focused unit test also covers switching to Dark and back; the Apply path is shared
   by every preset.
9. A modified Fishstrap theme file imports as Custom instead of leaving the preview on
   stock Fishstrap colors while the live overlay uses the imported colors.
10. A separate pinned Servers window repainted from Fishstrap to Phosphor and back
    after Apply, without restarting either window. KWin itself was unavailable, so
    the window reported that it could not apply the native pin, but the separate
    window and its live palette refresh were verified.

### Limitations

- The visual checks ran under a headless Weston compositor with mock preview data.
  Real Roblox, KWin placement/pinning and hardware compositor blur were not available
  in this environment. The pinned Servers panel opened as its own window and its
  palette refresh was verified, but KWin's native pin/placement was not.
- The full-grid captures are 800 × 880 from the taller headless output, and the
  applied-state capture is 800 × 640 from the 1600 × 900 session so the confirmation
  line stays fully visible. The overlay captures are the full 1600 × 900 design
  surface or crops of it.
- The overlay's theme-file import dialog was not driven in this headless session. Its
  import/export code is untouched, and the Fishstrap theme-file round-trip is covered
  by the config test. Quadra's separate **Import CSS theme** card is also untouched:
  Fishstrap is a preset, never a CSS import, and never appears in that dialog.
- The worktree remains uncommitted and unpushed, as requested.
