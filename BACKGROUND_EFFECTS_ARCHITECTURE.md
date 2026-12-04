# Background effects architecture

The appearance backdrop is rendered by GTK itself, not by Iced, wgpu, a
WebView or a separate GLArea. It uses a `GdkMemoryTexture` produced from a
small RGBA buffer and displayed by a `GtkPicture` with `ContentFit::Cover`.

## Effects

`Settings → Appearance → Animated background` offers:

- **None** (the theme's existing grid or monochrome line backdrop remains)
- **Warp**: a radial tunnel with rings, rays and a centre glow
- **Rain**: layered falling streaks and small splashes
- **Lava**: flowing procedural heat with hot veins and a dark crust
- **Silk**: smooth folded ribbons
- **Snow**: drifting soft flakes
- **Petals**: rotating falling petals
- **Horizon**: a synthwave sun over a moving perspective grid

The seven animated effects are also rendered as static preview tiles. The live
preview uses the same renderer and current colours as the window backdrop.

## Renderer

`src/components/animated_background.rs` renders at 320×180 into a packed
`R8G8B8A8` buffer. Each effect is deterministic for a given time and settings,
which keeps tests reproducible and avoids accumulating hidden particle state.
The picture is upscaled by GTK, so the effect stays independent of the window
size and does not allocate a full-resolution window texture.

Performance rules:

- the frame timer runs at 25 fps, not the display refresh rate;
- the timer starts only when the picture is mapped and an effect is selected;
- unmapping the window stops the timer;
- changing an effect, palette, intensity or speed restarts the timer with the
  new settings;
- `Reduce motion` draws one still frame and stops;
- the system `gtk-enable-animations` setting is also respected;
- the preview tiles are static and do not create seven extra timers.

## Settings

Saved properties in `src/state.rs`:

| Property | Meaning |
| --- | --- |
| `background-effect` | `none`, `warp`, `rain`, `lava`, `silk`, `snow`, `petals`, `horizon` |
| `background-primary` | Main effect colour, lowercase hex |
| `background-secondary` | Shade/highlight colour, lowercase hex |
| `background-intensity` | 0–100, how strongly the effect covers the theme |
| `background-speed` | 25–200, animation speed multiplier |
| `background-reduced-motion` | Render a still frame |

Changing any of these applies immediately to the window and live preview.
Values loaded from disk are clamped to the supported ranges.

## Presets

The Appearance page provides five presets: Aurora, Ember, Ice, Neon and
Monochrome. A preset sets effect, both colours, intensity and speed; the
individual controls remain editable afterwards. Presets are UI starting points,
not a separate persisted mode.

## Shell integration

`src/quadra.rs::with_backdrop` layers, from bottom to top:

1. the theme grid backdrop (only visible for the Grid theme);
2. the animated background (hidden when the effect is None);
3. the monochrome line field (only visible for the Monochrome theme);
4. the selected shell's content.

The same composition is used by all three layouts. Switching layouts rebuilds
the shell and creates a new picture; the old picture unmaps and its timer stops.

## Tests

- every animated effect produces the expected buffer size, opaque alpha and at
  least one visible pixel;
- None produces a valid plain background;
- the same time/settings produce identical frames;
- all five preset palettes parse and their effects render;
- settings round-trip and clamp through the state parser.

No GPU-specific shader path is required, so the effects have no Vulkan/OpenGL
runtime dependency. This is intentional: the feature must work on systems where
the graphics probes fail or where Quadra is running without a GPU widget.
