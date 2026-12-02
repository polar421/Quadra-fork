use crate::state::{Choice, GraphicsBackend, GraphicsCapabilities, GraphicsReport, Renderer};

pub fn select(
    requested: Renderer,
    vr_active: bool,
    capabilities: GraphicsCapabilities,
) -> GraphicsReport {
    select_for_vr(requested, vr_active, vr_active, capabilities)
}

pub fn select_for_vr(
    requested: Renderer,
    vr_active: bool,
    vr_zink: bool,
    capabilities: GraphicsCapabilities,
) -> GraphicsReport {
    let vulkan = capabilities.vulkan_available();
    let zink = vulkan && capabilities.zink_available();
    let mut fallback = None;
    let mut fallback_is_adjustment = false;

    let backend = match (requested, vr_active) {
        (Renderer::Automatic, false) if vulkan => Some(GraphicsBackend::Vulkan),
        (Renderer::Automatic, false) => {
            fallback_to_opengl(&capabilities, &mut fallback, vulkan_reason(&capabilities))
        }
        (Renderer::Automatic, true) if vr_zink && vulkan && zink => Some(GraphicsBackend::Zink),
        (Renderer::Automatic, true) if vr_zink && vulkan => {
            fallback_to_opengl(&capabilities, &mut fallback, zink_reason(&capabilities))
        }
        (Renderer::Automatic, true) if vr_zink => {
            fallback_to_opengl(&capabilities, &mut fallback, vulkan_reason(&capabilities))
        }
        (Renderer::Automatic, true) if capabilities.opengl_available() => {
            Some(GraphicsBackend::OpenGl)
        }
        (Renderer::Automatic, true) if zink => {
            fallback = Some(
                "VR uses native OpenGL for this runtime, but it is unavailable; OpenGL via Zink was used instead."
                    .to_owned(),
            );
            fallback_is_adjustment = true;
            Some(GraphicsBackend::Zink)
        }
        (Renderer::Automatic, true) => fallback_to_opengl(
            &capabilities,
            &mut fallback,
            format!(
                "VR uses native OpenGL for this runtime, and it is unavailable: {}",
                opengl_reason(&capabilities)
            ),
        ),
        (Renderer::Metal, false) if vulkan => Some(GraphicsBackend::Vulkan),
        (Renderer::Metal, false) => {
            fallback_to_opengl(&capabilities, &mut fallback, vulkan_reason(&capabilities))
        }
        (Renderer::Metal, true) if vr_zink && zink => {
            fallback =
                Some("VR needs OpenGL, so OpenGL via Zink was used instead of Vulkan.".to_owned());
            fallback_is_adjustment = true;
            Some(GraphicsBackend::Zink)
        }
        (Renderer::Metal, true) if vr_zink => fallback_to_opengl(
            &capabilities,
            &mut fallback,
            format!(
                "VR needs OpenGL, and Zink is unavailable: {}",
                zink_reason(&capabilities)
            ),
        ),
        (Renderer::Metal, true) if capabilities.opengl_available() => {
            fallback =
                Some("VR uses native OpenGL for this runtime, so Vulkan was not used.".to_owned());
            fallback_is_adjustment = true;
            Some(GraphicsBackend::OpenGl)
        }
        (Renderer::Metal, true) if zink => {
            fallback = Some(
                "VR uses native OpenGL, but it is unavailable; OpenGL via Zink was used instead."
                    .to_owned(),
            );
            fallback_is_adjustment = true;
            Some(GraphicsBackend::Zink)
        }
        (Renderer::Metal, true) => fallback_to_opengl(
            &capabilities,
            &mut fallback,
            format!(
                "VR uses native OpenGL, and it is unavailable: {}",
                opengl_reason(&capabilities)
            ),
        ),
        (Renderer::OpenGl, _) if capabilities.opengl_available() => Some(GraphicsBackend::OpenGl),
        (Renderer::OpenGl, _) => {
            fallback = Some(format!(
                "Native OpenGL was selected manually; its probe failed: {}.",
                opengl_reason(&capabilities)
            ));
            fallback_is_adjustment = true;
            Some(GraphicsBackend::OpenGl)
        }
        (Renderer::Zink, _) if zink => Some(GraphicsBackend::Zink),
        (Renderer::Zink, _) => {
            fallback_to_opengl(&capabilities, &mut fallback, zink_reason(&capabilities))
        }
    };

    GraphicsReport {
        requested,
        vr_active,
        vr_requested: false,
        vr_runtime: None,
        vr_error: None,
        backend,
        fallback,
        fallback_is_adjustment,
        capabilities,
    }
}

fn fallback_to_opengl(
    capabilities: &GraphicsCapabilities,
    fallback: &mut Option<String>,
    reason: String,
) -> Option<GraphicsBackend> {
    if capabilities.opengl_available() {
        *fallback = Some(reason);
        Some(GraphicsBackend::OpenGl)
    } else {
        *fallback = Some(format!(
            "{reason} Native OpenGL is also unavailable: {}",
            opengl_reason(capabilities)
        ));
        None
    }
}

fn opengl_reason(capabilities: &GraphicsCapabilities) -> String {
    capabilities
        .opengl
        .reason()
        .unwrap_or("Native OpenGL is unavailable")
        .to_owned()
}

pub fn environment(
    report: &GraphicsReport,
    vr_needs_vulkan: bool,
) -> Vec<(String, Option<String>)> {
    match report.backend {
        Some(GraphicsBackend::Zink) => vec![
            (
                "MESA_LOADER_DRIVER_OVERRIDE".to_owned(),
                Some("zink".to_owned()),
            ),
            ("GALLIUM_DRIVER".to_owned(), None),
            (
                "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
                report.capabilities.zink_egl_vendor.clone(),
            ),
            ("VK_DRIVER_FILES".to_owned(), None),
            ("VK_ICD_FILENAMES".to_owned(), None),
            ("LIBGL_ALWAYS_SOFTWARE".to_owned(), None),
            ("EGL_PLATFORM".to_owned(), None),
        ],
        Some(GraphicsBackend::OpenGl) => vec![
            ("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None),
            ("GALLIUM_DRIVER".to_owned(), None),
            (
                "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
                report.capabilities.opengl_egl_vendor.clone(),
            ),
            (
                "VK_DRIVER_FILES".to_owned(),
                (!vr_needs_vulkan).then(|| "/dev/null".to_owned()),
            ),
            ("VK_ICD_FILENAMES".to_owned(), None),
            ("LIBGL_ALWAYS_SOFTWARE".to_owned(), None),
            ("EGL_PLATFORM".to_owned(), None),
        ],
        Some(GraphicsBackend::Vulkan) | None => vec![
            ("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None),
            ("GALLIUM_DRIVER".to_owned(), None),
            ("__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(), None),
            ("VK_DRIVER_FILES".to_owned(), None),
            ("VK_ICD_FILENAMES".to_owned(), None),
            ("LIBGL_ALWAYS_SOFTWARE".to_owned(), None),
            ("EGL_PLATFORM".to_owned(), None),
        ],
    }
}

pub fn without_zink(mut report: GraphicsReport) -> GraphicsReport {
    if report.backend == Some(GraphicsBackend::Zink) {
        if report.capabilities.opengl_available() {
            report.backend = Some(GraphicsBackend::OpenGl);
            report.fallback = Some(
                "OpenGL via Zink is only applied to Roblox Player; Studio uses native OpenGL."
                    .to_owned(),
            );
            report.fallback_is_adjustment = true;
        } else {
            report.backend = None;
            report.fallback = Some(format!(
                "Studio can't use OpenGL via Zink, and native OpenGL is unavailable: {}.",
                opengl_reason(&report.capabilities)
            ));
            report.fallback_is_adjustment = false;
        }
    }
    report
}

pub fn log_lines(report: &GraphicsReport) -> Vec<String> {
    let mut lines = vec![
        format!("[Graphics] Selection mode: {}", report.requested.label()),
        format!("[Graphics] Launch mode: {}", report.launch_mode_label()),
        format!(
            "[Graphics] Selected GPU: {}",
            if report.capabilities.vulkan_device.is_empty() {
                "not detected"
            } else {
                &report.capabilities.vulkan_device
            }
        ),
        format!("[Graphics] Vulkan: {}", report.capabilities.vulkan.status()),
        format!("[Graphics] OpenGL: {}", report.capabilities.opengl.status()),
        format!(
            "[Graphics] Mesa Zink: {}",
            report.capabilities.zink.status()
        ),
        format!("[Graphics] Selected renderer: {}", report.backend_label()),
        format!("[Graphics] Selection reason: {}", report.reason()),
    ];
    if !report.capabilities.opengl_renderer.is_empty() {
        lines.push(format!(
            "[Graphics] OpenGL renderer: {}",
            report.capabilities.opengl_renderer
        ));
    }
    if let Some(runtime) = report.vr_runtime.as_deref() {
        lines.push(format!("[Graphics] OpenXR runtime: {runtime}"));
        lines.push("[Graphics] VR device: Available (confirmed by OpenXR)".to_owned());
    } else if report.vr_requested {
        lines.push("[Graphics] VR device: Not confirmed (no running OpenXR runtime)".to_owned());
    } else {
        lines.push("[Graphics] VR device: Not checked (desktop launch)".to_owned());
    }
    if let Some(reason) = &report.fallback {
        lines.push(format!("[Graphics] Fallback reason: {reason}"));
    }
    lines.push(
        "[Graphics] Applied to the Roblox environment; initialization is checked in Roblox's log."
            .to_owned(),
    );
    lines
}

fn vulkan_reason(capabilities: &GraphicsCapabilities) -> String {
    capabilities
        .vulkan
        .reason()
        .unwrap_or("Vulkan is unavailable")
        .to_owned()
}

fn zink_reason(capabilities: &GraphicsCapabilities) -> String {
    if let Some(reason) = capabilities.zink.reason() {
        return reason.to_owned();
    }
    if !capabilities.vulkan_available() {
        return "Zink needs Vulkan, and no usable Vulkan device was found.".to_owned();
    }
    "Zink is unavailable".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Availability;

    fn capabilities(vulkan: Availability, zink: Availability) -> GraphicsCapabilities {
        GraphicsCapabilities {
            vulkan,
            zink,
            vulkan_device: "Test GPU".to_owned(),
            vulkan_version: "1.3.0".to_owned(),
            zink_egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned()),
            opengl: Availability::Available,
            opengl_renderer: "Test OpenGL".to_owned(),
            opengl_egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned()),
            ..GraphicsCapabilities::default()
        }
    }

    fn unavailable(reason: &str) -> Availability {
        Availability::Unavailable(reason.to_owned())
    }

    fn selected(requested: Renderer, vr: bool, vulkan: bool, zink: bool) -> GraphicsReport {
        select(
            requested,
            vr,
            capabilities(
                if vulkan {
                    Availability::Available
                } else {
                    unavailable("no Vulkan device")
                },
                if zink {
                    Availability::Available
                } else {
                    unavailable("Zink is missing")
                },
            ),
        )
    }

    #[test]
    fn automatic_follows_the_launch_and_vulkan_matrix() {
        let cases = [
            (true, true, true, GraphicsBackend::Zink),
            (false, true, true, GraphicsBackend::Vulkan),
            (true, true, false, GraphicsBackend::OpenGl),
            (false, true, false, GraphicsBackend::Vulkan),
            (true, false, false, GraphicsBackend::OpenGl),
            (false, false, false, GraphicsBackend::OpenGl),
            (true, false, true, GraphicsBackend::OpenGl),
            (false, false, true, GraphicsBackend::OpenGl),
        ];
        for (vr, vulkan, zink, expected) in cases {
            let report = selected(Renderer::Automatic, vr, vulkan, zink);
            assert_eq!(
                report.backend,
                Some(expected),
                "vr={vr} vulkan={vulkan} zink={zink}"
            );
        }
    }

    #[test]
    fn automatic_desktop_launches_never_select_zink() {
        let report = selected(Renderer::Automatic, false, true, true);
        assert_eq!(report.backend, Some(GraphicsBackend::Vulkan));
        assert_eq!(report.fallback, None);

        let without_vulkan = selected(Renderer::Automatic, false, false, true);
        assert_eq!(without_vulkan.backend, Some(GraphicsBackend::OpenGl));
        assert_eq!(without_vulkan.fallback.as_deref(), Some("no Vulkan device"));
    }

    #[test]
    fn vr_native_opengl_preference_is_honoured() {
        let report = select_for_vr(
            Renderer::Automatic,
            true,
            false,
            capabilities(Availability::Available, Availability::Available),
        );
        assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
        assert_eq!(report.fallback, None);
    }

    #[test]
    fn vr_launches_use_zink_only_when_vulkan_and_zink_are_available() {
        assert_eq!(
            selected(Renderer::Automatic, true, true, true).backend,
            Some(GraphicsBackend::Zink)
        );

        for zink in [false, true] {
            let report = selected(Renderer::Automatic, true, false, zink);
            assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
            assert_eq!(report.fallback.as_deref(), Some("no Vulkan device"));
        }
    }

    #[test]
    fn vr_falls_back_when_zink_cannot_start() {
        let report = selected(Renderer::Automatic, true, true, false);
        assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
        assert!(
            report
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("Zink is missing"))
        );
    }

    #[test]
    fn environment_is_added_only_for_the_selected_backend() {
        let zink = selected(Renderer::Automatic, true, true, true);
        let variables = environment(&zink, false);
        assert!(variables.contains(&(
            "MESA_LOADER_DRIVER_OVERRIDE".to_owned(),
            Some("zink".to_owned())
        )));
        assert!(variables.contains(&(
            "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
            Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned())
        )));
        assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        assert!(variables.contains(&("VK_DRIVER_FILES".to_owned(), None)));
        assert!(variables.contains(&("VK_ICD_FILENAMES".to_owned(), None)));
        assert!(variables.contains(&("LIBGL_ALWAYS_SOFTWARE".to_owned(), None)));
        assert!(variables.contains(&("EGL_PLATFORM".to_owned(), None)));

        let opengl = selected(Renderer::Automatic, false, false, false);
        let variables = environment(&opengl, false);
        assert!(variables.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
        assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        assert!(variables.contains(&(
            "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
            Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned())
        )));
        assert!(variables.contains(&("VK_DRIVER_FILES".to_owned(), Some("/dev/null".to_owned()))));
        assert!(variables.contains(&("VK_ICD_FILENAMES".to_owned(), None)));
        assert!(variables.contains(&("LIBGL_ALWAYS_SOFTWARE".to_owned(), None)));
        assert!(variables.contains(&("EGL_PLATFORM".to_owned(), None)));

        let steamvr = environment(&opengl, true);
        assert!(steamvr.contains(&("VK_DRIVER_FILES".to_owned(), None)));
        assert!(steamvr.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
        assert!(steamvr.contains(&(
            "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
            Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned())
        )));

        let vulkan = selected(Renderer::Automatic, false, true, false);
        let variables = environment(&vulkan, false);
        assert!(variables.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
        assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        assert!(variables.contains(&("__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(), None)));
        assert!(variables.contains(&("VK_DRIVER_FILES".to_owned(), None)));
    }

    #[test]
    fn missing_capabilities_do_not_force_a_renderer() {
        for vr in [false, true] {
            let report = select(Renderer::Automatic, vr, GraphicsCapabilities::default());
            assert_eq!(report.backend, None);
            assert!(
                report
                    .fallback
                    .as_deref()
                    .is_some_and(|reason| reason.contains("Vulkan is unavailable"))
            );
            assert!(report.fallback_needs_attention());
        }
    }

    #[test]
    fn missing_native_opengl_blocks_the_fallback() {
        let report = select(
            Renderer::Automatic,
            false,
            GraphicsCapabilities {
                opengl: unavailable("No native OpenGL driver"),
                ..capabilities(
                    unavailable("no Vulkan device"),
                    unavailable("Zink is missing"),
                )
            },
        );
        assert_eq!(report.backend, None);
        assert!(
            report
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("No native OpenGL driver"))
        );

        let manual = select(
            Renderer::OpenGl,
            false,
            GraphicsCapabilities {
                opengl: unavailable("No native OpenGL driver"),
                ..capabilities(Availability::Available, Availability::Available)
            },
        );
        assert_eq!(manual.backend, Some(GraphicsBackend::OpenGl));
        assert!(
            manual
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("selected manually"))
        );
        assert!(manual.fallback_is_adjustment);
        assert!(!manual.fallback_needs_attention());
    }

    #[test]
    fn switching_launch_mode_recalculates_from_the_same_capabilities() {
        let capabilities = capabilities(Availability::Available, Availability::Available);
        let vr = select(Renderer::Automatic, true, capabilities.clone());
        let desktop = select(Renderer::Automatic, false, capabilities);

        assert_eq!(vr.backend, Some(GraphicsBackend::Zink));
        assert_eq!(desktop.backend, Some(GraphicsBackend::Vulkan));
    }

    #[test]
    fn a_new_selection_clears_the_previous_mesa_overrides() {
        for report in [
            selected(Renderer::Automatic, false, true, false),
            selected(Renderer::OpenGl, false, true, true),
        ] {
            let variables = environment(&report, false);
            assert!(variables.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
            assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        }

        let zink = environment(&selected(Renderer::Automatic, true, true, true), false);
        assert!(zink.contains(&(
            "MESA_LOADER_DRIVER_OVERRIDE".to_owned(),
            Some("zink".to_owned())
        )));
        assert!(zink.contains(&("GALLIUM_DRIVER".to_owned(), None)));
    }

    #[test]
    fn logs_name_the_backend_and_fallback_reason() {
        let mut report = selected(Renderer::Automatic, true, true, false);
        report.vr_requested = true;
        report.vr_runtime = Some("WiVRn".to_owned());
        let lines = log_lines(&report).join("\n");
        assert!(lines.contains("Selected renderer: OpenGL"));
        assert!(lines.contains("Selection reason: Zink is missing"));
        assert!(lines.contains("Launch mode: VR"));
        assert!(lines.contains("Selected GPU: Test GPU"));
        assert!(lines.contains("Mesa Zink: Unavailable: Zink is missing"));
        assert!(lines.contains("OpenGL: Available"));
        assert!(lines.contains("OpenGL renderer: Test OpenGL"));
        assert!(lines.contains("OpenXR runtime: WiVRn"));
        assert!(lines.contains("VR device: Available (confirmed by OpenXR)"));
    }

    #[test]
    fn manual_choices_are_preserved_when_available() {
        let vulkan = selected(Renderer::Metal, false, true, false);
        assert_eq!(vulkan.backend, Some(GraphicsBackend::Vulkan));
        assert_eq!(vulkan.fallback, None);

        let opengl = selected(Renderer::OpenGl, false, true, true);
        assert_eq!(opengl.backend, Some(GraphicsBackend::OpenGl));

        let zink = selected(Renderer::Zink, false, true, true);
        assert_eq!(zink.backend, Some(GraphicsBackend::Zink));
    }

    #[test]
    fn manual_choices_fall_back_when_the_backend_is_missing() {
        let vulkan = selected(Renderer::Metal, false, false, false);
        assert_eq!(vulkan.backend, Some(GraphicsBackend::OpenGl));
        assert!(vulkan.fallback.is_some());

        let zink = selected(Renderer::Zink, false, true, false);
        assert_eq!(zink.backend, Some(GraphicsBackend::OpenGl));
        assert!(zink.fallback.is_some());
    }

    #[test]
    fn zink_is_never_selected_without_vulkan() {
        for requested in [Renderer::Zink, Renderer::Metal] {
            let report = select(
                requested,
                requested == Renderer::Metal,
                capabilities(unavailable("no Vulkan device"), Availability::Available),
            );
            assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
            assert!(
                report
                    .fallback
                    .as_deref()
                    .is_some_and(|reason| reason.contains("Zink needs Vulkan"))
            );
        }
    }

    #[test]
    fn studio_does_not_resolve_zink_to_missing_native_opengl() {
        let zink = select(
            Renderer::Zink,
            false,
            GraphicsCapabilities {
                opengl: unavailable("No native OpenGL driver"),
                ..capabilities(Availability::Available, Availability::Available)
            },
        );
        let studio = without_zink(zink);
        assert_eq!(studio.backend, None);
        assert!(
            studio
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("No native OpenGL driver"))
        );
        assert!(studio.fallback_needs_attention());
    }

    #[test]
    fn studio_resolves_zink_to_native_opengl() {
        let zink = selected(Renderer::Zink, false, true, true);
        let studio = without_zink(zink);
        assert_eq!(studio.backend, Some(GraphicsBackend::OpenGl));
        assert!(
            studio
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("only applied to Roblox Player"))
        );
        assert!(studio.fallback_is_adjustment);
        assert!(!studio.fallback_needs_attention());

        let vulkan = selected(Renderer::Automatic, false, true, true);
        assert_eq!(without_zink(vulkan.clone()).backend, vulkan.backend);
        assert_eq!(without_zink(vulkan).fallback, None);
    }

    #[test]
    fn vr_uses_zink_even_when_vulkan_was_chosen_manually() {
        let report = selected(Renderer::Metal, true, true, true);
        assert_eq!(report.backend, Some(GraphicsBackend::Zink));
        assert!(report.fallback.is_some());
        assert!(!report.fallback_needs_attention());

        let without_zink = selected(Renderer::Metal, true, true, false);
        assert_eq!(without_zink.backend, Some(GraphicsBackend::OpenGl));
        assert!(without_zink.fallback_needs_attention());
    }

    #[test]
    fn a_reported_vulkan_failure_becomes_the_fallback_reason() {
        let report = select(
            Renderer::Automatic,
            false,
            capabilities(
                unavailable("Vulkan instance couldn't be created: test failure"),
                unavailable("Zink needs Vulkan"),
            ),
        );
        assert_eq!(report.backend, Some(GraphicsBackend::OpenGl));
        assert!(
            report
                .fallback
                .as_deref()
                .is_some_and(|reason| reason.contains("test failure"))
        );
        assert!(!report.fallback_needs_attention());
    }
}
