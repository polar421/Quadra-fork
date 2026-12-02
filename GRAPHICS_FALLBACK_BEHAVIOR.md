# Graphics Fallback Behavior

Fallbacks are decided before the Roblox process is started. The policy has no unbounded retry loop and never replaces a running graphics context.

## Automatic policy

| VR launch | Usable Vulkan | Usable Zink | Usable native OpenGL | Result | Fallback recorded |
| --- | --- | --- | --- | --- | --- |
| Yes | Yes | Yes | any | OpenGL via Zink | No |
| No | Yes | Yes or No | any | Native Vulkan | No |
| Yes | Yes | No | Yes | Native OpenGL | Yes, Zink reason |
| No | Yes | No | any | Native Vulkan | No |
| Yes | No | No | Yes | Native OpenGL | Yes, Vulkan reason |
| No | No | No | Yes | Native OpenGL | Yes, Vulkan reason |
| Yes or No | No | No | No | No launch | Yes, both reasons |

A VR launch with Vulkan and no Zink does not silently switch to native Vulkan. It uses the native OpenGL fallback and records why the VR-specific Zink path was unavailable. If native OpenGL is also unusable, Quadra refuses the launch and reports both failures rather than forcing a renderer.

## Manual choices

- **Vulkan** (stored as `metal`) when Vulkan is usable: native Vulkan.
- **Vulkan** when Vulkan is unusable: native OpenGL with a fallback report and a user-visible error, because the requested backend could not be honored.
- **Vulkan** during VR: Zink when usable, reported as a policy adjustment without a dialog; native OpenGL otherwise, with a fallback report and a user-visible error.
- **OpenGL**: honored when the native OpenGL probe succeeds; otherwise the explicit manual choice is still used, with the probe reason reported. Automatic never forces an unverified native OpenGL context.
- **OpenGL via Zink** when Zink is usable: Zink.
- **OpenGL via Zink** when Zink is unusable: native OpenGL with a fallback report and a user-visible error.

The manual choice remains saved. A fallback applies to that launch; it does not rewrite the user's setting.

## VR preparation failure

If VR was requested but `vr::prepare` fails (missing VR library, unsupported Rosemary, missing OpenXR loader, no active runtime, or no headset returned by the OpenXR HMD probe), Quadra reports the existing VR error and launches Roblox without VR. Graphics selection receives `vr_active = false` and uses the desktop policy. This avoids forcing OpenGL when the user is receiving a normal desktop launch after a VR setup failure.

## Failures before process start

When Vulkan initialization, device enumeration, the Zink context probe, or the native OpenGL probe fails:

1. The reason is stored in the capability report.
2. The affected backend is marked unavailable for that launch.
3. Selection falls back according to the table above.
4. The reason is shown in the Graphics details and written to the Roblox log.
5. The launch continues with native OpenGL where possible; if it is not possible, the launch is refused with both reasons.

No partially created Vulkan instance/device is left behind: the instance is owned by a drop guard that destroys it on every return path, and the logical device is destroyed before the instance. The Zink and native OpenGL probes are separate processes; their output is drained while they run, and a timeout or process error kills and waits for the child. A failed probe does not leave a Roblox process because selection happens before Roblox is spawned.

## Failure after Roblox starts

Quadra cannot replace an initialized graphics context from outside the Roblox process. If Roblox's own graphics initialization fails after the process starts:

- the failure remains in the Roblox log and the existing UI/log behavior;
- Quadra does not launch another Roblox instance or a second backend attempt automatically;
- the existing child exit and cleanup path handles the process;
- the Graphics details' "Roblox graphics started" row remains a useful signal that the expected log marker did not appear.

This is a deliberate safety boundary: automatic relaunching could create duplicate clients, bypass account/session handling, or enter an endless startup loop. The preflight checks reduce the chance of this case but cannot guarantee Roblox's internal initialization.

## Studio

Studio uses the same selection and child environment, evaluated as a desktop launch. It has no VR path. A Zink choice resolves to native OpenGL for Studio with a recorded reason when native OpenGL is usable; if it is not, Studio is not launched. Studio receives the same OpenGL fast flags when native OpenGL is selected. The setting remains saved for Roblox Player. Vulkan and native OpenGL selections apply to Studio unchanged.

## Runtime changes

Changing VR mode, connecting a headset, losing an OpenXR session, or changing the Graphics API while Roblox is running does not switch the active backend. The new configuration is used on the next launch. Quadra does not terminate an active session to apply it.

## Reporting

- The settings status uses the actual selected backend and includes the fallback reason.
- A manual backend failure opens Quadra's existing error report. A deliberate VR adjustment (manual Vulkan becoming Zink) is recorded without opening an error.
- The Graphics details and Diagnostics report include the selected device, driver build, native OpenGL renderer/version/EGL vendor, Zink renderer/version, and Mesa EGL vendor file.
- The Roblox log starts with `[Graphics]` selection lines, including `Fallback reason` when applicable.
- The Diagnostics system report includes the last backend and detected capabilities.

## What is not covered

- Real headset/VR runtime fallback behavior was not tested.
- Roblox's own failure to initialize a selected backend was not reproduced.
- No automatic post-start fallback/relaunch was implemented, as explained above.
