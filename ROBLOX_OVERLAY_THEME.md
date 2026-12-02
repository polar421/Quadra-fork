# Roblox Overlay Theme

Roblox is a permanent, built-in appearance for the Quadra native overlay. It is a
first-class `ThemePreset`, not a CSS import, a renamed Grid Dark, or a main-app theme.

Applying it changes every overlay surface at once: panels, title strips, cards,
search and input fields, segmented controls, buttons, icon buttons, menus, popovers,
toasts, the privacy popover, selection states, borders and the bottom dock. The main
Quadra application's own `Theme` list and Appearance page are unchanged.

Selecting the card stages the preset and updates the Overlay preview immediately;
Apply commits it to the already-open overlay, exactly like every other built-in
preset. Selection never changes the saved appearance preferences.

## Design

The theme follows Roblox's dark interface: deep ink window chrome, layered charcoal
surfaces, high-contrast white type, muted gray metadata and the light blue used for
links, focus rings and selection. Geometry stays within Quadra's own controls:
8 px corners, 1 px rims and an 8 px spacing rhythm in the preview. The live overlay
continues to honor the user's radius, border, opacity, font and animation settings,
so selecting Roblox cannot leak geometry into Dark, Phosphor or another preset.

The palette is defined once in `overlay-config/src/roblox.rs` and consumed by both
the overlay runtime and the main app's Overlay settings card.

## Palette

| Token | Value | Used for |
| --- | --- | --- |
| `PANEL` | `#191a1f` | Window and panel base |
| `HEADER` | `#121215` | Panel title strips |
| `SURFACE` | `#1f2027` | Cards, badges, game tiles and elevated content |
| `ELEVATED` | `#2a2b32` | Raised cards, selected segment fills and notification samples |
| `TEXT` | `#f7f7f8` | Primary text and icons |
| `TEXT_SECONDARY` | `#bcbec8` | Secondary labels and metadata |
| `TEXT_DISABLED` | `#9aa0af` | Disabled control labels; brightened from Roblox's muted gray for readable disabled states |
| `ACCENT` | `#70a0ff` | Selection, active navigation, sliders, checks and highlights |
| `BORDER` | `#494d5a` | Panel and card rims, with the existing border-opacity control |
| `BUTTON` | `#2a2b32` | Buttons and control backgrounds |
| `BUTTON_HOVER` | `#35363d` | Hovered and pressed controls |
| `DOCK` | `#121215` | Bottom dock surface |
| `NOTIFICATION` | `#1f2027` | Toasts, menus and popovers |
| `SHADOW` | `#000000` | Elevation shadow |
| `CORNER_RADIUS` | `8.0` | Preview corner geometry |
| `BORDER_WIDTH` | `1.0` | Preview rim width |
| `SPACING` | `8.0` | Preview spacing unit |
| `ELEVATION` | `4.0` | Preview shadow elevation |

Measured contrast against the panel: primary text 16.23:1, secondary text 9.38:1,
disabled text 6.64:1, accent 6.75:1. Disabled text stays at 5.38:1 on elevated and
button surfaces and 4.59:1 on the hover surface, clearing 4.5:1 on every control
background. The accent is used for interactive states and iconography; primary
labels stay on the high-contrast text tokens.

## Implementation

| File | Change |
| --- | --- |
| `overlay-config/src/roblox.rs` | Central tokens, the `theme()` builder and legacy-stock detection |
| `overlay-config/src/lib.rs` | `ThemePreset::Roblox`, its `ALL` entry, label, migration and persistence tests |
| `src/pages/settings/overlay.rs` | Grid card, dedicated Roblox preview and palette tests |
| `overlay/src/style.rs` | Roblox-scoped `HEADER`, `ELEVATED` and `TEXT_DISABLED` consumption and regression tests |

The theme is registered between Prism and Custom, keeping the existing three-column
grid order. The selector is the existing overlay Appearance page at
**Quadra → Settings → Overlay → Overlay Appearance**; the in-game Settings panel is
the live overlay's own layout and opacity panel and has no duplicate theme registry.
The preset is serialized as `preset = "roblox"` in `~/.config/quadra/overlay.toml`
and is saved by the same Apply path as every other preset. The overlay reloads the
running palette through the existing DBus path. No CSS file, network access or
first-run setup is involved.

Saved configurations from the previous overlay preset still load: the old preset
and animation names are accepted during deserialization. A stock previous palette is
migrated to the Roblox palette, while an edited previous palette is preserved as
Custom rather than overwritten. The combined open/close motion is unchanged and is
now labeled **Combined**.

The card has its own composition: a compact title strip, a left navigation rail with
an active blue item, elevated content cards and a dock strip. It uses the Roblox
palette and preview geometry, the same card dimensions, selection checkmark and grid
behavior as the other themes, and deliberately shows its own geometry even when the
live overlay is set to square corners.
