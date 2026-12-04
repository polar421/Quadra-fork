# Automatic graphics selection

The GTK frontend chooses a rendering path at launch. The default is
`Renderer::Automatic`; manual choices remain available in the Graphics group
under `Settings → General` (Runtime) but are no longer forced by the VR switch.

## Selection matrix

| Launch | Vulkan | Mesa Zink | Chosen backend |
| --- | --- | --- | --- |
| Desktop, Automatic | available | any | Native Vulkan |
| Desktop, Automatic | unavailable | any | Native OpenGL |
| Actual VR, Automatic | available | available | OpenGL via Zink |
| Actual VR, Automatic | available | unavailable | Native OpenGL |
| Actual VR, Automatic | unavailable | any | Native OpenGL |
| Any, manual Vulkan | available | any | Native Vulkan |
| Any, manual OpenGL | any | any | Native OpenGL |
| Any, manual Zink | available | available | OpenGL via Zink |
| Any, manual Zink | missing | any | Native OpenGL |

`desktop` means no successfully prepared OpenXR session. A connected headset,
an enabled `Play in VR` switch, or a configured runtime is not enough: the
OpenXR session must pass the headset preflight. This is what prevents Zink from
being selected merely because a headset is plugged in.

## Probes

The probes run as short-lived child processes before a launch and at startup:

- **Vulkan**: `src/backend/graphics/vulkan.rs` creates an instance and a logical
  device, requires a graphics queue and `VK_KHR_swapchain`, rejects software-only
  devices, and reports the selected GPU.
- **Native OpenGL**: `src/backend/graphics/opengl.rs` creates an EGL/OpenGL
  3.3 context, rejects Zink and software renderers (llvmpipe/softpipe/swrast),
  and records the EGL vendor file.
- **Mesa Zink**: `src/backend/graphics/zink.rs` checks the Vulkan feature list
  and creates a surfaceless EGL context with Mesa's Zink driver, requiring the
  renderer string to identify Zink.
- **Headset**: `src/backend/vr/openxr.rs` loads the OpenXR loader, creates an
  instance, and asks for a head-mounted-display system. It reports unavailable
  runtimes/headsets as errors rather than pretending VR is active.

The probe entry points are dispatched in `main` before GTK starts:
`--quadra-probe-opengl`, `--quadra-probe-zink` and `--quadra-probe-openxr`.
Capability probes are cached for five minutes; the Appearance page's
`Check again` button invalidates that cache and reruns them.

## Launch flow

`start_playing` performs installation/mod preparation, asks `vr::prepare` when
VR is enabled, detects capabilities, and builds a `GraphicsReport`:

- requested renderer (Automatic or the manual selection);
- whether the OpenXR session actually started;
- the runtime name or VR error;
- backend, fallback reason and full capabilities.

If no backend exists, Roblox is not started and the reason is shown in the
existing error dialog. Otherwise the report is passed to `launch.rs`.

For a real VR session with automatic setup, the VR-specific request is
Automatic (so the matrix chooses Zink when possible). If automatic VR setup is
off, the existing Zink switch chooses between Zink and native OpenGL. A manual
global renderer is still honored/adjusted by the same policy.

## Child environment and fast flags

`src/backend/launch.rs` applies one managed set of variables after the base
environment and before VR variables:

- **Zink**: `MESA_LOADER_DRIVER_OVERRIDE=zink`, the detected Mesa EGL vendor
  file, and removal of inherited Vulkan driver overrides.
- **Native OpenGL**: the probed EGL vendor file and, unless SteamVR needs Vulkan
  for frame handoff, `VK_DRIVER_FILES=/dev/null`.
- **Vulkan**: removes inherited Mesa/Zink/software overrides.

Inherited and user-configured copies of these managed variables are removed
first, so a previous launch cannot leak its choice into the next one. OpenGL and
Zink launches also set Roblox's OpenGL fast flags; Vulkan launches do not.
Presentation mode is used for Vulkan and swap interval for OpenGL/Zink.

The selection is written to `roblox.log` as `[Graphics]` lines, including the
launch mode, selected GPU, probe statuses, chosen renderer, reason, fallback and
whether OpenXR confirmed a headset.

## Tests

The unit suite covers the full matrix, Zink/Vulkan fallbacks, manual overrides,
Studio's inability to use Zink, environment cleanup, log text, the
"connected headset alone does not select Zink" rule, and manual VR Zink being
limited to a real VR launch. OpenXR probe parsing and failure cases are tested
without requiring a headset.

## Limitations

A successful `xrGetSystem` does not guarantee that a game session can render
inside every runtime. If Roblox itself fails to initialize, inspect
`roblox.log`; Quadra does not attempt a second different renderer inside an
already-running VR process.
