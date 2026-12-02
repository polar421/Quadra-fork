use super::diagnostics::system_report::{self, Gpu};
use super::vr_runtimes::RuntimeKind;
use crate::state::{DEFAULT_VR_RENDER_SCALE, VR_RENDER_SCALE_RANGE};
use std::fs;
use std::path::PathBuf;

const EGL_VENDOR_DIRECTORIES: [&str; 2] =
    ["/usr/share/glvnd/egl_vendor.d", "/etc/glvnd/egl_vendor.d"];
const LOW_PERFORMANCE_VENDOR: &str = "Intel";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraphicsFacts {
    pub gpus: Vec<Gpu>,
    pub vulkan_drivers: Vec<String>,
    pub mesa_egl_vendor: Option<PathBuf>,
}

impl GraphicsFacts {
    pub fn has_vulkan(&self) -> bool {
        !self.vulkan_drivers.is_empty()
    }

    pub fn is_low_performance(&self) -> bool {
        self.gpus
            .iter()
            .any(|gpu| gpu.vendor == LOW_PERFORMANCE_VENDOR)
    }

    pub fn described(&self) -> String {
        if self.gpus.is_empty() {
            return "No GPU found".to_owned();
        }
        self.gpus
            .iter()
            .map(Gpu::description)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Support {
    Supported,
    NeedsSetup(String),
    Untested(String),
}

impl Support {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Supported => "Supported",
            Self::NeedsSetup(_) => "Needs setup",
            Self::Untested(_) => "Not tested",
        }
    }

    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Supported => None,
            Self::NeedsSetup(detail) | Self::Untested(detail) => Some(detail),
        }
    }

    pub fn is_supported(&self) -> bool {
        *self == Self::Supported
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendation {
    pub zink: bool,
    pub render_scale: u32,
    pub reasons: Vec<String>,
}

impl Recommendation {
    pub fn described(&self) -> String {
        let renderer = if self.zink {
            "OpenGL through zink (Vulkan)"
        } else {
            "OpenGL"
        };
        format!(
            "{renderer}, render scale {renderer_scale}%",
            renderer_scale = self.render_scale
        )
    }
}

pub fn facts() -> GraphicsFacts {
    GraphicsFacts {
        gpus: system_report::gpus(),
        vulkan_drivers: system_report::vulkan_drivers(),
        mesa_egl_vendor: mesa_egl_vendor(),
    }
}

pub fn mesa_egl_vendor() -> Option<PathBuf> {
    EGL_VENDOR_DIRECTORIES.iter().find_map(|directory| {
        let mut vendors: Vec<PathBuf> = fs::read_dir(directory)
            .ok()?
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains("mesa") && name.ends_with(".json"))
            })
            .collect();
        vendors.sort();
        vendors.into_iter().next()
    })
}

pub fn compatibility(facts: &GraphicsFacts, kind: RuntimeKind) -> Support {
    match kind {
        RuntimeKind::SteamVr if !facts.has_vulkan() => Support::NeedsSetup(
            "SteamVR needs a Vulkan driver, and none was found.".to_owned(),
        ),
        RuntimeKind::SteamVr if facts.mesa_egl_vendor.is_none() => Support::NeedsSetup(
            "SteamVR shows OpenGL through zink, which needs Mesa's EGL. Mesa wasn't found."
                .to_owned(),
        ),
        RuntimeKind::SteamVr => Support::Supported,
        RuntimeKind::Wivrn | RuntimeKind::Monado if facts.gpus.is_empty() => {
            Support::NeedsSetup("No GPU was found, so Roblox can't render for a headset.".to_owned())
        }
        RuntimeKind::Wivrn | RuntimeKind::Monado => Support::Supported,
        RuntimeKind::Other => Support::Untested(
            "Quadra doesn't know what this runtime needs, so it uses Roblox's OpenGL renderer as it is."
                .to_owned(),
        ),
    }
}

pub fn recommend(
    facts: &GraphicsFacts,
    kind: RuntimeKind,
    eye: Option<(u32, u32)>,
) -> Recommendation {
    let zink =
        kind == RuntimeKind::SteamVr && facts.has_vulkan() && facts.mesa_egl_vendor.is_some();
    let render_scale = render_scale_for(facts, eye);
    let mut reasons = vec![renderer_reason(kind, zink)];
    reasons.push(scale_reason(facts, eye, render_scale));
    Recommendation {
        zink,
        render_scale,
        reasons,
    }
}

fn renderer_reason(kind: RuntimeKind, zink: bool) -> String {
    match (kind, zink) {
        (RuntimeKind::SteamVr, true) => {
            "SteamVR composites through Vulkan, so Roblox's OpenGL goes through zink.".to_owned()
        }
        (RuntimeKind::SteamVr, false) => {
            "SteamVR shows OpenGL through zink, but Vulkan or Mesa's EGL is missing.".to_owned()
        }
        (kind, _) => format!(
            "{} takes Roblox's OpenGL frames directly, so zink isn't needed.",
            kind.label()
        ),
    }
}

fn render_scale_for(facts: &GraphicsFacts, eye: Option<(u32, u32)>) -> u32 {
    let (lowest, highest) = (*VR_RENDER_SCALE_RANGE.start(), *VR_RENDER_SCALE_RANGE.end());
    let base = match eye {
        Some((width, _)) if width >= 2400 => 60,
        Some((width, _)) if width >= 2000 => 70,
        Some((width, _)) if width >= 1600 => 80,
        Some((width, _)) if width >= 1200 => 90,
        Some(_) => 100,
        None => DEFAULT_VR_RENDER_SCALE,
    };
    let scale = if facts.is_low_performance() {
        base.saturating_sub(10)
    } else {
        base
    };
    scale.clamp(lowest, highest)
}

fn scale_reason(facts: &GraphicsFacts, eye: Option<(u32, u32)>, scale: u32) -> String {
    let measured = match eye {
        Some((width, height)) => format!(
            "The headset recommends {width}×{height} per eye, so {scale}% keeps the frame rate steady."
        ),
        None => format!(
            "No headset was measured, so the default {scale}% is used. Testing the runtime measures it."
        ),
    };
    if facts.is_low_performance() {
        format!("{measured} Intel graphics, so the scale is kept lower.")
    } else {
        measured
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(vendor: &str) -> Gpu {
        Gpu {
            vendor: vendor.to_owned(),
            device: "0x1234".to_owned(),
            driver: "amdgpu".to_owned(),
            driver_version: String::new(),
        }
    }

    fn mesa_facts(vendor: &str) -> GraphicsFacts {
        GraphicsFacts {
            gpus: vec![gpu(vendor)],
            vulkan_drivers: vec!["radeon_icd.x86_64.json".to_owned()],
            mesa_egl_vendor: Some(PathBuf::from("/usr/share/glvnd/egl_vendor.d/50_mesa.json")),
        }
    }

    #[test]
    fn steamvr_needs_vulkan_and_mesa() {
        let mut facts = mesa_facts("AMD");
        assert_eq!(
            compatibility(&facts, RuntimeKind::SteamVr),
            Support::Supported
        );

        facts.vulkan_drivers.clear();
        assert!(matches!(
            compatibility(&facts, RuntimeKind::SteamVr),
            Support::NeedsSetup(reason) if reason.contains("Vulkan")
        ));

        facts.vulkan_drivers = vec!["radeon_icd.x86_64.json".to_owned()];
        facts.mesa_egl_vendor = None;
        assert!(matches!(
            compatibility(&facts, RuntimeKind::SteamVr),
            Support::NeedsSetup(reason) if reason.contains("Mesa")
        ));
    }

    #[test]
    fn wivrn_and_monado_are_supported_on_any_gpu() {
        let facts = GraphicsFacts {
            gpus: vec![gpu("NVIDIA")],
            ..GraphicsFacts::default()
        };
        assert!(compatibility(&facts, RuntimeKind::Wivrn).is_supported());
        assert!(compatibility(&facts, RuntimeKind::Monado).is_supported());
        assert!(matches!(
            compatibility(&facts, RuntimeKind::Other),
            Support::Untested(_)
        ));
        assert!(matches!(
            compatibility(&GraphicsFacts::default(), RuntimeKind::Wivrn),
            Support::NeedsSetup(_)
        ));
    }

    #[test]
    fn steamvr_gets_zink_and_the_others_do_not() {
        let facts = mesa_facts("AMD");
        assert!(recommend(&facts, RuntimeKind::SteamVr, None).zink);
        assert!(!recommend(&facts, RuntimeKind::Wivrn, None).zink);
        assert!(!recommend(&facts, RuntimeKind::Monado, None).zink);
        assert!(!recommend(&GraphicsFacts::default(), RuntimeKind::SteamVr, None).zink);
    }

    #[test]
    fn a_denser_headset_gets_a_lower_render_scale() {
        let facts = mesa_facts("AMD");
        assert_eq!(
            recommend(&facts, RuntimeKind::Wivrn, Some((1440, 1600))).render_scale,
            90
        );
        assert_eq!(
            recommend(&facts, RuntimeKind::Wivrn, Some((2064, 2208))).render_scale,
            70
        );
        assert_eq!(
            recommend(&facts, RuntimeKind::Wivrn, Some((2880, 2720))).render_scale,
            60
        );
        assert_eq!(
            recommend(&facts, RuntimeKind::Wivrn, None).render_scale,
            DEFAULT_VR_RENDER_SCALE
        );
    }

    #[test]
    fn intel_graphics_keep_the_render_scale_low() {
        let facts = mesa_facts("Intel");

        let recommended = recommend(&facts, RuntimeKind::Wivrn, Some((1440, 1600)));

        assert_eq!(recommended.render_scale, 80);
        assert!(
            recommended
                .reasons
                .iter()
                .any(|reason| reason.contains("Intel"))
        );
    }

    #[test]
    fn explanations_mention_the_chosen_setup() {
        let facts = mesa_facts("AMD");
        let recommended = recommend(&facts, RuntimeKind::SteamVr, Some((2064, 2208)));

        assert_eq!(
            recommended.described(),
            "OpenGL through zink (Vulkan), render scale 70%"
        );
        assert_eq!(recommended.reasons.len(), 2);
    }
}
