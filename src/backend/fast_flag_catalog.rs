use super::fast_flag_allowlist::Allowlist;
use crate::state::FastFlagValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Performance,
    Rendering,
    Geometry,
    Network,
    Interface,
    Debug,
}

impl Category {
    pub const ALL: [Self; 6] = [
        Self::Performance,
        Self::Rendering,
        Self::Geometry,
        Self::Network,
        Self::Interface,
        Self::Debug,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::Rendering => "Rendering",
            Self::Geometry => "Geometry",
            Self::Network => "Network",
            Self::Interface => "Interface",
            Self::Debug => "Debug",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Performance => {
                "Frame rate and CPU cost. Roblox takes most of these off the allowlist between \
                 versions, so check their status before relying on them."
            }
            Self::Rendering => "How the scene is drawn: textures, antialiasing and quality levels.",
            Self::Geometry => "When parts switch to simpler models as they get further away.",
            Self::Network => "Packet size and latency trade-offs.",
            Self::Interface => "Window and display behaviour.",
            Self::Debug => "Debug switches that change what the client draws.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Toggle,
    Number,
    Text,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Toggle => "On or off",
            Self::Number => "Whole number",
            Self::Text => "Text",
        }
    }

    pub fn of(value: &FastFlagValue) -> Self {
        match value {
            FastFlagValue::Toggle(_) => Self::Toggle,
            FastFlagValue::Number(_) => Self::Number,
            FastFlagValue::Text(_) => Self::Text,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultValue {
    Toggle(bool),
    Number(i64),
}

impl DefaultValue {
    pub fn value(self) -> FastFlagValue {
        match self {
            Self::Toggle(toggle) => FastFlagValue::Toggle(toggle),
            Self::Number(number) => FastFlagValue::Number(number),
        }
    }

    pub fn described(self) -> String {
        self.value().as_text()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    Supported,
    Deprecated(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct Flag {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub kind: Kind,
    pub default: DefaultValue,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub lifecycle: Lifecycle,
}

const fn toggle(
    name: &'static str,
    title: &'static str,
    description: &'static str,
    category: Category,
    default: bool,
) -> Flag {
    Flag {
        name,
        title,
        description,
        category,
        kind: Kind::Toggle,
        default: DefaultValue::Toggle(default),
        lowest: None,
        highest: None,
        lifecycle: Lifecycle::Supported,
    }
}

const fn number(
    name: &'static str,
    title: &'static str,
    description: &'static str,
    category: Category,
    default: i64,
    lowest: i64,
    highest: i64,
) -> Flag {
    Flag {
        name,
        title,
        description,
        category,
        kind: Kind::Number,
        default: DefaultValue::Number(default),
        lowest: Some(lowest),
        highest: Some(highest),
        lifecycle: Lifecycle::Supported,
    }
}

const fn any_number(
    name: &'static str,
    title: &'static str,
    description: &'static str,
    category: Category,
    default: i64,
) -> Flag {
    Flag {
        name,
        title,
        description,
        category,
        kind: Kind::Number,
        default: DefaultValue::Number(default),
        lowest: None,
        highest: None,
        lifecycle: Lifecycle::Supported,
    }
}

const fn deprecated(mut flag: Flag, reason: &'static str) -> Flag {
    flag.lifecycle = Lifecycle::Deprecated(reason);
    flag
}

pub const CATALOG: &[Flag] = &[
    deprecated(
        toggle(
            "FFlagDisablePostFx",
            "Turn off post effects (legacy)",
            "The older switch for post-processing. Roblox's newer name for it is \
             FFlagDebugDisablePostFx, so this one is only worth keeping if you copied it from an \
             old configuration.",
            Category::Performance,
            false,
        ),
        "Roblox replaced this with FFlagDebugDisablePostFx.",
    ),
    deprecated(
        toggle(
            "FFlagDisableGlobalShadows",
            "Turn off global shadows (legacy)",
            "An older name for turning off every shadow. Roblox's newer name for it is \
             FFlagDisableShadows.",
            Category::Performance,
            false,
        ),
        "Roblox replaced this with FFlagDisableShadows.",
    ),
    toggle(
        "FFlagDebugDisablePostFx",
        "Turn off post effects",
        "Skips the bloom, blur and colour work drawn after the 3D scene, which is a real GPU \
         saving wherever the client still accepts the flag.",
        Category::Performance,
        false,
    ),
    toggle(
        "FFlagDebugDisableClusterCulling",
        "Turn off cluster culling",
        "Stops Roblox from merging nearby geometry into bigger chunks. More objects are drawn, so \
         this usually costs frames rather than saving them.",
        Category::Performance,
        false,
    ),
    toggle(
        "FFlagDebugGraphicsDisableComputeShaders",
        "Turn off compute shaders",
        "Skips compute passes such as lighting and culling updates. It can help old GPUs, but \
         lighting may look wrong or the client may crash.",
        Category::Performance,
        false,
    ),
    toggle(
        "FFlagTaskSchedulerLimitFrequency",
        "Cap the task scheduler",
        "Holds scheduler wake-ups at 60 Hz instead of following a high-refresh display, which \
         lowers CPU use but also caps the frame rate.",
        Category::Performance,
        true,
    ),
    number(
        "DFIntTaskSchedulerTargetFps",
        "Target frame rate",
        "The frame rate the scheduler aims for. 999 removes the cap; leaving it empty keeps \
         Roblox's own default.",
        Category::Performance,
        60,
        1,
        999,
    ),
    number(
        "FIntRenderMaxDrawCallsPerFrame",
        "Maximum draw calls",
        "Upper limit on draw calls per frame. Lower numbers raise FPS by drawing less of the \
         scene; 0 keeps Roblox's default.",
        Category::Performance,
        0,
        0,
        100_000,
    ),
    any_number(
        "FFlagRenderFontResolution",
        "Font resolution",
        "How sharply text is rasterised. 1 is the cheapest; leaving it empty keeps Roblox's \
         default.",
        Category::Performance,
        1,
    ),
    number(
        "DFIntGCJobFrequencyMs",
        "Garbage collection interval",
        "Milliseconds between garbage collection jobs. Higher values mean fewer pauses but more \
         memory held; 250 ms is a common middle ground.",
        Category::Performance,
        250,
        0,
        10_000,
    ),
    number(
        "DFIntPhysicsStepsPerFrame",
        "Physics steps per frame",
        "How many physics steps run each frame. 1 spends less CPU and leans on interpolation; 0 \
         keeps Roblox's default.",
        Category::Performance,
        1,
        0,
        16,
    ),
    toggle(
        "FFlagLuaAppEnableLowMemoryMode",
        "Low memory mode",
        "Asks the app shell to hold less in memory, at the cost of menu visuals.",
        Category::Performance,
        false,
    ),
    toggle(
        "FFlagDisableShadows",
        "Turn off shadows",
        "Stops dynamic shadows from being drawn at all.",
        Category::Performance,
        false,
    ),
    toggle(
        "FFlagDisableBloom",
        "Turn off bloom",
        "Removes the glow drawn around bright objects.",
        Category::Performance,
        false,
    ),
    toggle(
        "FFlagDisableDepthOfField",
        "Turn off depth of field",
        "Removes the blur applied to things far from the camera's focus.",
        Category::Performance,
        false,
    ),
    toggle(
        "DFFlagTextureQualityOverrideEnabled",
        "Override texture quality",
        "Turns on DFIntTextureQualityOverride. Roblox only reads the level below while this is on.",
        Category::Rendering,
        false,
    ),
    number(
        "DFIntTextureQualityOverride",
        "Texture quality",
        "The texture level used while the override is on. 1 is the flattest and 10 the sharpest.",
        Category::Rendering,
        1,
        1,
        10,
    ),
    number(
        "FIntDebugForceMSAASamples",
        "Antialiasing samples",
        "Forces the MSAA sample count. 1 turns antialiasing off, 4 is the usual high setting, and \
         leaving it empty keeps Roblox's default.",
        Category::Rendering,
        1,
        0,
        8,
    ),
    number(
        "DFIntDebugFRMQualityLevelOverride",
        "Force graphics quality",
        "Pins the quality level the client renders at. 1 is the lowest and 21 the highest; \
         leaving it empty keeps Roblox's default.",
        Category::Rendering,
        1,
        1,
        21,
    ),
    deprecated(
        toggle(
            "FFlagDebugGraphicsPreferOpenGL",
            "Prefer OpenGL",
            "Only chooses the renderer on macOS. On Linux, Quadra's own Renderer setting decides \
             between OpenGL and Vulkan.",
            Category::Rendering,
            false,
        ),
        "Only affects macOS. Quadra's Renderer setting controls this on Linux.",
    ),
    deprecated(
        toggle(
            "FFlagDebugGraphicsPreferVulkan",
            "Prefer Vulkan",
            "Only chooses the renderer on macOS. On Linux, Quadra's own Renderer setting decides \
             between OpenGL and Vulkan.",
            Category::Rendering,
            false,
        ),
        "Only affects macOS. Quadra's Renderer setting controls this on Linux.",
    ),
    any_number(
        "FIntFRMMaxGrassDistance",
        "Maximum grass distance",
        "How far from the camera grass is still drawn. 0 turns the grass layer off.",
        Category::Rendering,
        0,
    ),
    any_number(
        "FIntFRMMinGrassDistance",
        "Minimum grass distance",
        "How far from the camera grass starts to fade in.",
        Category::Rendering,
        0,
    ),
    number(
        "FIntGrassMovementReducedMotionFactor",
        "Grass movement with reduced motion",
        "How much grass swaying is left when reduced motion is on. 0 stops it completely.",
        Category::Rendering,
        0,
        0,
        100,
    ),
    any_number(
        "DFIntCSGLevelOfDetailSwitchingDistance",
        "Level of detail distance",
        "Distance at which CSG parts switch to a simpler model.",
        Category::Geometry,
        0,
    ),
    any_number(
        "DFIntCSGLevelOfDetailSwitchingDistanceL12",
        "Level 1 to 2 distance",
        "Distance at which CSG parts drop from detail level 1 to 2.",
        Category::Geometry,
        0,
    ),
    any_number(
        "DFIntCSGLevelOfDetailSwitchingDistanceL23",
        "Level 2 to 3 distance",
        "Distance at which CSG parts drop from detail level 2 to 3.",
        Category::Geometry,
        0,
    ),
    any_number(
        "DFIntCSGLevelOfDetailSwitchingDistanceL34",
        "Level 3 to 4 distance",
        "Distance at which CSG parts drop from detail level 3 to 4.",
        Category::Geometry,
        0,
    ),
    number(
        "DFIntConnectionMTUSize",
        "Packet size",
        "Size of packets sent to Roblox servers. 1400 avoids fragmentation over VPNs and tunnels; \
         leaving it empty keeps Roblox's default.",
        Category::Network,
        1400,
        576,
        1500,
    ),
    toggle(
        "FFlagEnableReducedLatency",
        "Favour low latency",
        "Asks Roblox to prioritise latency over throughput when queueing network traffic.",
        Category::Network,
        false,
    ),
    toggle(
        "FFlagHandleAltEnterFullscreenManually",
        "Handle Alt+Enter myself",
        "Lets the client switch to fullscreen on Alt+Enter instead of leaving it to the window \
         manager, which keeps focus and refresh rate under Roblox's control.",
        Category::Interface,
        false,
    ),
    toggle(
        "DFFlagDisableDPIScale",
        "Ignore display scaling",
        "Draws Roblox at the monitor's native pixels instead of following the desktop's scale \
         factor, which makes text small on high-DPI screens.",
        Category::Interface,
        false,
    ),
    toggle(
        "FFlagDebugSkyGray",
        "Grey sky",
        "Draws a flat grey sky instead of the skybox, which makes surface lighting easier to judge.",
        Category::Debug,
        false,
    ),
    toggle(
        "DFFlagDebugPauseVoxelizer",
        "Pause the voxelizer",
        "Freezes voxelisation of the world. A debugging aid, so expect broken collision.",
        Category::Debug,
        false,
    ),
];

pub fn flag(name: &str) -> Option<&'static Flag> {
    CATALOG
        .iter()
        .find(|flag| flag.name.eq_ignore_ascii_case(name))
}

pub fn contains(name: &str) -> bool {
    flag(name).is_some()
}

pub fn in_category(category: Category) -> impl Iterator<Item = &'static Flag> {
    CATALOG.iter().filter(move |flag| flag.category == category)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    EmptyName,
    BadName,
    OutOfRange { lowest: i64, highest: i64 },
    WrongKind { expects: Kind },
    TypeFromName { expects: Kind },
}

impl Problem {
    pub fn described(&self) -> String {
        match self {
            Self::EmptyName => "Give the flag a name before setting a value.".to_owned(),
            Self::BadName => {
                "FastFlag names are letters, digits and underscores, like DFIntTaskSchedulerTargetFps."
                    .to_owned()
            }
            Self::OutOfRange { lowest, highest } => {
                format!("Use a number from {lowest} to {highest}.")
            }
            Self::WrongKind { expects } => format!("This flag takes {}.", expects.label()),
            Self::TypeFromName { expects } => format!(
                "The name says this flag is {}, so Roblox will not read another type.",
                expects.label()
            ),
        }
    }
}

pub fn validate_name(name: &str) -> Option<Problem> {
    let name = name.trim();
    if name.is_empty() {
        return Some(Problem::EmptyName);
    }
    let looks_right = name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '_');
    (!looks_right).then_some(Problem::BadName)
}

pub fn validate_value(name: &str, value: &FastFlagValue) -> Option<Problem> {
    if let Some(flag) = flag(name) {
        if flag.kind != Kind::of(value) {
            return Some(Problem::WrongKind { expects: flag.kind });
        }
        if let (FastFlagValue::Number(number), Some(lowest), Some(highest)) =
            (value, flag.lowest, flag.highest)
            && (*number < lowest || *number > highest)
        {
            return Some(Problem::OutOfRange { lowest, highest });
        }
        return None;
    }

    let expects = expected_kind_from_name(name)?;
    (expects != Kind::of(value)).then_some(Problem::TypeFromName { expects })
}

pub fn expected_kind_from_name(name: &str) -> Option<Kind> {
    let prefixes = [
        ("DFString", Kind::Text),
        ("DFInt", Kind::Number),
        ("DFFlag", Kind::Toggle),
        ("FString", Kind::Text),
        ("FInt", Kind::Number),
        ("FFlag", Kind::Toggle),
    ];
    prefixes
        .iter()
        .find(|(prefix, _)| name.starts_with(prefix))
        .map(|(_, kind)| *kind)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Allowed,
    Ignored,
    Deprecated(&'static str),
    Unchecked,
}

impl Support {
    pub fn label(self) -> &'static str {
        match self {
            Self::Allowed => "Allowed",
            Self::Ignored => "Ignored",
            Self::Deprecated(_) => "Deprecated",
            Self::Unchecked => "Not checked",
        }
    }

    pub fn is_functional(self) -> bool {
        matches!(self, Self::Allowed | Self::Unchecked)
    }

    pub fn reason(self) -> &'static str {
        match self {
            Self::Allowed => "Roblox honours this flag in your client.",
            Self::Ignored => {
                "Roblox's allowlist for your client does not include this name, so it is ignored."
            }
            Self::Deprecated(reason) => reason,
            Self::Unchecked => {
                "Quadra has not downloaded Roblox's allowlist yet, so it cannot tell whether this \
                 flag still counts."
            }
        }
    }
}

const DROPPED_REASON: &str = "Roblox took this off the allowlist, so it no longer has any effect.";

pub fn support_of(name: &str, allowlist: Option<&Allowlist>) -> Support {
    if let Some(flag) = flag(name)
        && let Lifecycle::Deprecated(reason) = flag.lifecycle
    {
        return Support::Deprecated(reason);
    }
    let Some(allowlist) = allowlist else {
        return Support::Unchecked;
    };
    if allowlist.dropped.contains(name) {
        return Support::Deprecated(DROPPED_REASON);
    }
    if allowlist.allowed.contains(name) {
        Support::Allowed
    } else {
        Support::Ignored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flag_has_a_description_and_a_unique_name() {
        for flag in CATALOG {
            assert!(!flag.title.is_empty(), "{} has no title", flag.name);
            assert!(
                flag.description.len() > 40,
                "{} has no useful description",
                flag.name
            );
            assert_eq!(
                CATALOG
                    .iter()
                    .filter(|other| other.name == flag.name)
                    .count(),
                1,
                "{} is listed twice",
                flag.name
            );
        }
    }

    #[test]
    fn a_numbers_default_sits_inside_its_range() {
        for flag in CATALOG.iter().filter(|flag| flag.kind == Kind::Number) {
            let DefaultValue::Number(default) = flag.default else {
                panic!("{} has no numeric default", flag.name);
            };
            if let (Some(lowest), Some(highest)) = (flag.lowest, flag.highest) {
                assert!(
                    (lowest..=highest).contains(&default),
                    "{} defaults to a value outside {lowest} to {highest}",
                    flag.name
                );
            }
        }
    }

    #[test]
    fn rejects_names_the_client_could_not_read() {
        assert_eq!(validate_name("  "), Some(Problem::EmptyName));
        assert_eq!(validate_name("DFInt Task"), Some(Problem::BadName));
        assert_eq!(validate_name("DFIntTaskSchedulerTargetFps"), None);
    }

    #[test]
    fn checks_values_against_the_catalog() {
        let target_fps = "DFIntTaskSchedulerTargetFps";
        assert_eq!(
            validate_value(target_fps, &FastFlagValue::Number(144)),
            None
        );
        assert_eq!(
            validate_value(target_fps, &FastFlagValue::Number(0)),
            Some(Problem::OutOfRange {
                lowest: 1,
                highest: 999
            })
        );
        assert_eq!(
            validate_value(target_fps, &FastFlagValue::Toggle(true)),
            Some(Problem::WrongKind {
                expects: Kind::Number
            })
        );
    }

    #[test]
    fn catches_a_custom_flag_whose_value_does_not_match_its_prefix() {
        let problem = validate_value("DFIntSomethingNew", &FastFlagValue::Text("yes".to_owned()));
        assert_eq!(
            problem,
            Some(Problem::TypeFromName {
                expects: Kind::Number
            })
        );
        assert_eq!(
            validate_value("FFlagSomethingNew", &FastFlagValue::Toggle(true)),
            None
        );
    }

    #[test]
    fn says_when_the_allowlist_ignores_a_flag_or_it_was_dropped() {
        let allowed = Allowlist {
            allowed: ["FFlagDebugSkyGray".to_owned()].into_iter().collect(),
            dropped: ["DFIntOldFlag".to_owned()].into_iter().collect(),
            checked_at: 7,
        };

        assert_eq!(
            support_of("FFlagDebugSkyGray", Some(&allowed)),
            Support::Allowed
        );
        assert_eq!(
            support_of("DFIntTaskSchedulerTargetFps", Some(&allowed)),
            Support::Ignored
        );
        assert_eq!(
            support_of("DFIntOldFlag", Some(&allowed)),
            Support::Deprecated(DROPPED_REASON)
        );
        assert_eq!(support_of("FFlagDebugSkyGray", None), Support::Unchecked);
    }

    #[test]
    fn curated_deprecations_win_over_the_allowlist() {
        let allowed = Allowlist {
            allowed: ["FFlagDisablePostFx".to_owned()].into_iter().collect(),
            dropped: Default::default(),
            checked_at: 1,
        };

        assert!(matches!(
            support_of("FFlagDisablePostFx", Some(&allowed)),
            Support::Deprecated(_)
        ));
    }
}
