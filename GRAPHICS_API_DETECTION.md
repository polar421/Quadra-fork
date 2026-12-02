# Graphics API Detection and Selection

Quadra chooses the Roblox rendering API before the Roblox process is created. The selected API is applied to the Rosemary/Roblox child process only; Quadra's own Iced/wgpu renderer is not changed.

## Architecture

The implementation is split into four parts:

- `src/state/rosemary_options.rs` defines the choice: `Automatic`, `Metal` (Roblox's Metal renderer through Rosemary's native Vulkan backend), `OpenGl`, and `Zink`.
- `src/state/graphics.rs` holds detected capabilities and the report for the last selection.
- `src/backend/graphics.rs` coordinates cached detection. `graphics/vulkan.rs` probes Vulkan, `graphics/zink.rs` (with `zink/egl.rs` and `zink/probe.rs`) verifies Zink, `graphics/opengl.rs` verifies native OpenGL through GLVND with configured/standard vendors and platform fallback, and `graphics/policy.rs` applies the policy, builds the child environment, and writes selection logs.
- `src/backend/vr/openxr.rs` confirms that a requested VR launch has an HMD system through an isolated OpenXR probe.

`src/backend.rs` calls the system at these points:

1. `backend::initialize` starts a background capability check when Quadra opens, so the settings page can show real values.
2. `start_playing` prepares the VR session (including the OpenXR HMD probe), gets capabilities, selects a backend, stores the result in application state, and passes it to `launch::start_roblox`.
3. `open_studio` performs the same check without VR and passes the result to `launch::start_studio`.

`src/backend/launch.rs` then:

- writes OpenGL fast flags to Player or Studio's own client settings when that client's selected backend is Zink or native OpenGL; VR always targets Player;
- adds or removes the graphics variables in the Roblox command environment for both Player and Studio;
- writes the selection log lines at the top of the normal Roblox log;
- starts the child through the existing Rosemary runner and process cleanup path.

No graphics environment variable is changed in Quadra's own process, the desktop session, or the system configuration.

## Selection policy

Automatic is the default. It follows the VR launch state and the capability results from the current machine:

| VR launch active | Usable Vulkan | Usable Zink | Usable native OpenGL | Selected backend |
| --- | --- | --- | --- | --- |
| Yes | Yes | Yes | any | OpenGL via Zink |
| No | Yes | Yes | any | Native Vulkan |
| Yes | Yes | No | Yes | Native OpenGL (fallback) |
| No | Yes | No | any | Native Vulkan |
| Yes | No | No | Yes | Native OpenGL |
| No | No | No | Yes | Native OpenGL |
| Yes or no | No | No | No | No launch; reasons reported |

The implementation uses `Renderer::Metal` for what the UI calls Vulkan (labelled "Vulkan (native)"). This is the existing Rosemary name for the native Vulkan path and is preserved so existing saved values keep working.

Manual settings are still honored when their backend exists. A manual Vulkan request during VR becomes Zink when Zink is usable, otherwise native OpenGL; the reason is retained. A manual Zink request falls back to native OpenGL when Zink is unusable. A manual OpenGL request is honored even if the native OpenGL probe failed, with the probe reason shown in the status and log; automatic selection never forces it.

A saved manual backend remains visible in the picker when it is currently unavailable, so the setting is not silently rewritten to a different value; other unavailable backends are not offered while detection is known, and all remain selectable while it is still running. Zink is a Player/VR path: Studio has no VR launch, so a Zink choice resolves to native OpenGL for Studio with a recorded reason. Studio receives the same graphics environment and OpenGL fast flags when native OpenGL is selected. If native OpenGL is also unavailable for the Zink resolution, Studio is not launched.

## Launch intent

`vr_active` is not derived from a connected headset. It requires:

1. the saved **Play in VR** setting;
2. successful `vr::prepare` prerequisites;
3. a successful isolated `xrCreateInstance`/`xrGetSystem` HMD probe against the selected runtime manifest.

A headset present while Play in VR is off is never probed for graphics and the launch is desktop. A VR request with no usable headset/runtime produces a VR diagnostic and a desktop launch. The probe does not create an OpenXR session; Roblox's injected VR library does that when it starts.

## Which process is changed

Quadra starts a runner process (normally Quadra's Rosemary), and Roblox is started by that runner. The graphics variables are added to the `Command` for that child. Quadra's own window uses Iced and is never reconfigured by this feature.

The variables are:

| Backend | Variables added to the Roblox child |
| --- | --- |
| Native Vulkan | `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `__EGL_VENDOR_LIBRARY_FILENAMES`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM` are removed from the child's inherited environment; the existing presentation-mode variable is still applied by the launcher. |
| OpenGL via Zink | `MESA_LOADER_DRIVER_OVERRIDE=zink`, `__EGL_VENDOR_LIBRARY_FILENAMES` pointing at the discovered Mesa EGL vendor file (or removed if none was found); `GALLIUM_DRIVER`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM` are removed. |
| Native OpenGL | `__EGL_VENDOR_LIBRARY_FILENAMES` points at the native vendor file that passed the probe; `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM` are removed; `VK_DRIVER_FILES=/dev/null` unless the VR runtime is SteamVR and needs Vulkan in the child, where `VK_DRIVER_FILES` is removed. The existing OpenGL swap-interval variable is still applied. |

User environment variables are applied before these intentional graphics settings. Overrides set by this module come after user values and clear renderer-owned stale values, so a previous launch's Mesa/EGL/Vulkan choices cannot silently defeat the selected backend. Variables this module does not set are left alone.

## Lifecycle

Selection happens before process creation:

1. Determine whether this is a VR launch, including the OpenXR HMD preflight.
2. Detect Vulkan, native OpenGL (configured EGL vendors first, then standard GLVND vendors, trying configured/surfaceless/device/default platforms), and Zink, reusing the five-minute capability cache when available. The Vulkan probe clears stale `VK_DRIVER_FILES` and `VK_ICD_FILENAMES` for the duration of its instance creation and restores them afterwards, matching the final Vulkan child.
3. Apply the automatic policy or the available manual preference.
4. Add the child environment and, for Roblox Player, Roblox fast flags.
5. Start the runner/Roblox process.
6. Record the selected backend and fallback reason in state, the settings UI, and the Roblox log.

The current backend is not switched after Roblox starts. A graphics context is created during process startup and cannot be safely replaced by changing an environment variable later. A new API setting is used on the next launch; Quadra does not terminate an active session to apply it.

Capabilities are cached for five minutes, so the startup check and a launch share the expensive probes. The VR launch state and headset probe are re-evaluated on every launch and are not cached. A driver or GPU change is picked up after the capability cache expires or after a restart.

## Persistence and migration

- The saved setting remains the `renderer` field.
- A missing `renderer` now resolves to Automatic instead of the old metal default.
- Existing `renderer = "metal"`, `"vulkan"`, `"opengl"`, and `"zink"` values are preserved.
- The retired `vr-zink` option is read only for migration. An explicit saved renderer always wins. If no renderer was saved, either value of the old toggle resolves to Automatic; the toggle was never a complete renderer choice, and its old default was `false`.
- The old `force_opengl` migration is still recognized as an explicit OpenGL choice.
- No automatic selection is stored back over an explicit manual choice.

## Status and diagnostics

Settings → Runtime → Graphics shows:

- the current setting and its explanation;
- an Automatic status such as `Automatic — VR launch`, `Automatic — desktop launch`, or `Automatic` before the first launch;
- the backend actually selected for the last launch, including a fallback reason and a selection reason;
- whether that launch was VR or desktop;
- a Graphics details group with Vulkan availability, selected Vulkan GPU, Vulkan version and driver build, any multi-GPU note, native OpenGL availability/renderer/version/EGL vendor, Zink availability, Zink renderer and OpenGL version, the Mesa EGL vendor file, backend used, and whether Roblox's graphics log marker has appeared.

The status is built from the `GraphicsReport` produced by the actual selection. It never displays Zink merely because Zink was requested. For example, a VR launch with Vulkan but no usable Zink displays `OpenGL (fallback: ...)`, not `OpenGL via Zink`.

Settings → VR shows the backend selected for the last VR launch. That report is kept separately from later desktop and Studio launches, so a later launch cannot rewrite or hide the last VR result; before any VR launch it says no VR launch has happened yet.

The Diagnostics system report includes the setting, last backend, VR launch state, Vulkan availability, selected device, version, driver build, multi-device note, OpenGL availability/renderer/version/EGL vendor, Zink availability, Zink renderer, Zink OpenGL version, and the Mesa EGL vendor file. Logs do not include account cookies or authentication tokens.

## Logging

The following lines are written to the normal Roblox log for each launch:

```text
[Graphics] Selection mode: Automatic
[Graphics] Launch mode: VR
[Graphics] Selected GPU: NVIDIA GeForce RTX 3060
[Graphics] Vulkan: Available
[Graphics] OpenGL: Available
[Graphics] OpenGL renderer: NVIDIA GeForce RTX 3060/PCIe/SSE2
[Graphics] Mesa Zink: Available
[Graphics] Selected renderer: OpenGL via Zink
[Graphics] Selection reason: VR launch; Vulkan and Mesa Zink are usable, so Roblox uses OpenGL through Zink.
[Graphics] OpenXR runtime: WiVRn
[Graphics] VR device: Available (confirmed by OpenXR)
[Graphics] Applied to the Roblox environment; initialization is checked in Roblox's log.
```

A desktop launch reports `Launch mode: Desktop` and `VR device: Not checked (desktop launch)`. The fallback line is present only when a fallback occurred. Values are generated from the current detection or report.

## Known boundaries

- The probes verify that this machine can create a Vulkan device, a native OpenGL context, and a Zink OpenGL context. They cannot prove that Roblox will finish its own graphics initialization.
- The OpenXR probe verifies an HMD system but does not create a session or render a frame. A headset that is present in the runtime can still fail when Roblox creates its session.
- A Roblox graphics failure after process start is not automatically retried with another backend. The existing child cleanup and log path still applies; see `GRAPHICS_FALLBACK_BEHAVIOR.md`.
- The selected Vulkan device is the most capable device visible to the loader. Rosemary's internal device choice is not configurable through this feature.
- Native OpenGL uses the first GLVND vendor that produces a usable hardware context. A hybrid system's per-vendor selection is not independently user-configurable in this feature.
- Studio receives the same graphics environment and the same OpenGL fast flags when its selected backend is native OpenGL; it does not have a VR launch path, so a Studio launch is always evaluated as a desktop launch. Zink resolves to native OpenGL for Studio because Studio has no VR path.
