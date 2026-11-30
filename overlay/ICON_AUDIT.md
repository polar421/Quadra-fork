# Quadra overlay icon audit

Date: 2026-11-29

This audit covers every UI control icon in `quadra-overlay` before the Fluent
replacement. Game artwork, avatars, badge artwork and experience thumbnails are
content imagery rather than control icons; they were inspected but deliberately
left unchanged.

## Existing source

All control icons lived in `overlay/src/icons.rs` as 22 hand-authored SVG path
fragments. They were not PNG, JPEG or emoji assets. Each `Icon` was wrapped at
render time in a generated 24-unit `viewBox` document with:

- `fill="none"`
- `stroke-width="1.7"`
- round caps and joins
- a stroke color and `opacity` interpolated from the current theme color
- `ContentFit::Contain`

The wrapper was rebuilt by `icon()` on every call and passed to
`Handle::from_memory`; there was no icon registry, no bundled artwork and no
Regular/Filled pairing. `is_filled()` only classified the three filled shapes
(`Play`, `Dots`, and no other use).

## Inventory and quality problems

| Area | Old icon | Where it was used | Old glyph size | Problem |
| --- | --- | --- | ---: | --- |
| Panel titles | `Servers`, `Badges`, `Games`, `Notes`, `History`, `Settings`, `Browser` | Seven title bars and empty states | 11–12 px | 24-unit line art reduced to roughly 0.8 px strokes; no selected/filled state |
| Title controls | `Pin`, `Close` | Every panel title bar | 12 px | Low contrast, undersized hit area, no tooltip |
| Dock | `Games`, `Eye`, `Users`, `Plus`, `Dots`, `Close` | Bottom dock, friend invite, privacy | 9–12 px | Mixed meanings and weights; `Dots` was filled while neighbours were outline |
| Servers | `Signal`, `Servers`, `Lock`, `Play`, `Refresh`, `External` | Server cards, preview uptime, empty and error states | 9–13 px | One `Signal` glyph meant FPS, ping, preview uptime and errors; lock and play were line art; no tooltip on retry |
| Games | `Search`, `Spark`, `Refresh` | Search field, favorite filter, empty state | 10–11 px | `Spark` meant both favorites and generic sparkle |
| Badges | `Badges`, `Trash` | Badge fallback art, hide badge | 11–34 px | The same 24-unit stroke glyph was stretched from 11 to 34 px |
| Notes | `Trash` | Clear notes | 10 px | Tiny destructive action; no tooltip |
| History | `History`, `Signal`, `Trash`, `ChevronDown` | Session row, clear/hide controls | 9–12 px | `Signal` used for a joined-server status; no explicit hide/restore semantics |
| Browser | `ChevronDown`, `Refresh`, `Spark` | Back, forward, reload, fallback | 11 px | Both Back and Forward used the same downward chevron; no accessible labels |
| Toast | `Spark`, `Users`, `Badges`, `Servers`, `Close` | Toast header, main icon, dismiss | 9–14 px | Main icon was not filled; close target was tiny |
| Privacy | `Eye`, `Lock`, `External`, `Check` | Privacy popover | 10–18 px | Eye toggle had no filled active variant; generic external-link icon |
| Empty/loading states | `Servers`, `Badges`, `Games`, `Browser`, `Refresh` | Panel placeholders and retries | 22–34 px | Thin outline artwork became visually weak when enlarged |

No context menus, toolbar PNGs, JPEG control icons, Unicode glyph icons, emoji
icons or hard-coded text substitutes were found in the overlay. There are also
no minimize/maximize controls, download/upload controls or disabled icon
buttons in this overlay; title-bar controls are pin and close only. The content
images loaded from Roblox remain raster content and were not candidates for
replacement.

## Rendering causes

The perceived blur was a combination of factors, not one low-resolution asset:

1. **Effective stroke width.** A `1.7` unit stroke in a `24` unit viewBox is
   `1.7 / 24 = 0.071` of the icon box. At a 10–12 px render that is a
   0.7–0.85 px stroke. The rasterizer spreads it over adjacent pixels with
   partial alpha, producing the faded, soft appearance visible in the before
   screenshots.
2. **Glyph size.** Most toolbar glyphs were 9–12 px. Fine detail such as the
   gear teeth, badge ribbon and server slots could not resolve at that size.
3. **Fractional layout offsets.** Panels were positioned from saved logical
   coordinates multiplied by the overlay scale (for example `1.2` on the
   1920×1080 test display) without snapping. A panel at `1222 × 1.2 = 1466.4`
   was composited at a fractional device offset, resampling both its text and
   its already-rasterized icon.
4. **Rebuilt SVG handles.** The SVG XML, including a new color string, was
   formatted and parsed again for every icon draw. The renderer could not use a
   stable, content-addressed handle as effectively as it can with immutable
   bundled assets.
5. **No state family.** There was no intentional Filled counterpart for active
   navigation, pinned panels, visible privacy, or favorite state. Active and
   inactive controls therefore had the same visual weight.
6. **Semantic collisions.** `Signal` represented FPS, ping and errors;
   `ChevronDown` represented both Back and Forward; `Spark` represented both
   favorites and a generic sparkle. The artwork could not communicate the
   action reliably, regardless of its sharpness.
7. **No accessible names for most icon-only controls.** Several icon buttons
   had no tooltip or label, so the icon was the only clue to the action.
8. **Inconsistent button boxes.** Glyphs ranged from 9 to 15 px inside
   containers that ranged from roughly 18 to 30 px, with no shared target-size
   rule.

## What was not the cause

- The icons were vector paths, so there was no low-resolution PNG to upscale.
- The renderer was already rasterizing SVG at device resolution; the problem
  was the source stroke weight, the very small display size, fractional panel
  placement and the lack of a coherent state system.
- Game thumbnails, avatars and badges are intentionally raster content fetched
  from Roblox. Replacing those with system icons would destroy meaning.

## Resulting direction

The replacement uses official Microsoft Fluent System Icons 24 px Regular and
Filled SVG masters, a semantic registry, whole-logical-pixel icon sizes and
panel offsets, renderer-supported tinting through `svg::Style.color`, a cached
handle per asset, and tooltips for icon-only controls. The detailed mapping is
in `FLUENT_ICON_MAPPING.md`; the rendering pipeline is in `ICON_RENDERING.md`.
