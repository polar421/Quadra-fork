# Vulkan Capability Detection

Vulkan availability is determined by creating real Vulkan objects through the installed loader. Quadra does not infer support from the GPU model and does not parse `vulkaninfo` output.

## Detection sequence

`src/backend/graphics/vulkan.rs::probe` performs these checks:

1. Load the Vulkan loader with `ash::Entry::load`. A missing loader is a failure with its loader error.
2. Create a Vulkan instance with application version 0.0.1 and API version 1.0. Instance-creation errors (including missing ICDs) are reported.
3. Read the loader's instance extensions and require `VK_KHR_surface`. This confirms the loader has a window-system integration path.
4. Enumerate physical devices. No devices is a failure.
5. For each device, read its name, type, API version, driver version, queue families, and device extensions.
6. Keep only devices that expose a graphics queue and `VK_KHR_swapchain`.
7. Prefer a discrete GPU over integrated, virtual, and CPU devices. If no candidate has both requirements, report the missing queue/swapchain reason.
8. Reject a result that is only a software device. Software Vulkan is not treated as usable Roblox rendering.
9. Create a logical device with the device's graphics queue and enable `VK_KHR_swapchain`, then destroy it. Device-creation failure makes Vulkan unavailable for this launch.
10. Publish the chosen device name, API version, driver build, and an optional note when several Vulkan devices were found.

The device creation is the initialization check. A device whose driver accepts enumeration but cannot create a graphics device does not pass.

The instance is owned by a drop guard that destroys it on every return path, including extension enumeration, device enumeration, and logical-device creation failures. The logical device is destroyed before the instance.

## What is required and what is optional

Required for the automatic Vulkan path:

- a working loader and ICD;
- a physical device with a graphics queue;
- `VK_KHR_swapchain` on that device;
- successful logical-device creation.

Not required merely to declare Vulkan usable:

- ray tracing, mesh shaders, video decode, or other optional extensions;
- a specific API version beyond what the loader/device accepts for this probe;
- a particular vendor.

Zink has its own, stricter requirements. It is checked in a separate child, capped at five seconds; its result only affects selection for a VR launch or a manual Zink choice. Native OpenGL has a separate GLVND/EGL probe. A Vulkan device that is usable for native Roblox but not for Zink is still reported as Vulkan-available, with Zink unavailable and a reason.

## Selected GPU and multiple GPUs

The selected device is the highest-ranked candidate among the devices visible through the current Vulkan loader, using the discrete/integrated/virtual ordering above. The report includes the device name and a note when more than one device was found.

Quadra does not set a Vulkan device-selection environment variable and does not overwrite a user's GPU preference. This has two consequences:

- On a hybrid system, the probe deliberately picks the most capable device rather than assuming the integrated GPU represents the whole system.
- Rosemary's own physical-device choice is internal. Quadra cannot force it to match the probe without a device-selection interface in Rosemary. The result is therefore a real capability check of a usable device on the machine, not a guarantee about which of several usable devices Rosemary will choose.

Capabilities are cached in memory for five minutes, so the startup check and a launch share the expensive probes. A GPU or driver change is picked up after the cache expires or after a restart; VR launch state is re-evaluated on every launch.

## Errors and reporting

Detection returns a human-readable reason instead of a boolean. Examples produced by the code include:

- `Vulkan loader unavailable: ...`
- `Vulkan instance couldn't be created: ...`
- `No Vulkan physical devices were found.`
- `No Vulkan device can draw and present on the screen (graphics queue or VK_KHR_swapchain missing).`
- `Vulkan device couldn't be initialized: ...`
- `Only software Vulkan devices were found, which can't render Roblox.`

The fallback report, the settings details, and the Diagnostics report show these reasons. They are not replaced with a generic "Vulkan failed" message.

## Real result on this machine

The ignored hardware test was run on the development machine:

```text
vulkan: Available
vulkan_device: "NVIDIA GeForce RTX 3060"
vulkan_version: "1.4.357"
vulkan_driver: "driver build 2601664768"
```

This is an actual Vulkan loader/device check, not a mocked result. The native OpenGL probe on the same machine returned `NVIDIA GeForce RTX 3060/PCIe/SSE2` with OpenGL 3.3.0 NVIDIA 620.73.04 when given the NVIDIA EGL vendor file. It is the only machine tested for this change.

## Limitations

- Interface and presentation compatibility is checked through the swapchain extension and graphics queue, not by creating a window surface. A headless or broken display stack can still fail later in Roblox.
- The probe creates an instance without validation layers or application-specific extensions. Roblox may require additional instance extensions at runtime.
- Multi-GPU behavior is ranked and logged, but not observed with actual hybrid hardware in this test session.
