use super::vr_runtimes::RuntimeKind;
use crate::state::VR_RENDER_SCALE_RANGE;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VrProfile {
    pub runtime: RuntimeKind,
    pub render_scale: u32,
    pub mirror: bool,
    pub zink: bool,
}

impl VrProfile {
    pub fn new(runtime: RuntimeKind, render_scale: u32, mirror: bool, zink: bool) -> Self {
        Self {
            runtime,
            render_scale: render_scale
                .clamp(*VR_RENDER_SCALE_RANGE.start(), *VR_RENDER_SCALE_RANGE.end()),
            mirror,
            zink,
        }
    }

    pub fn name(&self) -> &'static str {
        self.runtime.label()
    }

    pub fn described(&self) -> String {
        let renderer = if self.zink { "zink" } else { "native OpenGL" };
        let shown = if self.mirror {
            "mirrored in the window"
        } else {
            "headset only"
        };
        format!("render scale {}%, {renderer}, {shown}", self.render_scale)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VrProfiles {
    profiles: Vec<VrProfile>,
}

impl VrProfiles {
    pub fn of(&self, runtime: RuntimeKind) -> Option<&VrProfile> {
        self.profiles
            .iter()
            .find(|profile| profile.runtime == runtime)
    }

    pub fn set(&mut self, profile: VrProfile) {
        match self
            .profiles
            .iter_mut()
            .find(|existing| existing.runtime == profile.runtime)
        {
            Some(existing) => *existing = profile,
            None => self.profiles.push(profile),
        }
    }

    pub fn remove(&mut self, runtime: RuntimeKind) -> bool {
        let before = self.profiles.len();
        self.profiles.retain(|profile| profile.runtime != runtime);
        self.profiles.len() != before
    }

    pub fn iter(&self) -> impl Iterator<Item = &VrProfile> {
        self.profiles.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }

    pub fn len(&self) -> usize {
        self.profiles.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(runtime: RuntimeKind, render_scale: u32) -> VrProfile {
        VrProfile::new(runtime, render_scale, true, false)
    }

    #[test]
    fn keeps_one_profile_per_runtime() {
        let mut profiles = VrProfiles::default();
        profiles.set(profile(RuntimeKind::SteamVr, 70));
        profiles.set(profile(RuntimeKind::Wivrn, 90));
        profiles.set(VrProfile::new(RuntimeKind::SteamVr, 60, false, true));

        assert_eq!(profiles.len(), 2);
        assert_eq!(
            profiles.of(RuntimeKind::SteamVr),
            Some(&VrProfile::new(RuntimeKind::SteamVr, 60, false, true))
        );
        assert_eq!(
            profiles.of(RuntimeKind::SteamVr).map(VrProfile::described),
            Some("render scale 60%, zink, headset only".to_owned())
        );
    }

    #[test]
    fn removes_only_the_profile_that_was_asked_for() {
        let mut profiles = VrProfiles::default();
        profiles.set(profile(RuntimeKind::SteamVr, 70));
        profiles.set(profile(RuntimeKind::Monado, 90));

        assert!(profiles.remove(RuntimeKind::SteamVr));
        assert!(!profiles.remove(RuntimeKind::SteamVr));
        assert!(profiles.of(RuntimeKind::SteamVr).is_none());
        assert_eq!(profiles.len(), 1);
    }

    #[test]
    fn keeps_render_scales_inside_the_supported_range() {
        let too_low = VrProfile::new(RuntimeKind::Wivrn, 1, true, false);
        let too_high = VrProfile::new(RuntimeKind::Wivrn, 900, true, false);

        assert_eq!(*VR_RENDER_SCALE_RANGE.start(), too_low.render_scale);
        assert_eq!(*VR_RENDER_SCALE_RANGE.end(), too_high.render_scale);
    }

    #[test]
    fn saves_and_loads_as_a_list_of_profiles() {
        let mut profiles = VrProfiles::default();
        profiles.set(profile(RuntimeKind::Wivrn, 85));
        profiles.set(VrProfile::new(RuntimeKind::SteamVr, 60, false, true));

        let saved = toml::to_string(&profiles).unwrap();
        let loaded = toml::from_str::<VrProfiles>(&saved).unwrap();

        assert_eq!(loaded, profiles);
        assert!(saved.contains("runtime = \"wivrn\""));
    }
}
