# Graphics API Test Results

Date: 2026-12-01

## Automated checks

Run from the Quadra workspace:

```text
cargo test -p quadra --bin quadra --locked
cargo check -p quadra --bin quadra --locked
cargo build -p quadra --bin quadra --locked
```

Results:

- Unit tests: **272 passed, 0 failed, 2 ignored**. The ignored tests are hardware probes, intentionally opt-in because they read the machine's Vulkan/EGL stack.
- `cargo check`: passed.
- Debug build: passed.
- No test-only compiler warnings remained after cleaning the new probe imports.

## Policy and detection tests

`src/backend/graphics/policy.rs`, `graphics/vulkan.rs`, `graphics/zink.rs` (with `zink/egl.rs` and `zink/probe.rs`), `graphics/opengl.rs`, `backend/graphics.rs`, `backend/vr/openxr.rs`, and `state/graphics.rs` cover:

| VR | Vulkan | Zink | Native OpenGL | Expected | Result |
| --- | --- | --- | --- | --- | --- |
| Yes | Yes | Yes | Yes | OpenGL via Zink | Pass |
| No | Yes | Yes | Yes | Native Vulkan | Pass |
| Yes | Yes | No | Yes | Native OpenGL fallback | Pass |
| No | Yes | No | Yes | Native Vulkan | Pass |
| Yes | No | No | Yes | Native OpenGL | Pass |
| No | No | No | Yes | Native OpenGL | Pass |
| Yes | No | Yes | Yes | Native OpenGL (Zink requires Vulkan) | Pass |
| No | No | Yes | Yes | Native OpenGL (Zink requires Vulkan) | Pass |
| Yes or no | No | No | No | No launch, both reasons reported | Pass |

The detection layer is injectable, so failure cases run through the real detection and selection code instead of only passing `vulkan = false`:

- A Vulkan instance/extension/device failure is stored as an unavailable reason and becomes the fallback reason.
- A failing Zink context leaves Vulkan available and makes only Zink unavailable.
- A failing native OpenGL probe is stored separately and blocks a fallback that would otherwise force native OpenGL.
- A successful Zink result populates the renderer, OpenGL version, and EGL vendor path.
- A successful native OpenGL result populates the renderer, version, and vendor path.
- A configured EGL vendor list is read in order. Empty or missing configured values fall back to standard discovery in the production probe path; that discovery helper is compiled out of unit tests.
- A failed VR preparation is retained as a VR attempt in the report, with its actual error and the desktop backend used.
- A Vulkan failure never calls the Zink probe.

Additional unit coverage:

- Desktop Automatic never selects Zink, even when Zink is available.
- VR Automatic uses Zink only when both Vulkan and Zink are available.
- Zink failure during VR falls back to native OpenGL only when native OpenGL is usable.
- Zink is never selected without a usable Vulkan device, including for manual choices.
- A Zink choice resolves to native OpenGL for Studio with a recorded policy adjustment; if native OpenGL is unavailable, Studio is not launched.
- The VR settings row is built from a separate last-VR report, so a later desktop or Studio launch cannot make it claim VR was never used.
- Manual Vulkan, OpenGL, and Zink choices are preserved when available.
- Manual choices fall back when their backend is missing; a manual OpenGL choice is honored even when its probe fails and records the probe reason.
- Manual Vulkan during VR resolves to Zink or native OpenGL. The Zink adjustment does not open an error dialog; the no-Zink result does.
- The picker offers Automatic always; while detection is known, Vulkan/OpenGL/Zink are offered only when available (or already chosen); while detection is still running, all three remain selectable.
- Native OpenGL emits its EGL vendor file and `VK_DRIVER_FILES=/dev/null`, removes `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM`, and forces the launched client's OpenGL fast flags; SteamVR keeps Vulkan and removes `VK_DRIVER_FILES` instead.
- Native Vulkan removes stale `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `__EGL_VENDOR_LIBRARY_FILENAMES`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM`.
- Zink removes stale `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `GALLIUM_DRIVER`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM`.
- A child environment can override a user value and can remove an inherited value.
- Zink requirement checks accept extensions promoted to core and report missing entries.
- Device ranking prefers discrete over integrated over virtual over CPU.
- Logs contain the actual backend, launch mode, selected GPU, Vulkan/OpenGL/Zink availability, OpenGL renderer, VR device confirmation, and fallback reason.
- Settings parse Automatic by default, preserve all manual renderer names, and migrate `vr-zink` to Automatic only when no explicit renderer was saved.

## VR launch-intent tests

The OpenXR probe is covered at two levels:

- The result mapper treats a successful `xrGetSystem` with a non-zero HMD system as confirmed, a successful call with no system as an error, `XR_ERROR_FORM_FACTOR_UNAVAILABLE` (-35) and `XR_ERROR_FORM_FACTOR_UNSUPPORTED` (-34) as safe non-VR outcomes, and `XR_ERROR_RUNTIME_UNAVAILABLE` (-51) as a runtime diagnostic.
- The parent/child reader tests read a successful JSON result, a failed result, a missing result, and an output with no JSON.

The VR launch flag in `backend.rs` comes from successful `vr::prepare`, which now includes the OpenXR HMD probe. The policy tests exercise both values of `vr_active`; they do not plug in a headset or open an OpenXR session.

## Probe process tests

The Zink and native OpenGL probes run as separate processes. Their parent side is tested with real short-lived child processes, not mocks:

- reads a JSON result from stdout after unrelated driver output;
- reports a child's `ok: false` error;
- reports a child that exits without JSON, including its stderr excerpt;
- kills and waits for a child that exceeds the timeout.

These tests cover the production spawn/poll/drain/parse code. The native OpenGL acceptor separately rejects Zink, llvmpipe/softpipe/software renderers, and accepts a hardware renderer with its vendor file.

## Real hardware test

Machine:

- GPU: NVIDIA GeForce RTX 3060
- Vulkan: available, API 1.4.357, driver build 2601664768
- Zink: available
- Zink renderer: `zink Vulkan 1.4(NVIDIA GeForce RTX 3060 (NVIDIA_PROPRIETARY))`
- Zink OpenGL version: `4.6 (Core Profile) Mesa 26.3.1-arch3.5`
- Mesa EGL vendor: `/usr/share/glvnd/egl_vendor.d/50_mesa.json`

The Zink check created a real EGL surfaceless OpenGL 3.3 context and rejected anything whose renderer did not contain `zink`.

A production Zink probe child was run directly with the exact Zink environment. It returned:

```json
{"ok":true,"renderer":"zink Vulkan 1.4(NVIDIA GeForce RTX 3060 (NVIDIA_PROPRIETARY))","version":"4.6 (Core Profile) Mesa 26.3.1-arch3.5","error":""}
```

The production native OpenGL probe child was run with the NVIDIA EGL vendor file and surfaceless EGL (`EGL_PLATFORM=surfaceless __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/10_nvidia.json`) and returned:

```json
{"ok":true,"renderer":"NVIDIA GeForce RTX 3060/PCIe/SSE2","version":"3.3.0 NVIDIA 620.73.04","error":""}
```

The same native probe without a vendor file returned llvmpipe; the native acceptor rejects software renderers, so that result is not selected. This is why native OpenGL detection enumerates GLVND vendor files and records the one that produced a hardware context.

The same hardware capability test was run with `VK_ICD_FILENAMES=/dev/null` in the parent environment. The Vulkan probe still reported the RTX 3060 and Zink remained available, confirming that the probe does not inherit a stale loader override from the process that launched Quadra.

The WiVRn (`/usr/share/openxr/1/openxr_wivrn.json`) and Monado (`/usr/share/openxr/1/openxr_monado.json`) manifests were present, but neither runtime service was running. The production OpenXR probe correctly returned `The OpenXR runtime isn't running or couldn't be reached...` rather than claiming a headset was available.

## Performance

No in-game performance measurement was made. This change does **not** claim that Zink is faster or slower than native Vulkan.

The Vulkan + Zink capability test completed in well under a second in the debug test build; the native OpenGL child was measured separately. In production, the result is cached for five minutes, so startup and a launch share the probes; the per-launch cost after that is the VR headset preflight (when VR is requested) and policy selection. The Zink and native OpenGL probes are each capped at five seconds per child, and native OpenGL discovery has a twelve-second total budget. No release-build launch timing was measured.

## Not tested

The following were not exercised and are not claimed as working:

- Real VR headset/OpenXR session and in-headset rendering.
- The `xrGetSystem` success path against a live runtime/headset.
- VR frame time, frame pacing, reprojection, or runtime stability.
- Actual Roblox Player or Studio startup with each backend.
- Roblox's own graphics initialization success/failure after process launch.
- AMD, Intel, hybrid-GPU, multi-GPU, or software-only systems beyond the unit-level policy/ranking tests.
- Account authentication and sign-in flows (no authentication code was changed).
- A real application restart through the GUI; persistence is covered by settings parsing tests.
- The settings UI was not clicked through. The app compiles and the policy is covered by tests, but visual layout and status text were not visually verified.
- The fallback error dialog was not opened through the GUI. Its decision rule is unit-tested; its rendered wording was not visually verified.
- Per-backend CPU, GPU, RAM, VRAM, startup-time, or frame-time measurements.

## Acceptance status

- VR launch mode detection: implemented with settings + runtime prerequisites + an OpenXR HMD probe; unit-tested; live headset not available.
- Headset connection alone does not select VR graphics: implemented by requiring the VR setting and a successful OpenXR HMD preflight; policy-tested at the `vr_active` boundary.
- Desktop uses native Vulkan when usable: implemented and unit-tested.
- VR uses Zink when Vulkan and Zink are usable: implemented and unit-tested; Zink context verified on this NVIDIA machine.
- Native OpenGL when Vulkan is unavailable or VR Zink is unavailable: implemented and unit-tested, including injected initialization failures; native OpenGL hardware probe verified on this NVIDIA machine.
- Failed initialization handled safely before launch: implemented; no automatic post-start relaunch; no forced renderer when none is usable.
- Existing manual settings remain usable: implemented and unit-tested.
- Automatic is the default and migrates old settings: implemented and unit-tested.
- UI shows the actual backend: implemented; not visually verified.
- Child-only environment changes: implemented in `rosemary_environment`; no global graphics changes.
- Player and Studio paths: both wired through the same selection and environment code. Studio writes its own `ClientAppSettings.json` through `write_client_settings_for(Client::Studio, ...)`, not Player's. When native OpenGL is selected, both receive the OpenGL fast flags. Zink resolves to native OpenGL for Studio because Studio has no VR path; if native OpenGL is missing, Studio is not launched. Actual Roblox launches not run.
- No existing tests regressed: 272 tests pass, `cargo check` passes, debug build passes.
