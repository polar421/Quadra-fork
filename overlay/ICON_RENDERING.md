# Icon rendering

## Asset loading

`overlay/src/icons.rs` embeds each SVG with `include_str!`. The bytes are part
of the `quadra-overlay` binary; no filesystem lookup, network request, icon
package, Node.js runtime or extra runtime dependency is involved. The AppImage
therefore carries the controls with it and works offline.

The registry exposes:

```rust
icon(kind, size, color)              // Regular
icon_filled(kind, size, color)       // Filled
icon_active(kind, active, size, color) // Filled when active, accent supplied by caller
icon_variant(kind, variant, size, color)
```

Application code uses semantic identifiers (`Icon::Pin`, `Icon::Warning`,
`Icon::Star`, …). SVG filenames appear only in the registry match arms.

## Tint and themes

Official Fluent SVGs contain `fill="#212121"`. Quadra does **not** rewrite those
strings. `icon_variant` passes the current theme color through
`iced::widget::svg::Style { color: Some(color) }`; the iced SVG pipeline applies
that tint to the non-transparent pixels while preserving the vector's alpha
coverage. This keeps the upstream geometry and the upstream file bytes intact.

Colors are resolved by `overlay/src/style.rs` from the active
`ThemeSettings`/`Appearance` configuration: text, secondary text, tertiary text,
accent, warning, success and danger tokens. The same token is used for Regular
and Filled variants, so a pinned pin keeps its accent fill when it changes
state, and a light theme does not retain a hard-coded dark icon color.

The supported theme presets and custom colors all flow through these tokens.
The icon layer has no hard-coded foreground color.

## Sizing and pixel alignment

- `sized(base, scale)` multiplies by the overlay's layout scale and text scale,
  then rounds.
- `icon_variant` rounds the final dimension again and clamps it to at least one
  logical pixel.
- Icons use `Length::Fixed(size)` for both axes and `ContentFit::Contain`, so
  they stay square and centered rather than stretching.
- `app::panel_layer` rounds panel x, y, width and height to whole logical
  pixels. This prevents a fractional GPU offset from resampling an otherwise
  sharp rasterization on 125/150/200% displays and at the overlay's internal
  1.2× design scale.

The SVG masters are 24 px. Rendering at 16–20 px is an intentional optical
reduction of a vector, not an upscale of a low-resolution raster. The renderer
rasterizes at the glyph's physical size; it never scales a cached bitmap up.

## Caching

A `LazyLock<HashMap<(Icon, IconVariant), Handle>>` creates one immutable
`Handle` per semantic icon/variant pair. Handles are cloned for each draw.
`Handle::from_memory` is content-addressed, and iced's SVG cache keys the parsed
and rasterized image by handle, physical width, physical height and tint. The
result is one parse per asset per process and one raster per size/tint
combination, not a new SVG document per frame.

## Interaction and accessibility

- Every icon-only control is built by `icon_button` or
  `icon_button_target`, which wrap the glyph in a larger square button. The
  favorite star and dock friend-invite control use the same
  `focus::focusable` wrapper around their custom buttons.
- Standard panel/browser actions use a 32 px minimum box (scaled by the layout);
  title-bar buttons are 28 px to fit the existing 30 px header; the dock uses
  30 px. Glyphs are centered and never touch the bounds.
- The button's `label` is used by `icon_tooltip`. Labels describe the action,
  not the shape: “Pin panel”/“Unpin panel”, “Close panel”, “Hide overlay”,
  “Dismiss notification”, “Hide from history”, “Show hidden history”, “Go
  back”, “Reload page”, “Privacy settings”, “Friend invites”.
- The underlying messages and actions are unchanged. The icon update does not
  alter panel closing, pinning, visibility, navigation, launch or data behavior.
- Icon-only controls participate in keyboard focus. `focus::focusable` wraps
  the existing button in a focusable widget; Tab and Shift+Tab call iced's
  `focus_next`/`focus_previous`, Enter and Space publish the same message as a
  mouse press, and the focused control draws a 2 px accent ring. This shares
  iced's focus chain with text inputs and the notes editor. Text-only buttons
  and sliders do not implement iced 0.14's `Focusable` trait and remain
  mouse-only.
- Iced 0.14.0 has no accessibility tree. The locked dependency graph contains
  no `accesskit` crate; the `Widget` trait has no accessibility-node hook;
  `iced_widget::button` has no keyboard branch and its `Status` only covers
  active, hovered, pressed and disabled; and `tooltip` opens only from pointer
  hover. The labels in `IconControl::action()` therefore cannot be attached as
  screen-reader accessible names. They remain the single source for tooltips
  and a future accessibility adapter.
- The concrete path for names is an upstream or vendored accessibility layer:
  add `accesskit_winit` plus accessibility nodes to the widget tree, either by
  carrying the System76 `pop-os/iced` fork, by rebasing one of the upstream
  accessibility PRs (#1849 or #3111), or by attaching a parallel AccessKit tree
  to the winit window and mapping these control bounds/actions. Upstream issue
  #552 is still open and no AccessKit integration is merged in iced 0.14, so
  none of these is a drop-in change. References:
  <https://github.com/iced-rs/iced/issues/552>,
  <https://github.com/iced-rs/iced/pull/1849>,
  <https://github.com/iced-rs/iced/pull/3111>,
  <https://github.com/pop-os/iced>.
- The overlay has no disabled icon controls. The button style still supports
  iced's disabled state, and icon tint colors come from the active theme's
  disabled/secondary tokens; no disabled visual was invented for controls that
  are always available.

## Fallback behavior

The asset set is compile-time checked. `icons::tests` verifies that all 60
assets have the expected 24 px `viewBox`, contain official Fluent fill geometry,
are not duplicate registrations, have distinct Regular/Filled artwork, and parse
successfully with `usvg` 0.45.

If a registry lookup ever fails at runtime (a programming error rather than a
missing download), `handle()` deliberately falls back to the official Regular
`Warning` icon instead of drawing a blank hole. A malformed asset is caught by
the parse test before release. iced also logs SVG parse failures; the test host
showed no such warnings during the captures. There is no silent network fallback
because there is no network path for icons.

## Performance and packaging

The complete asset directory is 248 KiB (60 SVG files plus the MIT license and
provenance note). The only new dependency is `usvg` as a dev-dependency for the
parse test; it is not linked into the shipped binary. The runtime uses iced's
existing SVG renderer and adds one small handle map. Startup does not parse all
60 files eagerly; handles are built lazily on first use, and only icons actually
drawn are rasterized.
