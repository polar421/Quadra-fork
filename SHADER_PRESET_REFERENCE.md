# Shader preset reference

All effects are procedural WGSL. Defaults are dark-theme friendly; light themes still work because every scene blends against `scene.base` and the brightness test swaps motes to ink when the window is light.

## Showcase effects

### Warp

Deep-space tunnel with fast radial light streaks, a soft central nebula and rare coloured stars.

- Lights: **Nebula** `#5b4dff`, **Stars** `#d6e6ff`, **Rare stars** `#ff9de2`.
- Particles: yes (130 at Balanced, scaled by density and quality).
- Pacing: 30 fps at Balanced; 20 fps at Low, 41 fps at High.
- Glow texture: 8 px per texel at Balanced, lower resolution at Low.
- Good custom palettes: blue/purple (`#4c6fff`, `#b388ff`, `#e8f0ff`), cyan/white, magenta/indigo.

### Rain

Dark storm with slanted rain layers, drifting mist and occasional lightning.

- Lights: **Rain** `#9ec9ff`, **Lightning** `#d2e2ff`.
- Particles: yes (150 at Balanced).
- Pacing: 30 fps at Balanced.
- Glow texture: 8 px per texel at Balanced.
- Density makes the rain heavier or lighter; speed changes fall speed; intensity changes mist and lightning brightness.

### Lava

Domain-warped molten flow with broad wax bodies and thin glowing veins, moving slowly enough to sit behind text.

- Lights: **Cool wax** `#ff4f6d`, **Hot wax** `#ffb347`, **Lamp glass** `#6a2cff`.
- Particles: no.
- Pacing: 15 fps at Balanced.
- Glow texture: 6 px per texel at Balanced.
- Good custom palettes: red/orange (`#ff3b30`, `#ffb300`, `#5b1a6e`), blue/cyan "cold lava" for an unusual look.

### Silk

Layered cloth folds with soft sheen lines and slow organic drift.

- Lights: **Deep fold** `#3a2cff`, **Middle fold** `#c23bff`, **Highlight** `#ffa6e8`.
- Particles: no.
- Pacing: 15 fps at Balanced.
- Glow texture: 6 px per texel at Balanced.
- Good custom palettes: pink/purple, teal/blue, warm sunset.

### Snow

Dark winter sky with multiple falling layers, varied flake sizes and a small number of larger, softer near flakes.

- Lights: **Snowflakes** `#ffffff`, **Snowdrift** `#bcd8ff`.
- Particles: yes (180 at Balanced).
- Pacing: 20 fps at Balanced.
- Glow texture: 8 px per texel at Balanced.
- Custom colours work best as white plus a cool tint; monochrome white is supported.

### Petals

Floating petal-shaped particles with depth, rotation, flutter and a soft blush haze.

- Lights: **Haze** `#ffc2db`, **First petals** `#ff9cc4`, **Second petals** `#ffe3ee`.
- Particles: yes (52 at Balanced).
- Pacing: 20 fps at Balanced.
- Glow texture: 8 px per texel at Balanced.
- Petals are real rotated ellipse motes (`shine_petal`), not generic round dots.

### Horizon

Retro-futuristic sunset with a striped sun, atmospheric haze and a moving perspective grid.

- Lights: **Grid** `#ff3df2`, **Sun** `#ffb03a`, **Haze** `#7a2cff`.
- Particles: no.
- Pacing: 30 fps at Balanced.
- No glow texture: it paints directly and sharply.
- Intensity scales the grid, sun and haze together; the background remains the theme/window colour.

## Other built-in scenes

Quadra also keeps `Aurora`, `Embers`, `Leaves`, `Scanlines`, `Waves`, `Fireflies`, `Bokeh`, `Lines` and `Facets`. They use the same registry, colour controls, quality modes, previews and fallbacks. The gallery in Appearance shows every scene with its actual shader, not artwork.

## Controls that apply to every preset

| Control | Range | Default | What it does |
| --- | --- | --- | --- |
| Animation speed | 25–200% | 100% | Multiplies scene time |
| Effect intensity | 20–150% | 100% | Scales the three lights |
| Particle density | 25–150% | 100% | Scales mote instances; disabled for non-particle scenes |
| Effect dimming | 30–80% | 30% | Shades the effect in the window colour; 30% is the readability floor |
| Quality | Automatic / Low / Balanced / High | Automatic | Pacing, mote count and glow resolution |
| Animations | Full / Reduced / Off | Full | Global motion policy; Off shows still theme backdrops |

## Theme-provided presets

Themes may set `--animation` and up to three `--animation-colors`. Existing built-in themes remain valid. If the user has not typed a custom colour, the theme's colour is used; a theme switch does not overwrite typed colours or saved profiles. Saved profiles keep their effect and colours regardless of the active theme.
