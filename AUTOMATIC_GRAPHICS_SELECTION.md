# Automatic Graphics Selection

Quadra chooses the Roblox graphics renderer before the Roblox process starts. The selection is applied only to the Roblox/Rosemary child process; it does not change Quadra's own Iced/wgpu renderer, the desktop session, or system-wide Mesa/Vulkan configuration.

The default renderer setting is **Automatic**:

- a VR launch uses OpenGL through Mesa Zink when the VR runtime asks for Zink and
  Vulkan and Zink are usable, otherwise native OpenGL;
- a normal desktop launch uses native Vulkan when usable;
- native OpenGL is the fallback whenever the preferred backend cannot be used;
- if neither Vulkan nor native OpenGL is usable, Quadra refuses the launch instead of silently forcing a renderer.

## Launch-mode detection

A connected headset is not treated as a VR launch.

The graphics decision uses the existing VR launch pipeline:

1. **Play in VR** must be enabled in Settings → VR.
2. `vr::VrSettings::wanted_by` must produce a VR session request.
3. `vr::prepare` must find the Quadra VR library, a Rosemary that can load it, the OpenXR loader, and an active OpenXR runtime manifest.
4. `vr::prepare` starts an isolated `quadra --quadra-probe-openxr` child, sets `XR_RUNTIME_JSON` to the selected runtime manifest, calls `xrCreateInstance`, and asks the runtime for a head-mounted-display system with `xrGetSystem`.
5. Only when that headset probe succeeds is the launch marked as a VR launch for graphics selection. The probe destroys its OpenXR instance and exits; it does not create an OpenXR session or render frames.

A headset that is connected while **Play in VR** is off produces the desktop decision; Quadra does not even probe it for graphics. A runtime that is installed but not requested also produces the desktop decision. If VR is requested but preparation fails (no headset, runtime not running, no runtime manifest, missing VR library, or incompatible Rosemary), Quadra shows a VR diagnostic and launches Roblox without the VR library; graphics selection then treats that process as a desktop launch.

The OpenXR session itself is created by the injected VR library when Roblox starts. The `xrGetSystem` probe is the strongest preflight available without a graphics binding; it confirms the requested VR launch has a real HMD system, not merely a connected/usb device or an installed runtime. The launch log records the OpenXR runtime and the confirmed device boundary.

WiVRn, Monado, and SteamVR are discovered through their OpenXR runtime manifests; no headset model or runtime name is hardcoded.

## Decision matrix

| Launch mode | VR wants Zink | Vulkan | Native OpenGL | Mesa Zink | Automatic result |
| --- | --- | --- | --- | --- | --- |
| VR | yes | usable | any | usable | OpenGL via Zink |
| VR | yes | usable | usable | unavailable or failing | Native OpenGL, with the Zink reason recorded |
| VR | yes | unavailable | usable | any | Native OpenGL, with the Vulkan reason recorded |
| VR | no | any | usable | any | Native OpenGL |
| VR | no | any | unavailable | usable | OpenGL via Zink, with the native OpenGL reason recorded |
| VR | no | any | unavailable | unavailable or failing | No launch; the error names both failures |
| Desktop | n/a | usable | any | either | Native Vulkan |
| Desktop | n/a | unavailable | usable | either | Native OpenGL, with the Vulkan reason recorded |
| Desktop | n/a | unavailable | unavailable | any | No launch; the error names both failures |

Desktop Automatic never selects Zink, even when Zink is available. VR Automatic never selects native Vulkan: the VR path needs Roblox's OpenGL renderer. It uses Zink only when the VR runtime preference asks for it; otherwise it uses native OpenGL.

The intended paths are:

```text
VR (Zink): Roblox → OpenGL → Mesa Zink → Vulkan → GPU
VR (native): Roblox → OpenGL → GPU
Desktop: Roblox → native Vulkan → GPU
Fallback: Roblox → native OpenGL → GPU
```

Zink is a translation layer, not native Vulkan rendering by Roblox.

## Capability detection

Detection creates real graphics objects rather than inferring support from a package name or GPU model. It runs in the background when Quadra starts and is cached for five minutes.

### Vulkan

`src/backend/graphics/vulkan.rs`:

1. loads the Vulkan loader with `ash`;
2. creates a Vulkan instance;
3. requires `VK_KHR_surface`;
4. enumerates physical devices;
5. keeps devices with a graphics queue and `VK_KHR_swapchain`;
6. prefers a discrete GPU over integrated, virtual, and CPU devices;
7. rejects software-only Vulkan devices;
8. creates and destroys a logical device as an initialization probe.

A loader that exists but cannot create a usable device is reported as unavailable, with the reason.

### Mesa Zink

`src/backend/graphics/zink.rs`:

1. starts from the Vulkan device that already passed detection;
2. finds Mesa's EGL vendor JSON;
3. checks the device's Zink-related extension/API requirements;
4. runs a separate Quadra probe process with a real EGL surfaceless OpenGL context;
5. accepts the result only when the reported `GL_RENDERER` contains `zink`;
6. applies a five-second timeout and drains the child's output.

The static extension list is a diagnostic aid. The real context probe decides whether Zink is usable.

### Native OpenGL

`src/backend/graphics/opengl.rs`:

1. reads the configured `__EGL_VENDOR_LIBRARY_FILENAMES` vendor files first, then enumerates the standard GLVND EGL vendor directories (`/usr/share/glvnd/egl_vendor.d` and `/etc/glvnd/egl_vendor.d`);
2. probes each vendor in a separate Quadra child, trying the configured `EGL_PLATFORM`, then surfaceless, device, and the default display, while clearing inherited Mesa/Zink, software, and Vulkan-loader overrides;
3. requires a real EGL/OpenGL 3.3 core context;
4. rejects a Zink context and any software renderer (`llvmpipe`, `softpipe`, `swrast`, or a renderer containing `software`);
5. records the successful vendor file so the Roblox child can use the same native OpenGL driver.

This avoids treating the presence of a library, or a Mesa installation, as proof that native OpenGL is usable. It also avoids the common failure where an EGL stack silently picks llvmpipe when the vendor files are ambiguous.

### Caching

`graphics::detect` caches the complete capability result for five minutes. The startup background check and a launch within that window share the result, so opening Settings and launching Roblox do not repeat the Vulkan, Zink, and OpenGL probes. VR launch state is still re-evaluated for every launch: the headset probe and `vr_active` decision are never cached. A driver or GPU change is picked up after the five-minute capability cache expires, including after a Quadra restart.

## Process-specific configuration

The selected backend is applied through the existing Rosemary launch `Command`, before the Roblox process is created.

| Backend | Child environment |
| --- | --- |
| Native Vulkan | Removes inherited `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `__EGL_VENDOR_LIBRARY_FILENAMES`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM`, so stale renderer, software, or Vulkan-ICD choices cannot override Vulkan. |
| OpenGL via Zink | Sets `MESA_LOADER_DRIVER_OVERRIDE=zink`; sets `__EGL_VENDOR_LIBRARY_FILENAMES` to the discovered Mesa EGL vendor file or removes it if none was found; removes `GALLIUM_DRIVER`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM`. |
| Native OpenGL | Removes inherited `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, `EGL_PLATFORM`, and stale EGL vendor settings; sets `__EGL_VENDOR_LIBRARY_FILENAMES` to the vendor file that passed the native OpenGL probe; sets `VK_DRIVER_FILES=/dev/null` unless the VR runtime needs Vulkan in the same process (SteamVR), where it removes the variable instead. |

User environment variables are applied first. Quadra's renderer-specific values are applied afterwards, so a previous launch's Mesa, EGL, Vulkan, software, or Vulkan-ICD override cannot silently defeat the new decision. The Vulkan capability probe clears stale loader overrides while it creates its instance, then restores them, so detection and the final Vulkan child describe the same stack. Variables Quadra does not own are not rewritten.

The existing VR environment (`QUADRA_VR`, render scale, runtime manifest, injected library, and `SDL_VIDEO_FORCE_EGL`) is applied separately. For Roblox Player, VR launches, Zink launches, and native OpenGL launches also receive the OpenGL fast flags through the existing `fast_flags::with_opengl_renderer` path. Before this, a desktop launch selected as OpenGL only received the environment and could still start with the engine's default renderer.

No global environment variable, driver, Mesa configuration, or system graphics package is changed. No restart is required.

## Settings UI

Settings → Runtime → Graphics contains:

- **Graphics API**: Automatic, Vulkan (native), OpenGL, and OpenGL via Zink. Only renderers that are currently available are offered, except that the saved manual choice remains visible so it is not silently rewritten.
- **Automatic** status after a launch:
  - `Automatic — VR launch` with `OpenGL via Zink`;
  - `Automatic — desktop launch` with `Vulkan`;
  - a fallback result such as `OpenGL (fallback: ...)` when the preferred backend was unavailable;
  - `No usable renderer` with the reason when the launch is refused.
- A short selection reason and a **Graphics details** group with Vulkan availability, selected GPU, Vulkan version/driver, OpenGL availability/renderer/version/EGL vendor, Zink renderer/version/EGL vendor, backend used, selection reason, and whether Roblox's graphics log marker appeared.

Before the first launch the row says that no renderer has been selected yet. It never shows a guessed backend before the launch-mode and capability checks finish. The report is replaced for each new launch, so switching between VR and desktop sessions updates the displayed result.

Settings → VR shows the backend from the last **VR** launch separately, so a later desktop or Studio launch cannot rewrite it.

## Manual overrides

Manual selections continue to work:

- **Vulkan (native)**: native Vulkan when usable; native OpenGL with a visible error when not.
- **OpenGL**: native OpenGL when the probe says it is usable; otherwise the explicit manual choice is still used, with the failed probe reason shown in the status and log. Automatic never forces native OpenGL when its probe fails.
- **OpenGL via Zink**: Zink when usable; native OpenGL with a visible error when not.
- **Vulkan during a VR launch**: when the VR runtime asks for Zink, Zink when usable, recorded as a deliberate adjustment without an error dialog; otherwise native OpenGL with the reason recorded.
- **OpenGL during a VR launch**: native OpenGL, as requested.
- **OpenGL via Zink during a VR launch**: Zink, as requested.
- **VR page "OpenGL on Vulkan (zink)"**: shown when automatic setup is off; it sets the VR zink preference used by the runtime profiles. It selects Zink instead of native OpenGL for VR launches; the global Graphics API still selects the desktop renderer.

A fallback applies to that launch and does not rewrite the saved setting. A saved manual renderer is not replaced by Automatic. A manual OpenGL choice is the deliberate exception: it is honored even when its probe failed, because the user asked for it and the failure is reported.

Studio is always evaluated as a desktop launch. It has no VR path. It receives the same graphics environment and, when its selected backend is native OpenGL, the same OpenGL fast flags as Roblox Player. A Zink choice resolves to native OpenGL for Studio with a recorded reason. If native OpenGL is unavailable for that Zink resolution, Studio is not launched; a separately chosen manual OpenGL renderer is honored with its probe warning.

### VR zink preference and the old `vr-zink` setting

The old `vr-zink` option is retained for migration and is now the VR-specific preference: the VR page's **OpenGL on Vulkan (zink)** toggle sets it when automatic setup is off, and the automatic runtime profiles set it per runtime. `select_for_vr` uses it to choose between OpenGL via Zink and native OpenGL for a VR launch. The global **Graphics API** still selects the desktop renderer; explicit manual OpenGL or Zink choices are honored during VR, while an explicit Vulkan choice is adjusted to OpenGL for VR. When no explicit global renderer was saved, a stored `vr-zink` value does not force the desktop renderer; desktop stays Automatic.

## Diagnostics

Each launch writes graphics decision lines at the top of the normal Roblox log. A VR launch includes the runtime name; a desktop launch does not invent one:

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

A desktop launch reports `Launch mode: Desktop`, `VR device: Not checked (desktop launch)`, and the native Vulkan selection. A fallback adds `Fallback reason: ...`. Reasons come from the actual probe or policy result; they are not replaced with a generic failure message. Authentication cookies, account tokens, and unrelated environment values are not logged.

The Diagnostics system report includes the setting, last backend, VR launch state, Vulkan status, selected device, version, driver build, OpenGL status/renderer/version/EGL vendor, Zink status, renderer, and EGL vendor file.

## Performance and reliability

- Vulkan, Zink, and native OpenGL are probed once per five-minute capability cache, not per frame or repeatedly while playing.
- The Zink and native OpenGL probes are each capped at five seconds per child; a broken EGL vendor cannot hang a launch indefinitely.
- A failed probe leaves Vulkan usable when Vulkan itself passed, so only the affected path falls back.
- Every launch re-evaluates VR launch state and the headset probe; hardware capability results may be reused for five minutes.
- The selected backend is fixed for the lifetime of the Roblox process. It cannot be changed from outside after Roblox creates its graphics context.
- No automatic relaunch loop is used after a post-start Roblox failure. The existing process cleanup and log path handles that case.
- If no renderer is usable, Quadra reports the actual reasons and does not start Roblox with a forced backend.

## Testing

The test suite currently has 272 passing tests and two ignored hardware probes. The policy is unit-tested with mocked capabilities for all combinations of:

- VR/desktop launch;
- Vulkan available/unavailable;
- Zink available/unavailable;
- native OpenGL available/unavailable;
- manual Vulkan, OpenGL, and Zink;
- stale Mesa, EGL, and Vulkan environment values;
- invalid/missing capability data;
- a Studio Zink request when native OpenGL is missing.

The Zink and native OpenGL probe parent sides are tested with real short-lived child processes. The child environment is tested through the production `apply_environment` path on a `Command`, including stale-variable removal. The OpenXR probe's result mapping is unit-tested for success, missing headset, unsupported form factor, and runtime unavailable.

A real hardware check was run on the development machine's NVIDIA RTX 3060:

- Vulkan 1.4.357 and Zink reported `zink Vulkan 1.4(NVIDIA GeForce RTX 3060 (NVIDIA_PROPRIETARY))` with OpenGL 4.6.
- The production native OpenGL probe child, using the NVIDIA EGL vendor file, returned `NVIDIA GeForce RTX 3060/PCIe/SSE2` with OpenGL 3.3.0 NVIDIA 620.73.04. A run without a vendor file returned llvmpipe; that software result is rejected.
- No AMD or Intel hardware was available.
- WiVRn and Monado runtime manifests were found, but neither runtime service was running. The production OpenXR probe correctly reported that the runtime was unavailable. No real headset/OpenXR session was available, so an in-headset VR launch and the `xrGetSystem` success path were not hardware-tested.

See `GRAPHICS_API_TEST_RESULTS.md` for the test record and `VR_GRAPHICS_SELECTION.md` for the VR-specific behavior.

## Troubleshooting

**Automatic chose native OpenGL on a desktop launch**

Read the `Vulkan:` and `Fallback reason:` lines in the Roblox log or the Graphics details. A missing loader, no device with a graphics queue and swapchain, a software-only device, or failed device initialization all reject Vulkan.

**Automatic chose native OpenGL for VR**

The VR path needs Zink to combine Roblox's OpenGL renderer with Vulkan. Check the `Mesa Zink:` line and its reason. Native OpenGL is the correct fallback, not a Zink session.

**VR was requested but Roblox started in desktop mode**

Check the VR diagnostic and the `VR:` line. The usual causes are no headset recognised by the runtime, the runtime service not running, no active runtime manifest, or a Rosemary without VR support. Quadra does not pretend that a desktop process is a VR launch.

**Zink is reported available but Roblox does not start**

The probe verifies that the driver stack can create a Zink context; it cannot prove Roblox's own window/VR context will initialize. Check Roblox's graphics log after the `[Graphics]` lines. Quadra deliberately does not launch a second client automatically.

**A manual choice is not honored**

The saved choice remains, but the launch may fall back if that backend failed its probe. The status and `Fallback reason` show what was used. Vulkan during VR becomes Zink when possible because VR requires OpenGL; that adjustment is shown in the selection reason. A manual OpenGL choice is honored even when the native OpenGL probe fails, with the probe reason shown.

**OpenGL is reported unavailable**

Check the `OpenGL:` reason and Graphics details. The probe requires a hardware EGL vendor and a real OpenGL 3.3 context; llvmpipe/softpipe/software rendering, a missing EGL vendor, and a Zink-only context are rejected.

## Boundaries

- Quadra does not install, remove, or modify graphics drivers or Mesa packages.
- Quadra does not write global Vulkan/Mesa environment variables or edit the desktop's graphics configuration.
- Quadra does not change the separate overlay.
- Quadra does not replace Iced or wgpu.
- A connected headset alone never changes renderer selection.
- The feature does not claim that Roblox's internal graphics initialization succeeded merely because the preflight probe passed.
