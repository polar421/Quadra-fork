# Zink Compatibility

Zink is Mesa's OpenGL implementation on top of Vulkan. It is not a standalone API and cannot work when Vulkan is unavailable. Quadra treats Zink as usable only after a real OpenGL context is created through it. A static extension list is collected as diagnostics, but it never decides the result on its own.

Reference: <https://docs.mesa3d.org/drivers/zink.html>

## Why Quadra checks instead of assuming

Vulkan support alone does not imply Zink:

- Mesa may not be installed, or its EGL vendor file may not be visible.
- The installed Mesa may not include Zink.
- The selected Vulkan device may lack extensions Zink needs.
- The driver may fail while creating a Zink context even though native Vulkan works.

The automatic VR policy therefore selects Zink only when the Zink probe succeeds. It does not set `MESA_LOADER_DRIVER_OVERRIDE=zink` just because a Vulkan device exists.

## Checks performed

The Zink check in `src/backend/graphics/zink.rs`:

1. Uses the Vulkan device that already passed native detection. Software-only devices never reach this point because native detection rejects them.
2. Finds Mesa's EGL vendor JSON:
   - first from a Mesa entry in `__EGL_VENDOR_LIBRARY_FILENAMES`;
   - otherwise `/usr/share/glvnd/egl_vendor.d/50_mesa.json`-style files in `/usr/share/glvnd/egl_vendor.d` and `/etc/glvnd/egl_vendor.d`, sorted.
3. Collects missing entries from the device's extension/API-version list. This list is a diagnostic aid, not the final authority: extensions are checked against their promoted core versions, and a probe failure includes the missing names.
4. Runs Quadra itself in a separate process with the Zink environment and asks it to create a real EGL surfaceless OpenGL 3.3 core context:
   - `MESA_LOADER_DRIVER_OVERRIDE=zink`
   - `__EGL_VENDOR_LIBRARY_FILENAMES=<the Mesa vendor JSON>`
   - `EGL_PLATFORM=surfaceless`
5. Requires the resulting `GL_RENDERER` string to contain `zink`; a normal Mesa software or hardware renderer is rejected. Native OpenGL has a separate probe that enumerates GLVND vendors and rejects Zink and software contexts.
6. Applies a five-second timeout and treats a timeout, missing output, invalid result, or failed context as Zink unavailable. The parent drains the child's stdout and stderr while it runs, so a chatty Vulkan layer cannot fill a pipe and stall the probe; a timeout or process error kills and waits for the child before returning.

The probe process is `quadra --quadra-probe-zink`. `main` handles that argument before the single-instance check and window startup, prints one JSON result, and exits. The probe loads `libEGL.so.1` and calls EGL/OpenGL directly; it does not open a Quadra window.

The static requirement list includes the Vulkan 1.0 Zink baseline plus promoted core features through Vulkan 1.4, robustness, scalar layout, and vertex attribute divisor. It is intentionally not used to reject a device by itself because Mesa versions differ; the real context creation is the deciding test, and missing entries are only appended to a probe failure message.

## Player and Studio

Zink is applied to Roblox Player. Studio has no VR launch, so a Zink choice resolves to native OpenGL for Studio with a recorded reason. Studio receives the same graphics environment and OpenGL fast flags when native OpenGL is selected. Vulkan and native OpenGL selections keep working for both clients.

## Child environment

When Zink is selected for Roblox Player, only the Roblox child receives:

```text
MESA_LOADER_DRIVER_OVERRIDE=zink
__EGL_VENDOR_LIBRARY_FILENAMES=<Mesa EGL vendor JSON>
```

Quadra does not set these globally, does not modify the desktop's graphics configuration, and does not replace or install drivers. User environment variables are applied first, then these intentional overrides. `GALLIUM_DRIVER`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, and `LIBGL_ALWAYS_SOFTWARE` are removed for Zink so a stale or user driver, software, or Vulkan-ICD override cannot replace it. When native OpenGL is selected instead, `MESA_LOADER_DRIVER_OVERRIDE`, `GALLIUM_DRIVER`, `VK_ICD_FILENAMES`, `LIBGL_ALWAYS_SOFTWARE`, and `EGL_PLATFORM` are removed and the native OpenGL EGL vendor file that passed its probe is selected; when native Vulkan is selected, the Mesa, EGL, Vulkan-driver, software, and Vulkan-ICD overrides are removed so a stale Zink/EGL choice cannot replace it.

No `VK_DRIVER_FILES=/dev/null` is added for Zink because Zink needs Vulkan. The probe process's `EGL_PLATFORM=surfaceless` is not added to the Roblox child: Roblox needs its normal window system surface.

## Driver and vendor status

- **NVIDIA proprietary:** verified on this machine with an RTX 3060. Vulkan 1.4.357 created successfully and Zink produced `zink Vulkan 1.4(NVIDIA GeForce RTX 3060 (NVIDIA_PROPRIETARY))` with OpenGL 4.6 (Mesa 26.3.1).
- **AMD and Intel:** the implementation is vendor-neutral and uses Mesa's EGL vendor discovery and a real context probe, but no AMD or Intel hardware was available for this change. No compatibility claim is made for them.
- **Software rendering:** rejected for Zink. A software Vulkan device is also rejected as the automatic Vulkan backend.

## VR and performance

VR uses Zink because Quadra's existing VR path needs Roblox's OpenGL renderer while retaining Vulkan access for runtimes such as SteamVR. Zink is not selected because it is assumed to be faster than native Vulkan; it is a translation layer and can add overhead.

No in-game frame-time, frame-pacing, CPU, GPU, VRAM, or VR-stability measurement was performed for this change. A real VR headset/runtime was unavailable. The five-second timeout applies only to the capability probe, not to Roblox startup.

## Known limitations

- The probe creates a surfaceless OpenGL context, while Roblox creates a window/VR context. The probe is strong evidence that the driver stack can create a Zink context, not proof that Roblox's own context will succeed.
- The probe clears software and Vulkan-ICD overrides so a stale `LIBGL_ALWAYS_SOFTWARE` or `VK_ICD_FILENAMES` value cannot turn working Zink into llvmpipe or an EGL failure.
- A user can manually choose Zink outside VR. It is honored for Roblox Player only when the same probe succeeds; Studio uses native OpenGL instead.
- A user environment variable that disables Vulkan for the child, such as `VK_DRIVER_FILES=/dev/null`, is removed when Zink is selected. The Zink probe itself also clears it; a stale OpenGL fallback variable cannot make Zink look unavailable.
- If Zink fails, the VR path uses native OpenGL and reports the failure; it does not claim Zink is active.
