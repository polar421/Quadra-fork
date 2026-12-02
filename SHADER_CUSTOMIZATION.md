# Shader customization

The controls live in **Settings › General › Background effects** in the main Quadra window. They are not part of the overlay's Appearance settings.

## Choosing an effect

**Background animation** opens the existing gallery. Every card renders the real WGSL shader for that effect; cards only animate while hovered, and the selected card has a check mark. Each card resolves that effect's own stored palette, so a custom Warp stays blue on its card while Lava is selected. The gallery covers all 16 scenes, including the seven showcase effects. `Theme's own` follows the active theme; `None` shows the still theme backdrop.

The effect is applied behind the whole main window and remains continuous while navigating between Home, Servers and Settings. The overlay is a separate process/window and is unaffected.

## Colours

Selecting an effect reveals only the colour slots that scene declares, for example:

- Warp: nebula, stars, rare stars.
- Rain: rain, lightning.
- Lava: cool wax, hot wax, lamp glass.
- Silk: deep fold, middle fold, highlight.
- Snow: snowflakes, snowdrift.
- Petals: haze, first petals, second petals.
- Horizon: grid, sun, haze.

Each row has a swatch and a text field. Clicking the swatch opens a quick-colour palette with ten common colours and a **Theme colour** action; picking one closes the palette and applies it immediately. Accepted text formats are `#rgb`, `#rrggbb`, `#rrggbbaa` and the CSS notations the theme parser understands, including `rgb(…)` and `rgba(…)`. An empty field means "use the theme's colour". Invalid text shows the input in an error style and falls back to the theme colour until corrected. Edits are applied through shader uniforms on the next frame; the shader is not recompiled.

Colours are stored per effect under `background_colors` in `config.toml`; `animation_colors` mirrors the currently selected effect for compatibility. Switching to another effect shows that effect's own palette instead of reusing the previous one. Theme changes only provide defaults for slots the user has not typed into, so a custom palette survives a theme switch.

## Motion

- **Animation speed** changes scene time without changing the frame schedule. 50% is half speed, 200% is double.
- **Effect intensity** is the effect's brightness: it scales the lights and glow, not the window-coloured base. 0 is not exposed because a fully black effect is less useful than `None`; the minimum is 20%. There is no second brightness slider because it would duplicate this one.
- **Particle density** is enabled only for Warp, Rain, Snow and Petals (plus the older particle scenes). It scales the GPU instance count. Lava, Silk and Horizon are not particle effects, so the row is disabled.
- **Effect dimming** adds a window-coloured layer between the scene and the interface. It is independent of picture dimming. The floor is 30%, so a readable amount of window colour always remains behind the text; 80% is a very subtle backdrop. Profiles or config files that stored less than 30% load at 30%, and the row shows the floor instead of a hidden value.
- **Background quality** changes frame pacing, particle count and glow resolution; see [BACKGROUND_PERFORMANCE.md](BACKGROUND_PERFORMANCE.md).
- **Animations** remains the global motion policy. Full follows the desktop's reduced-motion preference, Reduced slows scenes and settles them sooner, Off hides scene rendering and leaves the still theme backdrop.
- **Reset this effect** returns colours, speed, intensity, density, quality and effect dimming to their defaults. It does not delete saved profiles or change the selected effect.

## Saved backgrounds

**Save current background** stores the selected effect, its colour fields, speed, intensity, density, quality and dimming under a name. If **Theme's own** is selected, the concrete scene currently shown is saved so the profile does not change effect when the theme changes. Built-in effects are immutable; saving creates a separate profile.

Each saved profile row offers:

- **Check** — apply the profile to the main background.
- **Edit** — rename it.
- **Add** — duplicate it with a new stable ID.
- **Trash** — delete it.

A check mark in front of a profile means its values exactly match the current settings. Up to 24 profiles are kept. Names are trimmed, limited to 60 characters and made unique. If the name is left empty, the effect's name is used.

Profiles are stored in `config.toml` (property `background_profiles`) and survive restarts. IDs are persisted and are never derived from a display name, so renaming does not invalidate a profile.

## Import and export

**Preset files → Export** writes the saved profiles to a JSON file chosen by the user. **Import** reads a JSON file and merges its profiles into the existing list, skipping profiles once the 24-profile limit is reached. Malformed files and unknown format versions are rejected with an error dialog; imported numeric values are clamped to the supported ranges.

Format:

```json
{
  "version": 1,
  "profiles": [
    {
      "id": "bg-17f2a9c4e10",
      "name": "My Blue Warp",
      "animation": "warp",
      "colors": ["#4c6fff", "#b388ff", "#e8f0ff"],
      "speed": 120,
      "intensity": 95,
      "density": 110,
      "quality": "high",
      "dimming": 30
    }
  ]
}
```

`animation` uses the same names as `--animation` and the saved setting. `quality` is `automatic`, `low`, `balanced` or `high`. Missing optional numeric fields use defaults. Imported IDs that collide are regenerated. Colour strings are not executed; they are parsed by the same colour parser as typed input, and malformed values fall back to the theme colour.

## Custom shader files

External WGSL/GLSL import is **not implemented**. WGSL is the only shader format the renderer can consume, and only shaders compiled into Quadra are validated and run. Themes can choose among built-in scenes and colours but cannot add shader code.

Adding a new built-in effect is a code change described in [BACKGROUND_EFFECTS_ARCHITECTURE.md](BACKGROUND_EFFECTS_ARCHITECTURE.md). Do not present runtime shader import as available until validation, resource limits and device-loss handling exist.

## Overlay boundary

The native overlay uses its own theme/palette system in `overlay/`. Background effects in this document apply only to the main Quadra application.
