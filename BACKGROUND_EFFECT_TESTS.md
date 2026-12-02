# Background effect tests

## Automated checks

Run from the repository root:

```sh
CARGO_TARGET_DIR=/home/polar/.cache/quadra-audit-target \
  cargo test -p quadra --bin quadra --offline

CARGO_TARGET_DIR=/home/polar/.cache/quadra-audit-target \
  cargo clippy -p quadra --bin quadra --offline -- \
  -D warnings -A clippy::too_many_arguments -A clippy::redundant_field_names
```

Results on 2026-11-30:

- Tests: **194 passed, 0 failed, 2 ignored**.
- Baseline before the background work: 172 passed, 1 ignored.
- Clippy: clean with warnings denied.
- The two ignored tests are the on-demand GPU evidence renderer and the existing Zink probe test.

Rechecked on 2026-12-01 on the current branch:

- Tests: **242 passed, 0 failed, 2 ignored** (the branch has since added overlay and theme tests).
- The GPU stills were re-rendered in 4.76 seconds on the same NVIDIA RTX 3060, including first-use shader compilation.
- A 2× scale run rendered the Lava shader at 1600×1200 physical pixels behind the normal 800×600 logical layout at 150% intensity and the 30% dimming floor. The Home panel and its text stayed readable.

### Covered by automated tests

| Requirement | Test |
| --- | --- |
| All 16 scene shaders and the failure fallback parse and validate as WGSL | `every_scene_shader_is_valid_wgsl` |
| The seven showcase effects are distinct shader programs | `the_seven_showcase_scenes_are_distinct_shaders` |
| Quality changes frame pacing and particle counts | `quality_changes_pacing_and_particle_counts` |
| Density is offered only for particle effects | `only_particle_effects_offer_density` |
| Automatic quality backs off on small texture limits | `automatic_quality_backs_off_on_small_texture_limits` |
| Intensity scales lights without changing the base | `intensity_scales_lights_but_not_the_base` |
| Profiles get stable IDs, defaults and clamping | `new_profiles_get_a_stable_id_and_defaults`, `profiles_are_limited_and_clamped` |
| Rename, duplicate and delete | `profiles_can_be_renamed_duplicated_and_removed`, `names_are_unique_and_bounded` |
| Unicode colour text truncates safely | `profile_colors_truncate_on_character_boundaries` |
| Loaded palettes keep three colours and forty characters | `palettes_keep_at_most_three_colors_and_forty_characters` |
| The saved palette map drops empty effects and clamps the rest | `loaded_palettes_drop_empty_effects_and_clamp_the_rest` |
| Renamed, duplicated and loaded names stay unique and bounded | `renamed_and_duplicated_names_stay_unique_and_bounded`, `loaded_profiles_deduplicate_names` |
| Speed, intensity, density and quality rebuild the backdrop | `shader_settings_refresh_the_background` |
| Scene and animation identifiers round-trip | `scenes_round_trip_to_their_animation_ids` |
| Unready previews warm until their first frame | `unready_previews_warm_until_their_first_frame` |
| Ready previews request no frames until hovered | `previews_of_ready_scenes_ask_for_no_frames` |
| Preview stills and full-window warm-up are separate | `preview_and_backdrop_completion_are_separate` |
| Profiles survive JSON round-trip | `saved_profiles_round_trip_through_json` |
| Settings load new quality/profile fields | `background_quality_and_profiles_load_from_settings` |
| Export/import round-trip and version rejection | `exports_and_imports_profiles`, `refuses_unknown_versions` |
| Existing timing, settle, focus and reduced-motion behavior | `schedules_frames_at_the_scene_rate`, `settles_after_a_minute_without_input`, `losing_focus_settles_the_scene_until_it_comes_back`, `reduced_motion_runs_slower`, `previews_only_move_while_hovered` |
| Existing themes still parse | `every_built_in_theme_parses_without_problems` |
| A failed or compiling scene has a theme fallback | Fallback pipeline selected in `SceneFrame::draw`; its WGSL is validated by `every_scene_shader_is_valid_wgsl` |

The unit tests do not create a real window. They cover the scene registry, WGSL validity, quality math, uniform scaling, settings parsing, profiles and preset files.

## GPU-rendered visual evidence

Run the ignored evidence renderer:

```sh
CARGO_TARGET_DIR=/home/polar/.cache/quadra-audit-target \
  cargo test -p quadra --bin quadra --offline \
  renders_background_evidence -- --ignored --nocapture

QUADRA_BACKGROUND_VIDEO=1 CARGO_TARGET_DIR=/home/polar/.cache/quadra-audit-target \
  cargo test -p quadra --bin quadra --offline \
  renders_background_evidence -- --ignored --nocapture
```

The harness creates a real wgpu device, compiles the production scene pipelines, draws them offscreen and reads back the pixels.

Artifacts in [`background-previews/`](background-previews):

- `warp.png`, `rain.png`, `lava.png`, `silk.png`, `snow.png`, `petals.png`, `horizon.png` — 960×540 stills.
- `custom-blue-warp.png`, `custom-pink-silk.png`, `custom-monochrome-snow.png` — colour customization.
- `low-quality-warp.png` — Low quality (fewer motes, coarser glow, lower pacing is not visible in a still).
- `warp.webm`, `rain.webm`, `lava.webm`, `silk.webm`, `snow.webm`, `petals.webm`, `horizon.webm` — 3-second, 24 fps, 640×360 recordings of the real shaders.
- `ui-gallery.png` — the running app's gallery, with the selected check on Warp and live cards for all seven effects plus two older scenes. Cards show a real still until hovered.
- `ui-gallery-360.png` — the same gallery at 360 px wide: two columns, no clipped card.
- `ui-gallery-per-effect.png` — Lava selected while Warp's stored green test palette still colors the Warp card, proving cards resolve their own effect's palette.
- `ui-save-row-360.png` — the save row and preset file controls stacked below their descriptions at 360 px.
- `ui-warp-settings.png` — Warp behind the Background effects rows. Captured before the 30% dimming floor; that row then showed 15%, which is no longer selectable.
- `ui-color-edit.png` — Warp's Nebula set to `#4c6fff`; the active profile check clears because the scene no longer matches the saved values.
- `ui-color-picker.png` — the quick-colour palette opened from a colour swatch.
- `ui-effect-colors.png` — Lava showing its own default palette while a saved Warp profile remains in the list, after customising Warp.
- `ui-theme-safe.png` — Aurora theme applied while Warp's custom palette and saved profile remain unchanged.
- `ui-low-quality-live.png` — Warp at Low quality with a custom palette in the final build.
- `ui-persisted.png` — Home after restarting Quadra with Warp, its custom palette, Low quality and the saved profile loaded from `config.toml`.
- `ui-saved-preset.png` — “My Blue Warp” in the preset list with apply, rename, duplicate and delete buttons, plus the rename row and colour field.
- `ui-low-quality.png` — Warp at Low quality, showing the reduced star count.
- `ui-home-lava.png` — Home at 800×600 over default Lava, 30% dimming, with the readability panel.
- `ui-home-readable.png` — Home at 1024×700 over blue Lava at 45% dimming.
- `ui-home-small.png` — Home at 720×520.
- `ui-settings-small.png` — Settings controls at 720×520.
- `ui-home-lava-scale2.png` — Home at 2× display scale (1600×1200 physical, 800×600 logical) over Lava at 150% intensity and the 30% readability floor.
- `gallery-preview.png` — browser capture of the evidence gallery.
- `index.html` — gallery of the generated evidence.

Hardware used: NVIDIA GeForce RTX 3060, Vulkan 1.4.357, Linux. The offscreen renderer printed the adapter name through the Vulkan layer.

The app screenshots were taken from an isolated headless Weston compositor with Xwayland, a temporary `HOME` and a separate config. The real desktop session was not driven or captured. Window sizes were 800×600, 1024×700 and 720×520 at scale factor 1, plus 800×600 logical at scale factor 2.

### What the evidence proves

- The effects render from WGSL on real GPU hardware, not from images or video files.
- All seven effects are visually distinct.
- Custom palettes reach the shader uniforms and update the rendered frame.
- Low quality changes particle count and glow resolution.
- The nine older scenes still validate; all seven showcase effects were visually inspected as stills and moving recordings.
- The running app shows the actual shader cards in the gallery, a selected-state check mark, the colour row, motion rows, quality selector, preset save row, preset files and a saved profile.
- The colour swatch opens a quick-colour palette, picking a colour closes it and repaints the effect immediately.
- A custom Warp palette does not leak into Lava; switching back restores Warp's palette. Applying the saved Warp profile restores its colour and quality, and switching from Grid Dark to Aurora leaves the palette and profile untouched.
- Low quality and speed changes take effect in the running window without a restart or a shader recompile.
- The effect stays behind the interface, and the Home readability panel keeps the centre content legible over a bright Lava scene at 30% and 45% dimming.
- At 2× display scale the scene fills the physical window and the layout remains usable.
- The layout remains usable at 720×520, and navigation between Home and Settings worked in the running window.
- A profile and custom colour written to the temporary config survived an app restart; the restarted app loaded the same effect, colour, quality and profile.

### What the evidence does not prove

- **Reference video comparison:** no video file was present in the workspace or conversation, so the output could not be frame-compared to it. The written direction in the request and the existing shader designs were used. Do not claim a direct comparison.
- **In-app interactions:** the headless screenshots show the states, not a full scripted interaction pass. Import/export file dialogs, completing rename/duplicate/delete through the UI, changing every colour on every effect, and invalid colour input were not automated. Their state flows and the preset file format are unit-tested. Theme switching, applying a profile and the quick-colour palette were exercised.
- **Display scales:** scale factors 1 and 2 were exercised. Fractional scales such as 125% and 150% were not visually checked.
- **AMD and Intel:** not available. Automatic-quality behavior is simulated with a synthetic 4096 texture limit, not tested on integrated hardware.
- **VR, Roblox and Studio:** no real launch, VR headset or gameplay session was run. The overlay crate was not modified, but the overlay was not launched for a side-by-side check.
- **GPU device loss and driver crashes:** not induced on hardware. The compile-failure fallback is tested for shader validity and code-reviewed, but a device that is already lost cannot draw it; there is no custom device-loss recovery.
- **Memory release:** slot cleanup and fixed painter storage are code-reviewed and compile-tested, but no driver VRAM counter was sampled.

## Verified in the headless run

- Gallery cards render the actual scenes and the selected effect has a check mark.
- A colour edit immediately repaints the effect and clears the matching-profile check.
- Low quality is selectable in the running app and visibly reduces particle count.
- Speed, intensity, density, dimming and quality rows fit at 720×520.
- A saved profile appears in the list and survives restart.
- Home and Settings are navigable while an effect is active.
- The effect remains behind the interface, and the Home panel keeps content readable over a bright Lava scene at 30% and 45% dimming.
- The background fills a 2× display correctly and the layout scales with it.

## Manual checks still recommended

1. Hover each gallery card and confirm the preview animates and the selected check follows the click.
2. Change each colour field with `#rrggbb` and `rgb(...)` on several effects; confirm immediate updates and invalid input styling.
3. Move speed and intensity through their full ranges and density on each particle effect.
4. Complete a profile rename, duplicate, apply and delete through the UI; export, delete one, import the file, and confirm the merge.
5. Check fractional display scales such as 125% and 150%.
6. Launch the overlay and confirm its theme and animation settings are untouched.
7. Test on AMD/Intel hardware, especially with a game running, and watch VRAM.

## Reproducing a clean baseline

```sh
git status --short
CARGO_TARGET_DIR=/home/polar/.cache/quadra-audit-target \
  cargo test -p quadra --bin quadra --offline
```

No commit or push was made for this work.
