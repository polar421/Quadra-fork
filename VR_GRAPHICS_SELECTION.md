# VR Graphics Selection

## Source of truth

Quadra does not treat a connected headset as a VR launch. A headset being plugged in, an OpenXR runtime being installed, or SteamVR running is not enough to select VR graphics.

The VR launch decision comes from the existing VR settings and lifecycle:

- `vr::VrSettings::wanted_by(state)` returns a session request only when the user has enabled **Play in VR**.
- `vr::prepare` checks that this Quadra build contains the VR library, that the selected Rosemary can load it, that the OpenXR loader is installed, and that an active OpenXR runtime manifest exists.
- `vr::prepare` then starts an isolated `quadra --quadra-probe-openxr` child with `XR_RUNTIME_JSON` pointing at that manifest. The child calls `xrCreateInstance` and `xrGetSystem` for the `HEAD_MOUNTED_DISPLAY` form factor, destroys its instance, and exits.
- If the headset probe succeeds, the launch is recorded as a VR launch for graphics selection.
- If any check fails, the existing VR error is shown and Roblox is launched without the VR library. Graphics selection sees a desktop launch.

This means a Quest or other headset connected while **Play in VR** is off produces the normal desktop configuration and is not probed for graphics. The same is true when a runtime is installed but no VR launch is selected.

The OpenXR session itself is created by the injected VR library when Roblox starts; Quadra does not open a session or render frames in the probe. The `xrGetSystem` probe is a preflight confirmation that the selected OpenXR runtime has a head-mounted-display system, not proof that a future session will render successfully. It distinguishes an explicit VR launch with a usable runtime from a merely connected device or installed package.

## Policy for VR

With **Automatic**:

| Condition | Selected backend |
| --- | --- |
| VR launch, Vulkan device usable, Zink context verified | OpenGL via Zink |
| VR launch, Vulkan usable, Zink missing or failing | Native OpenGL, with a recorded fallback reason |
| VR launch, Vulkan unusable, native OpenGL usable | Native OpenGL |
| VR launch, no usable renderer | No launch; the VR and graphics diagnostics explain why |
| No VR launch | Native Vulkan when usable, otherwise native OpenGL |

VR never selects native Vulkan automatically. The existing VR integration expects Roblox's OpenGL renderer, so the VR-specific path is OpenGL through Zink when Vulkan can support Zink, and the system OpenGL driver otherwise.

Manual choices:

- **Vulkan** during a VR launch resolves to Zink when Zink is verified. That deliberate adjustment is recorded without a dialog. Without Zink it falls back to native OpenGL and opens the existing error report explaining that Vulkan couldn't be used for the VR launch.
- **OpenGL** is honored even when the native OpenGL probe fails, with the probe reason shown; the automatic policy still requires a successful probe for a fallback.
- **OpenGL via Zink** is honored when Zink is verified, otherwise it falls back to native OpenGL with an error report.

If VR is requested but the headset or runtime is unavailable, Quadra reports `VR couldn't start, so Roblox will launch in desktop mode: ...` and uses the normal desktop selection. A connected headset by itself never forces the VR path.

## VR-related environment

When a VR session is prepared, the existing VR variables are applied first (`QUADRA_VR`, `QUADRA_VR_SCALE`, the runtime manifest, the injected library, and `SDL_VIDEO_FORCE_EGL=1`). The graphics module then adds its own variables:

- Zink: Mesa loader override, Mesa EGL vendor file, and removal of `GALLIUM_DRIVER`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM`.
- Native OpenGL: the native OpenGL EGL vendor file that passed the probe, removal of `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and stale `EGL_PLATFORM`; `VK_DRIVER_FILES=/dev/null` is added only when the VR runtime does not need Vulkan in the same process. SteamVR does need Vulkan, so its native OpenGL path removes `VK_DRIVER_FILES` instead.
- Native Vulkan: inherited `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `__EGL_VENDOR_LIBRARY_FILENAMES`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM` are removed so a stale Zink/EGL/Vulkan choice cannot replace it.

The VR runtime itself is not modified. SteamVR keeps access to Vulkan because it hands frames over through Vulkan.

## Runtime changes and restarts

The graphics backend is chosen before the process is spawned. It cannot be changed inside an initialized graphics context. Quadra therefore applies a changed setting on the next launch and does not stop a running Roblox or VR session.

This also covers:

- The headset being connected or disconnected after launch.
- The OpenXR session being lost after launch.
- The user changing the Graphics API while a game is running.

None of these events trigger a backend switch in the current session. The next launch repeats VR preparation, the OpenXR HMD probe, and graphics selection. Hardware capability results may come from the five-minute capability cache; the VR launch state and headset preflight are always re-evaluated.

Temporary VR detection changes do not cause repeated process launches. Quadra starts at most one Roblox process for a launch attempt. There is no retry loop.

## What is verified

- The policy is unit-tested with VR active/inactive, Vulkan available/unavailable, Zink available/unavailable, native OpenGL available/unavailable, and injected Vulkan/Zink/OpenGL initialization failures.
- The OpenXR probe's parent/child protocol is tested, and its result mapping covers success, no headset, unsupported HMD form factor, and runtime unavailable.
- The settings policy keeps manual choices, offers only backends that exist, and separates a deliberate VR adjustment from a failed manual choice.
- The Zink and native OpenGL probe parent sides are tested with real child processes: reading JSON, reporting a failed probe, draining output, and killing a timed-out child.
- The real hardware probe verified a working Zink OpenGL context on the development machine's NVIDIA RTX 3060, and the native OpenGL probe child returned the NVIDIA renderer when pointed at its EGL vendor file.
- An actual headset/OpenXR session was not available for this change. The WiVRn and Monado runtime services were not running, so the production OpenXR probe reported runtime unavailable; the `xrGetSystem` success path and in-headset rendering were not hardware-tested.

See `GRAPHICS_API_TEST_RESULTS.md` for the full separation between mocked policy tests and hardware checks.
