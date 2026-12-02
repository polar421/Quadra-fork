# Background effects architecture

Quadra's animated backgrounds are GPU-rendered scenes in the main iced window. They are not videos, images, a WebView or part of the native Roblox overlay. The seven showcase effects (`Warp`, `Rain`, `Lava`, `Silk`, `Snow`, `Petals`, `Horizon`) and the nine older scenes are WGSL programs compiled into the Quadra binary.

## Rendering stack

- iced 0.14 with its `wgpu` renderer (wgpu 27, WGSL).
- `src/components/scene_backdrop.rs` implements `shader::Program<Message>` and `shader::Primitive` for every scene.
- Each scene is a full-window triangle. Expensive soft light is rendered first into a lower-resolution glow texture, then sampled by the full-resolution pass. Moving particles are instanced quads (motes), so the CPU never builds geometry per frame.
- Scene shaders live in `src/components/scenes/`; `prelude.wgsl` owns the uniform block, colour conversion, noise and mote/glow helpers.
- `gpu_or` wraps every scene with a still theme backdrop for software rendering. On the GPU path, the scene primitive also owns a theme-coloured fallback pass and paints it while the shader compiles or if it fails, so the window never goes blank.

The scene draws behind the whole interface through `Quadra::background()`. The page content, dialogs, title bar and window controls are stacked above it. An optional dim layer is inserted between the scene and the UI.

## Registry and selection

`Scene` is the single scene registry:

- `Scene::ALL` lists all 16 scenes.
- `Scene::chosen(BackgroundAnimation)` maps the persisted selection to a scene.
- `Scene::name`, `frames_per_second`, `pixels_per_glow_texel`, `motes`, `mote_shape`, `mote_shade` and `shader_source` describe each scene.
- `Scene::default_lights` and `Scene::light_names` describe its editable colours.
- `Scene::uses_particles()` decides whether Appearance enables the density control.
- `Scene::palette(base, chosen)` combines the theme/window colour with up to three lights.

`src/components/theme_backdrop.rs` resolves the active backdrop. A theme supplies a still backdrop and optional scene/colours; the Background animation setting can override the scene. Theme colours are only used when the chosen scene comes from that theme and the user has not typed a colour for that slot. Typed colours are stored per effect in the `background_colors` map; `animation_colors` mirrors the active effect for compatibility. `palette_for_animation` is the shared resolver for the window and for gallery cards: it takes the selected effect's stored colours first, then the theme defaults for that scene. Changing the theme therefore does not overwrite typed colours, saved profiles or another card's preview palette.

`BackgroundAnimation` includes `ThemeDefault` and `None` in addition to the scenes. Theme CSS can select any registered scene with `--animation` and up to three `--animation-colors`. The overlay has its own theme system and does not read any of these settings.

## Parameters and uniforms

`BackgroundSettings` carries speed, intensity, density, quality and effect dimming from `AppState` to the renderer.

- **Speed** multiplies scene time in Rust. Colour changes and speed changes do not recompile shaders.
- **Intensity** scales the three palette lights before they are uploaded. The base/window colour is not scaled, so the backdrop does not brighten.
- **Density** scales the instance count for scenes with motes. It has no effect on `Lava`, `Silk` or `Horizon`, which have no particles.
- **Quality** changes pacing, mote count and the glow texture resolution. See [BACKGROUND_PERFORMANCE.md](BACKGROUND_PERFORMANCE.md).
- **Effect dimming** is a separate UI layer in `Quadra::with_effect_dim`; it never changes shader output.

The uniform block is 36 floats:

| Offset | Contents |
| --- | --- |
| 0..4 | width, height, scene seconds, presence |
| 4..20 | base and three lights in sRGB |
| 20..36 | base and three lights in linear space |

`presence` fades a newly compiled scene in instead of popping. The shaders use `scene.base` for the window colour and `tint(n)` for the lights.

## Shared shader interface

Every scene implements the same two entry points:

```wgsl
fn glow(spot: vec2<f32>) -> vec3<f32>
fn light_at(covering: Covering) -> vec3<f32>
```

`glow` paints the low-resolution light texture. `light_at` samples that texture for the full-resolution pass. Scenes that need particles additionally define `place_mote`; `Scene::mote_shape`/`mote_shade` choose the shared fragment functions. `Petals` uses the dedicated `petal_at`/`petal_light` pair so its particles are soft rotated ellipses rather than generic dots.

This is the extension point for new built-in effects:

1. Add a WGSL file under `src/components/scenes/`.
2. Add a `Scene` variant and wire `chosen`, `name`, `shader_source`, FPS, glow size, mote count, colour names and defaults.
3. Add the matching `BackgroundAnimation` variant and label.
4. Run the shader validation test and the offscreen evidence renderer.

Adding a scene does not require changes to Settings, presets, quality handling, fallback or resource management.

## Compilation, resources and shutdown

- `ScenePipeline` owns one bind-group layout set, sampler, per-window slots and a `PainterSlot` for each scene.
- A painter is compiled on a worker thread the first time a scene is drawn. The UI thread never blocks on shader compilation, and compilation is serialized: one scene compiles at a time, so opening the sixteen-card gallery does not start sixteen GPU pipelines at once.
- A gallery card draws a real still as soon as its painter is ready, then stops requesting frames. Only the card under the pointer animates; the selected effect also remains the full-window backdrop, reusing the compiled pipeline.
- A failed compilation becomes `PainterSlot::Failed`; the scene's theme-coloured fallback gradient is drawn instead and the app does not panic.
- Slots hold the uniform buffer, scene bind group and low-resolution glow texture for a window. Slots for windows that are gone are dropped after three seconds.
- Painters are kept in a fixed array indexed by `Scene`, so moving between effects does not leak pipelines and returning to an effect does not recompile it.
- The glow texture is recreated only when its size changes. Quality changes take effect on the next frame and reuse the existing pipeline.
- Device loss has no custom recovery and has not been induced on hardware. A lost device cannot draw the fallback; Quadra relies on iced/wgpu not to crash, and the software renderer remains the supported fallback when the GPU path is unavailable at startup.

## Fallback behavior

Scenes are always wrapped in `gpu_or(scene, still)`. If iced falls back to the software renderer, the theme's gradient, grid, scanlines or line field is used. On the GPU path, the scene's `draw` uses a dedicated fallback pipeline whenever its painter is still compiling or has failed; that pass paints a subtle gradient from the theme's window colour and first light. The background system does not gate launching, Roblox, VR or the overlay.

## Custom shader support

Runtime import of arbitrary WGSL is **not implemented**. Quadra only runs shaders compiled into the binary and validated by `naga` in the test suite.

That restriction is deliberate: arbitrary WGSL can hang or lose the GPU, needs device-loss recovery, resource quotas, validation and a security review, and would be executable content from an untrusted file. The architecture supports adding curated built-in WGSL scenes without rewriting the background system. A future import feature should compile on a worker, validate with `naga`, limit texture/buffer sizes, apply timeouts and keep the still fallback. Do not advertise such a feature until it exists and has been tested.

## Saved profiles

`src/state/background.rs` defines `BackgroundProfile` and `BackgroundProfiles`:

- Profiles store the effect, up to three colour strings, speed, intensity, density, quality and dimming.
- IDs are generated once and persisted; built-in effects are code and are never modified by a profile.
- A profile saved from **Theme's own** stores the resolved concrete scene, so it stays stable across themes.
- Names are trimmed to 60 characters, made unique on add, rename, duplicate and load, and limited to 24 profiles.
- Import/export uses a versioned JSON file (`src/backend/background_profiles.rs`). Imported values are clamped and IDs are regenerated when they collide.
- Applying a profile writes the normal settings properties, so it persists through the existing debounced `config.toml` save.

## Integration boundaries

- The main window only: `src/quadra.rs`, `src/components/*`, `src/pages/settings/*`.
- The overlay crate (`overlay/`) is untouched.
- Themes remain CSS-driven for the native iced look; no CSS engine or WebView was added. WGSL colours are uniforms.
- No new runtime dependency was added for the background feature.
