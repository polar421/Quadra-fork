mod opengl;
mod policy;
mod vulkan;
mod zink;

use crate::state::{Availability, GraphicsCapabilities};
#[cfg(not(test))]
use std::sync::{Mutex, OnceLock};
#[cfg(not(test))]
use std::time::{Duration, Instant};

pub use opengl::{probe_requested as opengl_probe_requested, run_probe as run_opengl_probe};
pub use policy::{environment, log_lines, select, select_for_vr, without_zink};
pub use zink::{probe_requested, run_probe};

pub fn initialize(state: &crate::state::AppState) {
    let state = state.clone();
    super::background::run_quietly(
        || Ok(detect()),
        move |result| {
            if let Ok(capabilities) = result {
                state.set_detected_graphics_capabilities(capabilities);
            }
        },
    );
}

#[cfg(not(test))]
const CAPABILITY_CACHE_TTL: Duration = Duration::from_secs(5 * 60);

pub fn detect() -> GraphicsCapabilities {
    #[cfg(test)]
    {
        return detect_uncached();
    }
    #[cfg(not(test))]
    {
        static CACHE: OnceLock<Mutex<Option<(Instant, GraphicsCapabilities)>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(None));
        if let Some((detected_at, capabilities)) = cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            && detected_at.elapsed() < CAPABILITY_CACHE_TTL
        {
            return capabilities.clone();
        }

        let capabilities = detect_uncached();
        *cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) =
            Some((Instant::now(), capabilities.clone()));
        capabilities
    }
}

fn detect_uncached() -> GraphicsCapabilities {
    detect_with(vulkan::probe, zink::check, opengl_probe)
}

#[cfg(not(test))]
fn opengl_probe() -> Result<opengl::OpenGlProbe, String> {
    opengl::check()
}

#[cfg(test)]
fn opengl_probe() -> Result<opengl::OpenGlProbe, String> {
    Err("The OpenGL probe is not run in the test process.".to_owned())
}

fn detect_with(
    vulkan_probe: impl FnOnce() -> Result<(vulkan::VulkanDevice, String), String>,
    zink_probe: impl FnOnce(&vulkan::VulkanDevice) -> Result<zink::ZinkProbe, String>,
    opengl_probe: impl FnOnce() -> Result<opengl::OpenGlProbe, String>,
) -> GraphicsCapabilities {
    let mut capabilities = GraphicsCapabilities::default();

    match opengl_probe() {
        Ok(probe) => {
            capabilities.opengl = Availability::Available;
            capabilities.opengl_renderer = probe.renderer;
            capabilities.opengl_version = probe.version;
            capabilities.opengl_egl_vendor = probe.egl_vendor;
        }
        Err(reason) => capabilities.opengl = Availability::Unavailable(reason),
    }

    let (availability, device, note) = match vulkan_probe() {
        Ok((device, note)) => (Availability::Available, Some(device), note),
        Err(reason) => (Availability::Unavailable(reason), None, String::new()),
    };
    capabilities.vulkan = availability;
    capabilities.vulkan_note = note;

    let Some(device) = device else {
        capabilities.zink = Availability::Unavailable(
            "Zink needs Vulkan, and no usable Vulkan device was found.".to_owned(),
        );
        return capabilities;
    };

    capabilities.vulkan_device = device.name.clone();
    capabilities.vulkan_version = format!("{}.{}.{}", device.api.0, device.api.1, device.api.2);
    capabilities.vulkan_driver = format!("driver build {}", device.driver_version);

    match zink_probe(&device) {
        Ok(probe) => {
            capabilities.zink = Availability::Available;
            capabilities.zink_renderer = probe.renderer;
            capabilities.zink_version = probe.version;
            capabilities.zink_egl_vendor = Some(probe.vendor.display().to_string());
        }
        Err(reason) => capabilities.zink = Availability::Unavailable(reason),
    }

    capabilities
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{GraphicsBackend, Renderer};
    use ash::vk;

    fn device() -> vulkan::VulkanDevice {
        vulkan::VulkanDevice {
            handle: vk::PhysicalDevice::null(),
            name: "Test GPU".to_owned(),
            kind: vk::PhysicalDeviceType::DISCRETE_GPU,
            api: (1, 3, 0),
            driver_version: 42,
            extensions: Vec::new(),
            graphics_queue: 0,
            software: false,
        }
    }

    fn opengl_ok() -> Result<opengl::OpenGlProbe, String> {
        Ok(opengl::OpenGlProbe {
            renderer: "Mesa Test GPU".to_owned(),
            version: "4.6 (Core Profile) Mesa".to_owned(),
            egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned()),
        })
    }

    #[test]
    fn a_vulkan_initialization_failure_is_reported_with_its_reason() {
        let capabilities = detect_with(
            || Err("Vulkan instance couldn't be created: test failure".to_owned()),
            |_| unreachable!("Zink is not checked without Vulkan"),
            opengl_ok,
        );

        assert_eq!(
            capabilities.vulkan,
            Availability::Unavailable(
                "Vulkan instance couldn't be created: test failure".to_owned()
            )
        );
        assert!(
            capabilities
                .zink
                .reason()
                .is_some_and(|reason| reason.contains("needs Vulkan"))
        );

        let report = select(Renderer::Automatic, false, capabilities);
        assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
        assert!(
            report
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("test failure"))
        );
    }

    #[test]
    fn a_failing_zink_context_leaves_vulkan_usable() {
        let capabilities = detect_with(
            || Ok((device(), String::new())),
            |_| Err("The OpenGL context wasn't Zink (renderer: llvmpipe).".to_owned()),
            opengl_ok,
        );

        assert_eq!(capabilities.vulkan, Availability::Available);
        assert_eq!(capabilities.vulkan_device, "Test GPU");
        assert_eq!(capabilities.vulkan_version, "1.3.0");
        assert_eq!(capabilities.vulkan_driver, "driver build 42");
        assert_eq!(
            capabilities.zink,
            Availability::Unavailable(
                "The OpenGL context wasn't Zink (renderer: llvmpipe).".to_owned()
            )
        );

        let report = select(Renderer::Automatic, true, capabilities);
        assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
        assert!(
            report
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("llvmpipe"))
        );
    }

    #[test]
    fn a_working_zink_probe_reports_its_renderer_and_vendor() {
        let capabilities = detect_with(
            || {
                Ok((
                    device(),
                    "2 Vulkan devices found; using Test GPU.".to_owned(),
                ))
            },
            |_| {
                Ok(zink::ZinkProbe {
                    renderer: "zink Vulkan 1.4(Test GPU)".to_owned(),
                    version: "4.6 (Core Profile) Mesa".to_owned(),
                    vendor: "/usr/share/glvnd/egl_vendor.d/50_mesa.json".into(),
                })
            },
            opengl_ok,
        );

        assert_eq!(capabilities.zink, Availability::Available);
        assert_eq!(capabilities.zink_renderer, "zink Vulkan 1.4(Test GPU)");
        assert_eq!(capabilities.zink_version, "4.6 (Core Profile) Mesa");
        assert_eq!(
            capabilities.zink_egl_vendor.as_deref(),
            Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json")
        );
        assert_eq!(
            capabilities.vulkan_note,
            "2 Vulkan devices found; using Test GPU."
        );
    }

    #[test]
    fn a_failing_native_opengl_probe_is_reported() {
        let capabilities = detect_with(
            || Err("Vulkan is unavailable".to_owned()),
            |_| unreachable!("Zink is not checked without Vulkan"),
            || Err("EGL couldn't initialize".to_owned()),
        );

        assert_eq!(
            capabilities.opengl,
            Availability::Unavailable("EGL couldn't initialize".to_owned())
        );
        assert_eq!(
            capabilities.zink,
            Availability::Unavailable(
                "Zink needs Vulkan, and no usable Vulkan device was found.".to_owned()
            )
        );
    }

    #[test]
    #[ignore = "reads the machine's Vulkan and EGL drivers"]
    fn probes_this_machine() {
        let capabilities = detect();
        println!("{capabilities:#?}");
        assert_ne!(capabilities.vulkan, Availability::Unknown);
        assert_ne!(capabilities.zink, Availability::Unknown);
    }
}
