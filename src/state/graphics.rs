use super::rosemary_options::Renderer;
use gtk::glib;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsBackend {
    Vulkan,
    OpenGl,
    Zink,
}

impl GraphicsBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vulkan => "Vulkan",
            Self::OpenGl => "OpenGL",
            Self::Zink => "OpenGL via Zink",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Availability {
    #[default]
    Unknown,
    Available,
    Unavailable(String),
}

impl Availability {
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Available)
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Unavailable(reason) => Some(reason),
            Self::Unknown | Self::Available => None,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Self::Unknown => "Not checked".to_owned(),
            Self::Available => "Available".to_owned(),
            Self::Unavailable(reason) => format!("Unavailable: {reason}"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraGraphicsCapabilities")]
pub struct GraphicsCapabilities {
    pub vulkan: Availability,
    pub vulkan_device: String,
    pub vulkan_version: String,
    pub vulkan_driver: String,
    pub vulkan_note: String,
    pub zink: Availability,
    pub zink_renderer: String,
    pub zink_version: String,
    pub zink_egl_vendor: Option<String>,
    pub opengl: Availability,
    pub opengl_renderer: String,
    pub opengl_version: String,
    pub opengl_egl_vendor: Option<String>,
}

impl GraphicsCapabilities {
    pub fn vulkan_available(&self) -> bool {
        self.vulkan.is_available()
    }

    pub fn zink_available(&self) -> bool {
        self.zink.is_available()
    }

    pub fn opengl_available(&self) -> bool {
        self.opengl.is_available()
    }

    pub fn renderer_options(&self, current: Renderer) -> Vec<Renderer> {
        let unknown = self.vulkan == Availability::Unknown
            || self.opengl == Availability::Unknown
            || self.zink == Availability::Unknown;
        let mut options = vec![Renderer::Automatic];
        if unknown || self.vulkan_available() || current == Renderer::Metal {
            options.push(Renderer::Metal);
        }
        if unknown || self.opengl_available() || current == Renderer::OpenGl {
            options.push(Renderer::OpenGl);
        }
        if unknown || self.zink_available() || current == Renderer::Zink {
            options.push(Renderer::Zink);
        }
        options
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraGraphicsReport")]
pub struct GraphicsReport {
    pub requested: Renderer,
    pub vr_active: bool,
    pub vr_requested: bool,
    pub vr_runtime: Option<String>,
    pub vr_error: Option<String>,
    pub backend: Option<GraphicsBackend>,
    pub fallback: Option<String>,
    pub fallback_is_adjustment: bool,
    pub capabilities: GraphicsCapabilities,
}

impl GraphicsReport {
    pub fn backend_label(&self) -> &'static str {
        self.backend
            .map_or("Not selected yet", GraphicsBackend::label)
    }

    pub fn summary(&self) -> String {
        let backend = self
            .backend
            .map_or("Not selected yet", GraphicsBackend::label);
        match &self.fallback {
            Some(reason) => format!("{backend} (fallback: {reason})"),
            None => backend.to_owned(),
        }
    }

    pub fn launch_mode_label(&self) -> &'static str {
        if self.vr_active { "VR" } else { "Desktop" }
    }

    pub fn vr_status_label(&self) -> String {
        if let Some(error) = &self.vr_error {
            return format!("VR request failed: {error}");
        }
        if self.vr_active {
            return self
                .vr_runtime
                .as_deref()
                .map_or("VR ready".to_owned(), |runtime| {
                    format!("VR ready on {runtime}")
                });
        }
        if self.vr_requested {
            "VR was requested but not started".to_owned()
        } else {
            "Desktop launch".to_owned()
        }
    }

    pub fn reason(&self) -> String {
        if let Some(reason) = &self.fallback {
            return reason.clone();
        }
        match (self.requested, self.vr_active, self.backend) {
            (Renderer::Automatic, true, Some(GraphicsBackend::Zink)) => {
                "VR launch; Vulkan and Mesa Zink are usable, so Roblox uses OpenGL through Zink."
                    .to_owned()
            }
            (Renderer::Automatic, true, Some(GraphicsBackend::OpenGl)) => {
                "VR launch; native OpenGL is the remaining usable OpenGL path.".to_owned()
            }
            (Renderer::Automatic, false, Some(GraphicsBackend::Vulkan)) => {
                "Desktop launch; usable Vulkan is preferred for native rendering.".to_owned()
            }
            (Renderer::Automatic, false, Some(GraphicsBackend::OpenGl)) => {
                "Desktop launch; Vulkan is unavailable, so native OpenGL is used.".to_owned()
            }
            (_, _, Some(GraphicsBackend::Vulkan)) => {
                "Vulkan was selected manually and is usable.".to_owned()
            }
            (_, _, Some(GraphicsBackend::OpenGl)) => {
                "Native OpenGL was selected manually.".to_owned()
            }
            (_, _, Some(GraphicsBackend::Zink)) => {
                "OpenGL via Zink was selected manually and is usable.".to_owned()
            }
            (_, _, None) => "No renderer has been selected yet.".to_owned(),
        }
    }

    pub fn fallback_needs_attention(&self) -> bool {
        self.fallback.is_some()
            && (self.backend.is_none()
                || (!self.fallback_is_adjustment
                    && matches!(self.requested, Renderer::Metal | Renderer::Zink)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capabilities(vulkan: bool, zink: bool) -> GraphicsCapabilities {
        GraphicsCapabilities {
            vulkan: if vulkan {
                Availability::Available
            } else {
                Availability::Unavailable("No Vulkan device".to_owned())
            },
            zink: if zink {
                Availability::Available
            } else {
                Availability::Unavailable("Zink is missing".to_owned())
            },
            opengl: Availability::Available,
            opengl_egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned()),
            ..GraphicsCapabilities::default()
        }
    }

    fn report(requested: Renderer, vr_active: bool, fallback: Option<&str>) -> GraphicsReport {
        GraphicsReport {
            requested,
            vr_active,
            vr_requested: vr_active,
            backend: Some(GraphicsBackend::OpenGl),
            fallback: fallback.map(str::to_owned),
            fallback_is_adjustment: false,
            capabilities: GraphicsCapabilities::default(),
            ..GraphicsReport::default()
        }
    }

    #[test]
    fn status_names_the_reason() {
        assert_eq!(Availability::Unknown.status(), "Not checked");
        assert_eq!(Availability::Available.status(), "Available");
        assert_eq!(
            Availability::Unavailable("no device".to_owned()).status(),
            "Unavailable: no device"
        );
    }

    #[test]
    fn renderer_options_only_offer_backends_that_exist() {
        let both = capabilities(true, true);
        assert_eq!(
            both.renderer_options(Renderer::Automatic),
            [
                Renderer::Automatic,
                Renderer::Metal,
                Renderer::OpenGl,
                Renderer::Zink
            ]
        );

        let no_vulkan = capabilities(false, false);
        assert_eq!(
            no_vulkan.renderer_options(Renderer::Automatic),
            [Renderer::Automatic, Renderer::OpenGl]
        );

        assert_eq!(
            no_vulkan.renderer_options(Renderer::Metal),
            [Renderer::Automatic, Renderer::Metal, Renderer::OpenGl]
        );
        assert_eq!(
            no_vulkan.renderer_options(Renderer::Zink),
            [Renderer::Automatic, Renderer::OpenGl, Renderer::Zink]
        );

        let no_opengl = GraphicsCapabilities {
            opengl: Availability::Unavailable("No OpenGL".to_owned()),
            ..capabilities(false, false)
        };
        assert_eq!(
            no_opengl.renderer_options(Renderer::Automatic),
            [Renderer::Automatic]
        );
        assert_eq!(
            no_opengl.renderer_options(Renderer::OpenGl),
            [Renderer::Automatic, Renderer::OpenGl]
        );
    }

    #[test]
    fn detection_that_has_not_finished_keeps_every_renderer_selectable() {
        assert_eq!(
            GraphicsCapabilities::default().renderer_options(Renderer::Automatic),
            [
                Renderer::Automatic,
                Renderer::Metal,
                Renderer::OpenGl,
                Renderer::Zink
            ]
        );
    }

    #[test]
    fn the_reason_names_the_automatic_launch_path() {
        let vr = GraphicsReport {
            requested: Renderer::Automatic,
            vr_active: true,
            backend: Some(GraphicsBackend::Zink),
            ..GraphicsReport::default()
        };
        assert_eq!(vr.launch_mode_label(), "VR");
        assert!(vr.reason().contains("VR launch"));

        let desktop = GraphicsReport {
            requested: Renderer::Automatic,
            vr_active: false,
            backend: Some(GraphicsBackend::Vulkan),
            ..GraphicsReport::default()
        };
        assert_eq!(desktop.launch_mode_label(), "Desktop");
        assert!(desktop.reason().contains("Desktop launch"));

        let fallback = GraphicsReport {
            requested: Renderer::Automatic,
            vr_active: true,
            backend: Some(GraphicsBackend::OpenGl),
            fallback: Some("Zink is missing".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(fallback.reason(), "Zink is missing");

        assert_eq!(
            GraphicsReport::default().reason(),
            "No renderer has been selected yet."
        );
    }

    #[test]
    fn vr_status_reports_the_runtime_or_the_preparation_error() {
        assert_eq!(
            GraphicsReport::default().vr_status_label(),
            "Desktop launch"
        );

        let ready = GraphicsReport {
            vr_requested: true,
            vr_active: true,
            vr_runtime: Some("WiVRn".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(ready.vr_status_label(), "VR ready on WiVRn");

        let requested = GraphicsReport {
            vr_requested: true,
            ..GraphicsReport::default()
        };
        assert_eq!(
            requested.vr_status_label(),
            "VR was requested but not started"
        );

        let failed = GraphicsReport {
            vr_requested: true,
            vr_error: Some("No VR headset is connected".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(
            failed.vr_status_label(),
            "VR request failed: No VR headset is connected"
        );
    }

    #[test]
    fn only_failed_manual_choices_need_a_dialog() {
        assert!(!report(Renderer::Automatic, false, Some("no Vulkan")).fallback_needs_attention());
        assert!(!report(Renderer::OpenGl, false, None).fallback_needs_attention());
        assert!(report(Renderer::Metal, false, Some("no Vulkan")).fallback_needs_attention());
        assert!(report(Renderer::Zink, false, Some("no Zink")).fallback_needs_attention());

        let vr_adjustment = GraphicsReport {
            fallback_is_adjustment: true,
            ..report(
                Renderer::Metal,
                true,
                Some("VR needs OpenGL, so OpenGL via Zink was used instead of Vulkan."),
            )
        };
        assert!(!vr_adjustment.fallback_needs_attention());

        let vr_no_zink = report(
            Renderer::Metal,
            true,
            Some("VR needs OpenGL, and Zink is unavailable: no Zink"),
        );
        assert!(vr_no_zink.fallback_needs_attention());
    }
}
