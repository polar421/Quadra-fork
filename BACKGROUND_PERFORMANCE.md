# Background performance

The background is optional, capped and designed to sit behind Roblox rather than compete with it. Quadra does not assume a discrete GPU or a large VRAM budget.

## Frame pacing

Scenes schedule their own redraws through iced and do not run `update`/`view` for every frame.

- Base scene rates are 15, 20 or 30 fps depending on the effect. There is no uncapped animation.
- Quality scales the rate: Low is roughly two thirds, High roughly one and a third, clamped to 8–60 fps.
- Reduced motion uses 10 fps and a 0.35 time pace. Off schedules no scene frames.
- Backdrops settle to zero frames after 60 seconds without input (15 seconds with reduced motion) and settle immediately when the window loses focus.
- Preview cards request a still frame on first draw and compile one pipeline at a time across the gallery. An unhovered card holds that still and requests no animation frames; only a hovered card animates. While Settings is open, the selected effect also appears as the full-window backdrop, using the same compiled pipeline but a second draw at the background size.
- A long event-loop gap advances the scene by at most 100 ms, so returning to the window does not jump the animation.
- The renderer reuses the scene pipeline, uniform slots and glow textures. Selecting an effect repeatedly does not recompile it.

## Quality modes

| Mode | Frame rate | Motes | Glow texture |
| --- | --- | --- | --- |
| Low | ×0.65 | ×0.5 | 2× coarser |
| Balanced | ×1.0 | ×1.0 | Base resolution |
| High | ×1.35 | ×1.25 | 1.33× finer |
| Automatic | ×1.0 | ×1.0 | Base, or 2× coarser when `max_texture_dimension_2d` is below 8192 |

The glow texture is the main VRAM consumer. It is `Rgba8Unorm` at screen size divided by the scene's pixels-per-texel, so at Balanced a 1920×1080 window uses about 0.13 MB for an 8 px/texel scene and about 0.52 MB for a 4 px/texel scene, plus the final swapchain. Layout bounds are in logical points and the display scale is folded into texels-per-point, so the texel count follows the physical window size rather than growing with the scale factor. Motes are instanced quads with a small uniform buffer, not per-particle CPU geometry.

Automatic currently checks `max_texture_dimension_2d` and backs off below 8192; it does not query VRAM or adapter memory, so most modern GPUs get Balanced behaviour. It uses a conservative device limit, not a vendor name: it does not assume integrated GPUs lack VRAM or that discrete GPUs have unlimited VRAM. Users on constrained machines can choose Low; the static fallback needs no scene GPU resources.

## What each frame costs

- One full-window triangle for the scene.
- One low-resolution glow pass for scenes that declare a glow size.
- One instanced draw for particle scenes (maximum 300 instances after density and quality scaling).
- Uniform upload of 36 floats.
- No per-frame allocations for scene state beyond the renderer's normal command encoding.

## Idle and hidden behavior

- Opening the gallery compiles visible previews sequentially, not in one burst; each card renders a real still rather than placeholder artwork.

- Unfocused windows stop scheduling frames.
- A settled scene stops requesting frames until pointer/keyboard/touch input or focus returns.
- `Animations: Off` removes the scene layer entirely and leaves the still theme backdrop.
- Background pictures are static and only shaded by the dimming layer.
- Gallery previews use the same capped clock and only animate while hovered.

## Failure and memory safety

- Shader compilation runs on a worker thread. While it runs, and if it fails, the scene primitive paints a theme-coloured fallback gradient; the window never goes blank.
- Every scene is wrapped in `gpu_or`, so software rendering uses the theme's still backdrop. The fallback shader is validated with `naga` alongside the scenes.
- The fallback pass is one full-window draw and allocates no texture.
- Scene slots for closed windows are dropped after three seconds.
- The painter array is fixed and indexed by scene; there is no per-switch pipeline leak.
- Shader validation is part of the test suite (`naga` parse + validation for all 16 scenes).
- No custom unsafe device-loss recovery is used, and loss was not induced. A lost device cannot execute the fallback draw; the app relies on iced/wgpu for process survival, and the software renderer is the supported fallback when the GPU path is unavailable at startup.

## Measured evidence

- Baseline before this work: 172 tests passed.
- With background customization: 194 tests passed, 2 ignored at the time. The current branch recheck is 242 passed, 2 ignored.
- Offscreen render harness on the test machine: NVIDIA RTX 3060, Vulkan 1.4.357. It rendered 11 stills (seven effects, three custom palettes, one low-quality variant) at 960×540 in about 4–7 seconds including first-use shader compilation and CPU readback. This is a harness measurement, not in-app frame timing.
- The harness also rendered 504 frames (seven effects × 72 frames at 640×360) in about 79 seconds including PNG encoding and disk writes. That is roughly 6.4 frames per second of wall time for the whole offscreen pipeline, dominated by readback/PNG, and is not representative of on-screen FPS.
- No AMD or Intel GPU was available for measurement. No VR headset or actual Roblox/Studio session was run during this work.
- No runtime VRAM profiler was used. The texture-size figures above are calculated from the formats and sizes in the code, not measured with a driver tool.

## Upstream VRAM concern

Quadra issue #38 reports an AMD integrated-GPU VRAM crash when joining a game. This feature does not allocate large per-effect buffers, does not render seven previews at full resolution, stops hidden scenes, and can be disabled or set to Low. It still shares the process with Roblox, so the safe operating assumption remains "the GPU may have very little memory available". The theme fallback and software path remain available; a device that is already lost is outside the renderer's control.
