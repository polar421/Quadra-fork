use super::fast_flag_allowlist::Allowlist;
use super::fast_flag_catalog::{self, Support};
use crate::state::{FastFlagValue, FastFlags};

pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [(&'static str, Option<FastFlagValue>)],
    pub clears: bool,
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Low detail",
        description: "The cheapest detail the current allowlist can ask for: flat textures, no \
                      antialiasing, the lowest quality level and no grass.",
        flags: &[
            (
                "DFFlagTextureQualityOverrideEnabled",
                Some(FastFlagValue::Toggle(true)),
            ),
            (
                "DFIntTextureQualityOverride",
                Some(FastFlagValue::Number(1)),
            ),
            ("FIntDebugForceMSAASamples", Some(FastFlagValue::Number(1))),
            (
                "DFIntDebugFRMQualityLevelOverride",
                Some(FastFlagValue::Number(1)),
            ),
            ("FIntFRMMaxGrassDistance", Some(FastFlagValue::Number(0))),
            ("FIntFRMMinGrassDistance", Some(FastFlagValue::Number(0))),
            (
                "DFIntCSGLevelOfDetailSwitchingDistance",
                Some(FastFlagValue::Number(30)),
            ),
        ],
        clears: false,
    },
    Preset {
        name: "Maximum Performance",
        description: "Every performance flag switched on. Roblox has dropped most of them from \
                      the allowlist, so check the status list before expecting a change.",
        flags: &[
            ("FFlagDebugDisablePostFx", Some(FastFlagValue::Toggle(true))),
            (
                "FFlagDebugDisableClusterCulling",
                Some(FastFlagValue::Toggle(true)),
            ),
            (
                "FFlagDebugGraphicsDisableComputeShaders",
                Some(FastFlagValue::Toggle(true)),
            ),
            (
                "FFlagTaskSchedulerLimitFrequency",
                Some(FastFlagValue::Toggle(false)),
            ),
            (
                "DFIntTaskSchedulerTargetFps",
                Some(FastFlagValue::Number(999)),
            ),
            (
                "FIntRenderMaxDrawCallsPerFrame",
                Some(FastFlagValue::Number(500)),
            ),
            ("DFIntGCJobFrequencyMs", Some(FastFlagValue::Number(250))),
            ("DFIntPhysicsStepsPerFrame", Some(FastFlagValue::Number(1))),
            (
                "FFlagLuaAppEnableLowMemoryMode",
                Some(FastFlagValue::Toggle(true)),
            ),
            ("FFlagDisableShadows", Some(FastFlagValue::Toggle(true))),
            ("FFlagDisableBloom", Some(FastFlagValue::Toggle(true))),
            (
                "FFlagDisableDepthOfField",
                Some(FastFlagValue::Toggle(true)),
            ),
            ("DFIntConnectionMTUSize", Some(FastFlagValue::Number(1400))),
            (
                "FFlagEnableReducedLatency",
                Some(FastFlagValue::Toggle(true)),
            ),
        ],
        clears: false,
    },
    Preset {
        name: "Balanced",
        description: "Moderate performance flags with acceptable visuals.",
        flags: &[
            ("FFlagDebugDisablePostFx", Some(FastFlagValue::Toggle(true))),
            (
                "FFlagTaskSchedulerLimitFrequency",
                Some(FastFlagValue::Toggle(false)),
            ),
            (
                "DFIntTaskSchedulerTargetFps",
                Some(FastFlagValue::Number(144)),
            ),
            ("DFIntGCJobFrequencyMs", Some(FastFlagValue::Number(250))),
            ("DFIntPhysicsStepsPerFrame", Some(FastFlagValue::Number(1))),
            (
                "FFlagEnableReducedLatency",
                Some(FastFlagValue::Toggle(true)),
            ),
        ],
        clears: false,
    },
    Preset {
        name: "Low Latency / Anti-Stutter",
        description: "Aims at steadier frames and quicker input rather than raw FPS.",
        flags: &[
            ("FFlagDebugDisablePostFx", Some(FastFlagValue::Toggle(true))),
            (
                "FFlagTaskSchedulerLimitFrequency",
                Some(FastFlagValue::Toggle(false)),
            ),
            (
                "DFIntTaskSchedulerTargetFps",
                Some(FastFlagValue::Number(144)),
            ),
            ("DFIntGCJobFrequencyMs", Some(FastFlagValue::Number(250))),
            ("DFIntPhysicsStepsPerFrame", Some(FastFlagValue::Number(1))),
            (
                "FFlagEnableReducedLatency",
                Some(FastFlagValue::Toggle(true)),
            ),
            ("DFIntConnectionMTUSize", Some(FastFlagValue::Number(1400))),
        ],
        clears: false,
    },
    Preset {
        name: "Reset to Defaults",
        description: "Removes every FastFlag Quadra writes, so Roblox uses its own defaults.",
        flags: &[],
        clears: true,
    },
];

pub fn apply(preset: &Preset, current: &FastFlags, allowlist: Option<&Allowlist>) -> FastFlags {
    if preset.clears {
        return FastFlags::default();
    }
    preset
        .flags
        .iter()
        .filter(|(name, _)| fast_flag_catalog::support_of(name, allowlist).is_functional())
        .fold(current.clone(), |flags, (name, value)| {
            flags.with(name, value.clone())
        })
}

pub fn is_applied(preset: &Preset, flags: &FastFlags) -> bool {
    if preset.clears {
        return flags.0.is_empty();
    }
    preset
        .flags
        .iter()
        .all(|(name, value)| flags.get(name) == *value)
}

pub fn honoured_count(preset: &Preset, allowlist: Option<&Allowlist>) -> usize {
    preset
        .flags
        .iter()
        .filter(|(name, _)| fast_flag_catalog::support_of(name, allowlist).is_functional())
        .count()
}

pub fn ignored_names(preset: &Preset, allowlist: Option<&Allowlist>) -> Vec<&'static str> {
    preset
        .flags
        .iter()
        .filter(|(name, _)| {
            matches!(
                fast_flag_catalog::support_of(name, allowlist),
                Support::Ignored | Support::Deprecated(_)
            )
        })
        .map(|(name, _)| *name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowlist(names: &[&str]) -> Allowlist {
        Allowlist {
            allowed: names.iter().map(|name| (*name).to_owned()).collect(),
            dropped: Default::default(),
            checked_at: 1,
        }
    }

    #[test]
    fn every_preset_flag_is_in_the_catalog_with_a_matching_value() {
        for preset in PRESETS.iter().filter(|preset| !preset.clears) {
            for (name, value) in preset.flags {
                assert!(
                    fast_flag_catalog::contains(name),
                    "{} is not in the catalog",
                    name
                );
                if let Some(value) = value {
                    assert_eq!(
                        fast_flag_catalog::validate_value(name, value),
                        None,
                        "{name} has a value the catalog rejects"
                    );
                }
            }
        }
    }

    #[test]
    fn applies_only_the_flags_the_client_still_honours() {
        let preset = &PRESETS[1];
        let allowlist = allowlist(&["FFlagDisableShadows", "FFlagDisableBloom"]);
        let flags = apply(preset, &FastFlags::default(), Some(&allowlist));

        assert_eq!(
            flags.get("FFlagDisableShadows"),
            Some(FastFlagValue::Toggle(true))
        );
        assert_eq!(flags.get("FFlagDebugDisablePostFx"), None);
        assert_eq!(honoured_count(preset, Some(&allowlist)), 2);
        assert!(ignored_names(preset, Some(&allowlist)).len() > 10);
    }

    #[test]
    fn without_an_allowlist_every_flag_is_applied() {
        let preset = &PRESETS[1];
        let flags = apply(preset, &FastFlags::default(), None);

        assert_eq!(flags.0.len(), preset.flags.len());
    }

    #[test]
    fn resetting_clears_every_flag() {
        let flags =
            FastFlags::default().with("FFlagDebugSkyGray", Some(FastFlagValue::Toggle(true)));
        let preset = PRESETS.iter().find(|preset| preset.clears).unwrap();

        assert!(apply(preset, &flags, None).0.is_empty());
        assert!(is_applied(preset, &FastFlags::default()));
    }

    #[test]
    fn a_preset_counts_as_applied_only_when_every_flag_matches() {
        let preset = &PRESETS[1];
        let partial =
            FastFlags::default().with("FFlagDisableShadows", Some(FastFlagValue::Toggle(true)));

        assert!(!is_applied(preset, &partial));
    }
}
