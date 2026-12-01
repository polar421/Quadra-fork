use super::background::Progress;
use super::diagnostics::system_report;
use super::repair_backups::RepairBackupUsage;
use super::vr_graphics;
use super::vr_runtimes::RuntimeKind;
use super::vr_status;
use super::{account, fast_flags, mods, paths, prefix, quadra_rosemary, roblox, runners};
use crate::state::{
    AppState, Client, CursorStyle, DeathSound, FastFlags, FontStyle, QUADRA_PREFIX, QUADRA_RUNNER,
};
use crate::utils::{
    config_directory, create_parent_directory, is_executable_file, path_for_display,
};
use anyhow::Context;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const FAST_FLAGS_HASH_FILE: &str = "fast-flags.hash";
const VULKAN_HINT: &str =
    "Install your GPU's Vulkan driver, like mesa-vulkan-drivers, vulkan-radeon or vulkan-intel.";
const OPENGL_HINT: &str = "Install Mesa's OpenGL driver, like mesa-libGL or libgl1-mesa-dri.";
const PRIVILEGE_NOTE: &str = "Quadra never runs administrator commands for a repair.";
const OWNER_ACCESS: u32 = 0o700;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Health {
    Fail,
    Warn,
    Pass,
    Skip,
}

impl Health {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fail => "Needs repair",
            Self::Warn => "Worth a look",
            Self::Pass => "Ready",
            Self::Skip => "Not checked",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    Rosemary,
    Roblox,
    Vulkan,
    OpenGl,
    Zink,
    Vr,
    Libraries,
    Permissions,
    Configuration,
    Updates,
    Authentication,
}

impl Area {
    pub const ALL: [Self; 11] = [
        Self::Rosemary,
        Self::Roblox,
        Self::Vulkan,
        Self::OpenGl,
        Self::Zink,
        Self::Vr,
        Self::Libraries,
        Self::Permissions,
        Self::Configuration,
        Self::Updates,
        Self::Authentication,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rosemary => "Rosemary",
            Self::Roblox => "Roblox",
            Self::Vulkan => "Vulkan",
            Self::OpenGl => "OpenGL",
            Self::Zink => "Zink",
            Self::Vr => "VR and OpenXR",
            Self::Libraries => "Libraries",
            Self::Permissions => "Permissions",
            Self::Configuration => "Configuration",
            Self::Updates => "Updates",
            Self::Authentication => "Sign-in",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Repair {
    InstallRosemary,
    ChooseQuadraRosemary,
    ForgetCustomRunner,
    SetUpPrefix,
    FixPrefix,
    InstallRoblox,
    RestoreOriginals,
    ResetFastFlags,
    FixPermissions,
    ForgetDownloads,
    ResetZink,
    ResetSettings,
    ForgetLaunchWrapper,
    SignOut,
}

impl Repair {
    pub fn title(self) -> &'static str {
        match self {
            Self::InstallRosemary => "Install Quadra's Rosemary",
            Self::ChooseQuadraRosemary => "Use Quadra's Rosemary again",
            Self::ForgetCustomRunner => "Forget the missing runner",
            Self::SetUpPrefix => "Make the prefix again",
            Self::FixPrefix => "Repair the prefix",
            Self::InstallRoblox => "Install Roblox Player again",
            Self::RestoreOriginals => "Put the original client files back",
            Self::ResetFastFlags => "Write the FastFlags again",
            Self::FixPermissions => "Let Quadra write to its folders",
            Self::ForgetDownloads => "Delete unfinished downloads",
            Self::ResetZink => "Turn zink off",
            Self::ResetSettings => "Start the settings fresh",
            Self::ForgetLaunchWrapper => "Clear the launch wrapper",
            Self::SignOut => "Sign out",
        }
    }

    pub fn is_state_only(self) -> bool {
        matches!(
            self,
            Self::ChooseQuadraRosemary
                | Self::ForgetCustomRunner
                | Self::ForgetLaunchWrapper
                | Self::ResetZink
                | Self::SignOut
        )
    }
}

#[derive(Debug, Clone)]
pub struct RepairPlan {
    pub repair: Repair,
    pub title: String,
    pub changes: Vec<String>,
    pub backups: Vec<String>,
}

impl RepairPlan {
    pub fn described(&self) -> String {
        let mut text = self.changes.join("\n\n");
        if !self.backups.is_empty() {
            text.push_str("\n\nKept for you: ");
            text.push_str(&self.backups.join(", "));
        }
        text.push_str("\n\n");
        text.push_str(PRIVILEGE_NOTE);
        text
    }
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub area: Area,
    pub title: String,
    pub health: Health,
    pub detail: String,
    pub repair: Option<RepairPlan>,
}

#[derive(Debug, Clone, Default)]
pub struct HealthReport {
    pub findings: Vec<Finding>,
    pub checked_at: u64,
    pub repair_backups: RepairBackupUsage,
}

impl HealthReport {
    pub fn count(&self, health: Health) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.health == health)
            .count()
    }

    pub fn headline(&self) -> String {
        if self.findings.is_empty() {
            return "Nothing checked yet".to_owned();
        }
        let failing = self.count(Health::Fail);
        let warning = self.count(Health::Warn);
        let ready = self.count(Health::Pass);
        if failing == 0 && warning == 0 {
            return format!("All {ready} checks are ready");
        }
        let mut parts = Vec::new();
        if failing > 0 {
            parts.push(format!("{failing} need repair"));
        }
        if warning > 0 {
            parts.push(format!("{warning} worth a look"));
        }
        if ready > 0 {
            parts.push(format!("{ready} ready"));
        }
        parts.join(", ")
    }

    pub fn repairs(&self) -> Vec<RepairPlan> {
        let mut seen = Vec::new();
        self.findings
            .iter()
            .filter_map(|finding| finding.repair.clone())
            .filter(|plan| {
                let is_new = !seen.contains(&plan.repair);
                seen.push(plan.repair);
                is_new
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct HealthSnapshot {
    pub runner: String,
    pub custom_runner_path: String,
    pub prefix: String,
    pub vr: bool,
    pub vr_zink: bool,
    pub vr_auto_setup: bool,
    pub vr_last_failure: String,
    pub signed_in: bool,
    pub launch_wrapper: String,
    pub death_sound: DeathSound,
    pub custom_death_sound: PathBuf,
    pub cursor_style: CursorStyle,
    pub custom_cursor: PathBuf,
    pub font_style: FontStyle,
    pub custom_font: PathBuf,
    pub update_status: String,
    pub newer_rosemary: String,
    pub fast_flags: FastFlags,
}

impl HealthSnapshot {
    pub fn of(state: &AppState) -> Self {
        Self {
            runner: state.runner(),
            custom_runner_path: state.custom_runner_path(),
            prefix: state.prefix(),
            vr: state.vr(),
            vr_zink: state.vr_zink(),
            vr_auto_setup: state.vr_auto_setup(),
            vr_last_failure: state.vr_last_failure(),
            signed_in: state.signed_in(),
            launch_wrapper: state.launch_wrapper(),
            death_sound: state.death_sound(),
            custom_death_sound: state.custom_death_sound().into(),
            cursor_style: state.cursor_style(),
            custom_cursor: state.custom_cursor().into(),
            font_style: state.font_style(),
            custom_font: state.custom_font().into(),
            update_status: state.update_status(),
            newer_rosemary: state.newer_quadra_rosemary(),
            fast_flags: state.fast_flags(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RepairOutcome {
    pub summary: String,
    pub verified: bool,
    pub backups: Vec<String>,
}

impl RepairOutcome {
    pub fn described(&self) -> String {
        let mut text = self.summary.clone();
        match self.verified {
            true => text.push_str(" Everything Quadra checked afterwards looks right."),
            false => text.push_str(" Quadra checked afterwards and the problem is still there."),
        }
        if !self.backups.is_empty() {
            text.push_str(&format!(" Kept for you: {}.", self.backups.join(", ")));
        }
        text
    }
}

pub fn collect(snapshot: &HealthSnapshot, repair_backups: RepairBackupUsage) -> HealthReport {
    let graphics = vr_graphics::facts();
    let rosemary = runners::find(&snapshot.runner, &snapshot.custom_runner_path);
    let vr = vr_status::collect(rosemary_executable(&rosemary), &snapshot.vr_last_failure);

    let mut findings = Vec::new();
    findings.extend(rosemary_findings(snapshot, &rosemary));
    findings.push(roblox_finding());
    findings.push(vulkan_finding(&graphics));
    findings.push(opengl_finding(&graphics));
    findings.push(zink_finding(snapshot, &graphics, &vr));
    findings.extend(vr_findings(snapshot, &vr));
    findings.push(library_finding(&rosemary));
    findings.extend(permission_findings());
    findings.extend(configuration_findings(snapshot));
    findings.extend(update_findings(snapshot));
    findings.push(authentication_finding(snapshot));

    findings.sort_by_key(|finding| finding.health);
    HealthReport {
        findings,
        checked_at: now(),
        repair_backups,
    }
}

pub fn repair_state(state: &AppState, repair: Repair) -> Option<String> {
    match repair {
        Repair::ChooseQuadraRosemary => {
            state.set_runner(QUADRA_RUNNER);
            Some("Quadra's Rosemary is the selected runner again.".to_owned())
        }
        Repair::ForgetCustomRunner => {
            state.set_custom_runner_path("");
            state.set_runner(QUADRA_RUNNER);
            Some("The missing custom runner is forgotten.".to_owned())
        }
        Repair::ForgetLaunchWrapper => {
            state.set_launch_wrapper("");
            Some("The launch wrapper is cleared.".to_owned())
        }
        Repair::ResetZink => {
            state.set_vr_auto_setup(false);
            state.set_vr_zink(false);
            Some(
                "Zink is off and the VR setup is manual, so Roblox uses OpenGL directly."
                    .to_owned(),
            )
        }
        Repair::SignOut => {
            account::sign_out(state);
            Some(match state.signed_in() {
                true => "Quadra couldn't remove the saved sign-in.".to_owned(),
                false => "The saved sign-in is gone. Roblox asks for one the next time it opens."
                    .to_owned(),
            })
        }
        _ => None,
    }
}

pub fn apply(
    repair: Repair,
    snapshot: &HealthSnapshot,
    progress: &Progress,
) -> anyhow::Result<RepairOutcome> {
    let stamp = now();
    match repair {
        Repair::InstallRosemary => {
            progress.step("Installing Quadra's Rosemary");
            quadra_rosemary::install(progress)?;
            Ok(RepairOutcome {
                summary: format!(
                    "Quadra's Rosemary {} is installed.",
                    quadra_rosemary::VERSION
                ),
                verified: quadra_rosemary::installed_version().is_some(),
                backups: Vec::new(),
            })
        }
        Repair::SetUpPrefix => set_up_prefix(stamp, progress),
        Repair::FixPrefix => repair_prefix(stamp, progress),
        Repair::InstallRoblox => install_roblox(stamp, progress),
        Repair::RestoreOriginals => restore_originals(),
        Repair::ResetFastFlags => reset_fast_flags(snapshot, stamp),
        Repair::FixPermissions => fix_permissions(),
        Repair::ForgetDownloads => forget_downloads(),
        Repair::ResetSettings => reset_settings(stamp),
        _ => anyhow::bail!("Quadra doesn't know how to repair this without changing its settings"),
    }
}

fn set_up_prefix(stamp: u64, progress: &Progress) -> anyhow::Result<RepairOutcome> {
    ensure_rosemary(progress)?;
    let prefix_directory = paths::quadra_prefix_directory();
    let kept = move_aside(&prefix_directory, stamp)?;

    progress.step("Making the prefix");
    if let Err(error) =
        prefix::install_darwin_base(&quadra_rosemary::executable(), &prefix_directory)
    {
        if let Some(kept) = kept {
            let _ = fs::remove_dir_all(&prefix_directory);
            let _ = fs::rename(&kept, &prefix_directory);
        }
        return Err(error);
    }

    Ok(RepairOutcome {
        summary: "Quadra made the prefix again.".to_owned(),
        verified: prefix::has_darwin_base(&prefix_directory),
        backups: kept_backups(kept),
    })
}

fn repair_prefix(stamp: u64, progress: &Progress) -> anyhow::Result<RepairOutcome> {
    ensure_rosemary(progress)?;
    let prefix_directory = paths::quadra_prefix_directory();
    let state_file = prefix_directory.join(".rosemary/state.yaml");
    let kept = keep_file(&state_file, stamp)?;

    progress.step("Repairing the prefix");
    prefix::repair(&quadra_rosemary::executable(), &prefix_directory)?;

    Ok(RepairOutcome {
        summary: "Rosemary repaired the prefix.".to_owned(),
        verified: prefix::has_darwin_base(&prefix_directory),
        backups: kept_backups(kept),
    })
}

fn install_roblox(stamp: u64, progress: &Progress) -> anyhow::Result<RepairOutcome> {
    progress.step("Checking for the latest Roblox Player");
    let latest = roblox::latest_release(Client::Player)?;
    let app = roblox::app_path(Client::Player);
    let kept = move_aside(&app, stamp)?;

    if let Err(error) = roblox::install(Client::Player, &latest, progress) {
        let _ = fs::remove_dir_all(&app);
        if let Some(kept) = kept {
            let _ = fs::rename(&kept, &app);
        }
        return Err(error);
    }

    Ok(RepairOutcome {
        summary: format!("Roblox Player {} is installed.", latest.version),
        verified: roblox::installed_release(Client::Player).is_some(),
        backups: kept_backups(kept),
    })
}

fn restore_originals() -> anyhow::Result<RepairOutcome> {
    anyhow::ensure!(
        roblox::installed_release(Client::Player).is_some(),
        "Roblox isn't installed, so there are no client files to put back"
    );
    mods::restore_originals().context("Couldn't put the original client files back")?;
    Ok(RepairOutcome {
        summary: "The files mods replaced are back the way the client shipped.".to_owned(),
        verified: !originals_left(),
        backups: Vec::new(),
    })
}

fn reset_fast_flags(snapshot: &HealthSnapshot, stamp: u64) -> anyhow::Result<RepairOutcome> {
    let file = paths::fast_flags_file();
    let kept = keep_file(&file, stamp)?;
    let _ = fs::remove_file(&file);
    let _ = fs::remove_file(file.with_file_name(FAST_FLAGS_HASH_FILE));
    fast_flags::rewrite_remembered(&snapshot.fast_flags)
        .context("Couldn't write the FastFlags again")?;

    Ok(RepairOutcome {
        summary: "The FastFlags from Settings are written again.".to_owned(),
        verified: fast_flags_are_readable(),
        backups: kept_backups(kept),
    })
}

fn fix_permissions() -> anyhow::Result<RepairOutcome> {
    let mut paths_to_fix = unwritable_paths();
    if let Some(appimage) =
        super::updater::running_appimage().filter(|path| !is_executable_file(path))
    {
        paths_to_fix.push(appimage);
    }
    let mut fixed = Vec::new();
    for path in &paths_to_fix {
        add_owner_access(path)
            .with_context(|| format!("Couldn't change the permissions of {}", path.display()))?;
        fixed.push(path_for_display(path));
    }
    Ok(RepairOutcome {
        summary: match fixed.is_empty() {
            true => "There was nothing to fix.".to_owned(),
            false => format!("Your own write access is back on {}.", fixed.join(", ")),
        },
        verified: unwritable_paths().is_empty(),
        backups: Vec::new(),
    })
}

fn forget_downloads() -> anyhow::Result<RepairOutcome> {
    let leftovers = update_leftovers();
    for leftover in &leftovers {
        match leftover.is_dir() {
            true => fs::remove_dir_all(leftover),
            false => fs::remove_file(leftover),
        }
        .with_context(|| format!("Couldn't remove {}", leftover.display()))?;
    }
    Ok(RepairOutcome {
        summary: format!(
            "{} from failed updates were deleted.",
            files_text(leftovers.len())
        ),
        verified: update_leftovers().is_empty(),
        backups: Vec::new(),
    })
}

fn reset_settings(stamp: u64) -> anyhow::Result<RepairOutcome> {
    let file = crate::state::settings_path();
    let kept = keep_file(&file, stamp)?;
    fs::remove_file(&file).context("Couldn't remove the unreadable settings file")?;
    Ok(RepairOutcome {
        summary: "Quadra starts from its default settings again.".to_owned(),
        verified: crate::state::settings_problems().is_empty(),
        backups: kept_backups(kept),
    })
}

fn rosemary_findings(snapshot: &HealthSnapshot, runner: &Option<runners::Runner>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let rosemary_installed = quadra_rosemary::installed_version();

    findings.push(match runner {
        Some(runner) if runner.is_installed() => check(
            Area::Rosemary,
            "The selected runner",
            Health::Pass,
            format!(
                "{} at {}",
                runner.name,
                path_for_display(&runner.executable)
            ),
        ),
        Some(runner) => {
            let plan = match runner.is_quadra() {
                true => plan(
                    Repair::InstallRosemary,
                    &[
                        "Downloads Quadra's Rosemary from its release page and unpacks it into ~/.local/share/quadra/rosemary.",
                        "Only Quadra's own copy is replaced; other runners are left alone.",
                    ],
                    Vec::new(),
                ),
                false => plan(
                    Repair::ForgetCustomRunner,
                    &[
                        "Clears the custom runner path that no longer exists.",
                        "Uses Quadra's Rosemary as the runner again.",
                    ],
                    Vec::new(),
                ),
            };
            checked(
                Area::Rosemary,
                "The selected runner is missing",
                Health::Fail,
                format!(
                    "{} isn't at {} anymore",
                    runner.name,
                    path_for_display(&runner.executable)
                ),
                plan,
            )
        }
        None => checked(
            Area::Rosemary,
            "The selected runner can't be found",
            Health::Fail,
            "Quadra needs a Rosemary to start Roblox",
            plan(
                Repair::ChooseQuadraRosemary,
                &["Uses Quadra's Rosemary as the runner again."],
                Vec::new(),
            ),
        ),
    });

    findings.push(match &rosemary_installed {
        Some(version) => check(
            Area::Rosemary,
            "Quadra's Rosemary",
            Health::Pass,
            format!("{version} is installed"),
        ),
        None => checked(
            Area::Rosemary,
            "Quadra's Rosemary isn't installed",
            Health::Warn,
            format!("Quadra installs its own Rosemary {} when you play", quadra_rosemary::VERSION),
            plan(
                Repair::InstallRosemary,
                &[
                    "Downloads Quadra's Rosemary from its release page and unpacks it into ~/.local/share/quadra/rosemary.",
                    "Only Quadra's own copy is replaced; other runners are left alone.",
                ],
                Vec::new(),
            ),
        ),
    });

    if snapshot.prefix != QUADRA_PREFIX {
        findings.push(check(
            Area::Rosemary,
            "The prefix",
            Health::Skip,
            format!(
                "Quadra only repairs its own prefix, not {}",
                snapshot.prefix
            ),
        ));
        return findings;
    }

    let prefix_directory = paths::quadra_prefix_directory();
    findings.push(match (prefix_directory.exists(), prefix::has_darwin_base(&prefix_directory)) {
        (true, true) => check(
            Area::Rosemary,
            "The prefix",
            Health::Pass,
            format!("{} has its Darwin base", path_for_display(&prefix_directory)),
        ),
        (true, false) => checked(
            Area::Rosemary,
            "The prefix has no Darwin base",
            Health::Fail,
            "Roblox can't start inside a prefix that wasn't set up",
            plan(
                Repair::SetUpPrefix,
                &[
                    "Moves the current prefix next to itself as prefix-before-repair-<date>, so it can be put back.",
                    "Makes the prefix again from Quadra's Rosemary.",
                ],
                vec![format!(
                    "{} (before the repair)",
                    path_for_display(&prefix_directory)
                )],
            ),
        ),
        (false, _) => checked(
            Area::Rosemary,
            "The prefix hasn't been made yet",
            Health::Fail,
            "Quadra plays Roblox inside a prefix that doesn't exist yet",
            plan(
                Repair::SetUpPrefix,
                &["Makes the prefix from Quadra's Rosemary."],
                Vec::new(),
            ),
        ),
    });

    if prefix_directory.exists() && prefix::has_darwin_base(&prefix_directory) {
        let state_file = prefix_directory.join(".rosemary/state.yaml");
        findings.push(match state_file.is_file() {
            true => check(
                Area::Rosemary,
                "The prefix's state file",
                Health::Pass,
                "Rosemary can read the prefix's state",
            ),
            false => checked(
                Area::Rosemary,
                "The prefix's state file is missing",
                Health::Fail,
                "Rosemary can't tell what the prefix holds",
                plan(
                    Repair::FixPrefix,
                    &[
                        "Keeps a copy of what the prefix holds in the repair backups.",
                        "Asks Rosemary to repair the prefix in place.",
                    ],
                    Vec::new(),
                ),
            ),
        });
    }

    findings
}

fn roblox_finding() -> Finding {
    match roblox::installed_release(Client::Player) {
        Some(release) => check(
            Area::Roblox,
            "Roblox Player",
            Health::Pass,
            format!("{} is installed", release.version),
        ),
        None if roblox::app_path(Client::Player).exists() => checked(
            Area::Roblox,
            "Roblox Player is installed but incomplete",
            Health::Fail,
            "The app is there, but its release file or executable is missing",
            plan(
                Repair::InstallRoblox,
                &[
                    "Moves the broken RobloxPlayer.app next to itself as RobloxPlayer.app-before-repair-<date>.",
                    "Downloads and installs the current Roblox Player.",
                ],
                vec!["the broken app next to itself, with -before-repair in its name".to_owned()],
            ),
        ),
        None => checked(
            Area::Roblox,
            "Roblox Player isn't installed",
            Health::Fail,
            "Quadra downloads it the first time you play",
            plan(
                Repair::InstallRoblox,
                &["Downloads and installs the current Roblox Player."],
                Vec::new(),
            ),
        ),
    }
}

fn vulkan_finding(graphics: &vr_graphics::GraphicsFacts) -> Finding {
    let drivers = system_report::vulkan_drivers();
    match drivers.is_empty() {
        true => check(
            Area::Vulkan,
            "No Vulkan driver was found",
            Health::Fail,
            VULKAN_HINT,
        ),
        false => check(
            Area::Vulkan,
            "A Vulkan driver is installed",
            Health::Pass,
            format!("{} · {}", described_drivers(&drivers), graphics.described()),
        ),
    }
}

fn opengl_finding(graphics: &vr_graphics::GraphicsFacts) -> Finding {
    match library_present("libGL.so.1") {
        true => check(
            Area::OpenGl,
            "The OpenGL library is installed",
            Health::Pass,
            match graphics.mesa_egl_vendor.is_some() {
                true => "libGL and Mesa's EGL are both there".to_owned(),
                false => "libGL is there, but Mesa's EGL vendor file wasn't found".to_owned(),
            },
        ),
        false => check(
            Area::OpenGl,
            "The OpenGL library wasn't found",
            Health::Fail,
            OPENGL_HINT,
        ),
    }
}

fn zink_finding(
    snapshot: &HealthSnapshot,
    graphics: &vr_graphics::GraphicsFacts,
    vr: &vr_status::VrReport,
) -> Finding {
    let auto_zink = snapshot.vr
        && snapshot.vr_auto_setup
        && vr
            .active_runtime()
            .is_some_and(|runtime| runtime.kind == RuntimeKind::SteamVr);
    if !snapshot.vr {
        return check(
            Area::Zink,
            "VR is off, so zink isn't used",
            Health::Skip,
            "Zink only matters while Roblox runs in VR",
        );
    }
    if !snapshot.vr_zink && !auto_zink {
        return check(
            Area::Zink,
            "Zink isn't in use",
            Health::Skip,
            "Turn on OpenGL on Vulkan in the VR tab to run OpenGL through Vulkan",
        );
    }

    let plan = plan(
        Repair::ResetZink,
        &[
            "Turns off OpenGL on Vulkan (zink).",
            "Turns off the automatic VR setup, so Roblox uses OpenGL directly until Vulkan works.",
        ],
        Vec::new(),
    );

    if !graphics.has_vulkan() {
        return checked(
            Area::Zink,
            "Zink needs a Vulkan driver",
            Health::Fail,
            VULKAN_HINT,
            plan,
        );
    }
    if graphics.mesa_egl_vendor.is_none() {
        return checked(
            Area::Zink,
            "Zink needs Mesa's EGL",
            Health::Fail,
            "Mesa's EGL vendor file is missing, and zink runs through it",
            plan,
        );
    }
    check(
        Area::Zink,
        "Zink can run",
        Health::Pass,
        "Vulkan and Mesa's EGL are both there",
    )
}

fn vr_findings(snapshot: &HealthSnapshot, vr: &vr_status::VrReport) -> Vec<Finding> {
    if !snapshot.vr {
        return vec![check(
            Area::Vr,
            "VR is off",
            Health::Skip,
            "Turn VR on in the VR tab and Quadra checks the runtime and the headset",
        )];
    }

    let mut findings = vec![
        match vr.loader_installed {
            true => check(
                Area::Vr,
                "The OpenXR loader",
                Health::Pass,
                "libopenxr_loader.so.1 is installed",
            ),
            false => check(
                Area::Vr,
                "The OpenXR loader is missing",
                Health::Fail,
                "Install the OpenXR loader (openxr or libopenxr-loader1) yourself; Quadra never installs packages for you",
            ),
        },
        match vr.active_runtime() {
            Some(runtime) => check(
                Area::Vr,
                "A VR runtime is installed",
                Health::Pass,
                format!("{} · {}", runtime.name, runtime.kind.label()),
            ),
            None => check(
                Area::Vr,
                "No VR runtime can start",
                Health::Fail,
                "Install SteamVR, WiVRn or Monado, or pick another runtime in the VR tab",
            ),
        },
        match vr.library_built {
            true => check(
                Area::Vr,
                "Quadra's VR library",
                Health::Pass,
                "Built into this copy of Quadra",
            ),
            false => check(
                Area::Vr,
                "This build has no VR library",
                Health::Fail,
                "It's built when clang and lld are installed; use another Quadra build",
            ),
        },
    ];

    if let Some(runtime) = vr.active_runtime() {
        let support = vr.compatibility(runtime.kind);
        findings.push(match support.detail() {
            Some(detail) => check(Area::Vr, "The runtime and this GPU", Health::Warn, detail),
            None => check(
                Area::Vr,
                "The runtime and this GPU",
                Health::Pass,
                format!("{} is supported on this graphics setup", runtime.name),
            ),
        });
    }

    if let Some(command) = &vr.flatpak_command {
        findings.push(check(
            Area::Vr,
            "Flatpak hides the headset from Quadra",
            Health::Warn,
            format!("Run this yourself if you want VR: {command}"),
        ));
    }

    findings.push(match snapshot.vr_last_failure.is_empty() {
        true => check(
            Area::Vr,
            "The last VR start",
            Health::Pass,
            "No failed start has been recorded since Quadra opened",
        ),
        false => check(
            Area::Vr,
            "The last VR start failed",
            Health::Fail,
            snapshot.vr_last_failure.clone(),
        ),
    });

    findings
}

fn library_finding(runner: &Option<runners::Runner>) -> Finding {
    let Some(runner) = runner.as_ref().filter(|runner| runner.is_installed()) else {
        return check(
            Area::Libraries,
            "Nothing to check yet",
            Health::Skip,
            "Quadra checks Rosemary's libraries once a runner is installed",
        );
    };
    match missing_libraries(&runner.executable) {
        None => check(
            Area::Libraries,
            "Rosemary's libraries",
            Health::Skip,
            "The system's ldd tool isn't available, so Quadra can't check",
        ),
        Some(missing) if missing.is_empty() => check(
            Area::Libraries,
            "Rosemary's libraries",
            Health::Pass,
            "Every library Rosemary needs is present",
        ),
        Some(missing) => check(
            Area::Libraries,
            "Rosemary needs libraries this system doesn't have",
            Health::Fail,
            format!(
                "{}; install them with your package manager",
                missing.join(", ")
            ),
        ),
    }
}

fn permission_findings() -> Vec<Finding> {
    let mut findings = Vec::new();
    let unwritable = unwritable_paths();
    if unwritable.is_empty() {
        findings.push(check(
            Area::Permissions,
            "Quadra's folders",
            Health::Pass,
            "Quadra can write to its data, configuration and downloads folders",
        ));
    } else {
        findings.push(checked(
            Area::Permissions,
            "Quadra can't write to its folders",
            Health::Fail,
            unwritable
                .iter()
                .map(|path| path_for_display(path))
                .collect::<Vec<_>>()
                .join(", "),
            plan(
                Repair::FixPermissions,
                &[
                    "Adds your own write permission back to the folders Quadra needs.",
                    "Changes no files and needs no administrator rights.",
                ],
                Vec::new(),
            ),
        ));
    }

    if let Some(appimage) =
        super::updater::running_appimage().filter(|path| !is_executable_file(path))
    {
        findings.push(checked(
            Area::Permissions,
            "Quadra's AppImage can't be started",
            Health::Warn,
            format!("{} has no execute permission", path_for_display(&appimage)),
            plan(
                Repair::FixPermissions,
                &[
                    "Marks Quadra's AppImage as executable again.",
                    "Changes no files and needs no administrator rights.",
                ],
                Vec::new(),
            ),
        ));
    }

    findings
}

fn configuration_findings(snapshot: &HealthSnapshot) -> Vec<Finding> {
    let mut findings = Vec::new();

    let settings_problems = crate::state::settings_problems();
    if settings_problems.is_empty() {
        findings.push(check(
            Area::Configuration,
            "The settings file",
            Health::Pass,
            "Quadra reads it without problems",
        ));
    } else {
        findings.push(checked(
            Area::Configuration,
            "The settings file has a problem",
            Health::Fail,
            settings_problems.join(" "),
            plan(
                Repair::ResetSettings,
                &[
                    "Keeps a copy of the unreadable settings file in the repair backups.",
                    "Starts Quadra's settings fresh; nothing else is touched.",
                ],
                vec![path_for_display(&crate::state::settings_path())],
            ),
        ));
    }

    if !fast_flags_are_readable() {
        findings.push(checked(
            Area::Configuration,
            "The FastFlag file is damaged",
            Health::Fail,
            format!(
                "{} isn't valid JSON",
                path_for_display(&paths::fast_flags_file())
            ),
            plan(
                Repair::ResetFastFlags,
                &[
                    "Keeps a copy of the damaged FastFlag file in the repair backups.",
                    "Writes the FastFlags from Settings again.",
                ],
                vec![path_for_display(&paths::fast_flags_file())],
            ),
        ));
    }

    if !snapshot.custom_runner_path.is_empty() && !Path::new(&snapshot.custom_runner_path).is_file()
    {
        findings.push(checked(
            Area::Configuration,
            "The custom runner path doesn't exist",
            Health::Fail,
            path_for_display(Path::new(&snapshot.custom_runner_path)),
            plan(
                Repair::ForgetCustomRunner,
                &[
                    "Clears the custom runner path that no longer exists.",
                    "Uses Quadra's Rosemary as the runner again.",
                ],
                Vec::new(),
            ),
        ));
    }

    if let Some(problem) = super::launch_wrapper_problem(&snapshot.launch_wrapper) {
        findings.push(checked(
            Area::Configuration,
            "The launch wrapper can't run",
            Health::Fail,
            problem,
            plan(
                Repair::ForgetLaunchWrapper,
                &["Clears the launch wrapper, so games can start again."],
                Vec::new(),
            ),
        ));
    }

    let mut missing = Vec::new();
    if snapshot.death_sound == DeathSound::Custom && !snapshot.custom_death_sound.is_file() {
        missing.push(("death sound", &snapshot.custom_death_sound));
    }
    if snapshot.cursor_style == CursorStyle::Custom && !snapshot.custom_cursor.is_file() {
        missing.push(("cursor", &snapshot.custom_cursor));
    }
    if snapshot.font_style == FontStyle::Custom && !snapshot.custom_font.is_file() {
        missing.push(("font", &snapshot.custom_font));
    }
    if !missing.is_empty() {
        findings.push(check(
            Area::Configuration,
            "A custom file chosen in Settings is missing",
            Health::Warn,
            missing
                .iter()
                .map(|(kind, path)| format!("The {kind} at {}", path_for_display(path)))
                .collect::<Vec<_>>()
                .join(". "),
        ));
    }

    findings
}

fn update_findings(snapshot: &HealthSnapshot) -> Vec<Finding> {
    let check_failed = snapshot.update_status.contains("Couldn't");
    let mut findings = vec![check(
        Area::Updates,
        match check_failed {
            true => "The last update check didn't finish".to_owned(),
            false => format!("Quadra {}", env!("CARGO_PKG_VERSION")),
        },
        match check_failed {
            true => Health::Warn,
            false => Health::Pass,
        },
        match (
            snapshot.update_status.is_empty(),
            snapshot.newer_rosemary.is_empty(),
        ) {
            (true, true) => "No update trouble was recorded".to_owned(),
            (false, true) => match check_failed {
                true => format!(
                    "{}; check again in Settings → Updates",
                    snapshot.update_status
                ),
                false => snapshot.update_status.clone(),
            },
            (true, false) => format!(
                "Quadra's Rosemary {} is available from the Rosemary updates",
                snapshot.newer_rosemary
            ),
            (false, false) => format!(
                "{}. Quadra's Rosemary {} is also available",
                snapshot.update_status, snapshot.newer_rosemary
            ),
        },
    )];

    let leftovers = update_leftovers();
    if !leftovers.is_empty() {
        findings.push(checked(
            Area::Updates,
            "Leftovers from a failed update",
            Health::Warn,
            leftovers
                .iter()
                .map(|path| path_for_display(path))
                .collect::<Vec<_>>()
                .join(", "),
            plan(
                Repair::ForgetDownloads,
                &[
                    "Deletes unfinished downloads and unpacked leftovers from failed updates.",
                    "Installed copies of Roblox, Rosemary and Quadra are not touched.",
                ],
                Vec::new(),
            ),
        ));
    }

    findings
}

fn authentication_finding(snapshot: &HealthSnapshot) -> Finding {
    if !snapshot.signed_in {
        return check(
            Area::Authentication,
            "Not signed in",
            Health::Warn,
            "Roblox asks for a sign-in the next time it opens. That's normal after signing out",
        );
    }

    let problem = prefix::directory_for(&snapshot.prefix)
        .and_then(|prefix_directory| account::session_problem(&prefix_directory));
    match problem {
        None => check(
            Area::Authentication,
            "Signed in",
            Health::Pass,
            "The saved sign-in is readable",
        ),
        Some(problem) => checked(
            Area::Authentication,
            "The saved sign-in looks damaged",
            Health::Fail,
            problem,
            plan(
                Repair::SignOut,
                &[
                    "Removes the saved Roblox sign-in from Quadra's prefix.",
                    "Roblox asks you to sign in again the next time it opens.",
                ],
                Vec::new(),
            ),
        ),
    }
}

fn check(
    area: Area,
    title: impl Into<String>,
    health: Health,
    detail: impl Into<String>,
) -> Finding {
    Finding {
        area,
        title: title.into(),
        health,
        detail: detail.into(),
        repair: None,
    }
}

fn checked(
    area: Area,
    title: impl Into<String>,
    health: Health,
    detail: impl Into<String>,
    repair: RepairPlan,
) -> Finding {
    Finding {
        area,
        title: title.into(),
        health,
        detail: detail.into(),
        repair: Some(repair),
    }
}

fn plan(repair: Repair, changes: &[&str], backups: Vec<String>) -> RepairPlan {
    RepairPlan {
        repair,
        title: repair.title().to_owned(),
        changes: changes.iter().map(|change| (*change).to_owned()).collect(),
        backups,
    }
}

fn rosemary_executable(runner: &Option<runners::Runner>) -> Option<&Path> {
    runner
        .as_ref()
        .map(|runner| runner.executable.as_path())
        .filter(|executable| executable.is_file())
}

fn ensure_rosemary(progress: &Progress) -> anyhow::Result<()> {
    if quadra_rosemary::installed_version().is_some() {
        return Ok(());
    }
    progress.step("Installing Quadra's Rosemary");
    quadra_rosemary::install(progress)
}

pub fn backups_directory() -> PathBuf {
    super::repair_backups::directory()
}

fn keep_file(path: &Path, stamp: u64) -> anyhow::Result<Option<PathBuf>> {
    keep_file_in(&backups_directory(), path, stamp)
}

fn keep_file_in(backups: &Path, path: &Path, stamp: u64) -> anyhow::Result<Option<PathBuf>> {
    if !path.is_file() {
        return Ok(None);
    }
    let name = path
        .file_name()
        .context("The file has no name")?
        .to_string_lossy()
        .into_owned();
    let destination = backups.join(stamp.to_string()).join(name);
    create_parent_directory(&destination)?;
    fs::copy(path, &destination)
        .with_context(|| format!("Couldn't keep a copy of {}", path.display()))?;
    Ok(Some(destination))
}

fn move_aside(path: &Path, stamp: u64) -> anyhow::Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let name = path
        .file_name()
        .context("The folder has no name")?
        .to_string_lossy()
        .into_owned();
    let kept = path.with_file_name(format!("{name}-before-repair-{stamp}"));
    fs::rename(path, &kept).with_context(|| format!("Couldn't move {} aside", path.display()))?;
    Ok(Some(kept))
}

fn kept_backups(kept: Option<PathBuf>) -> Vec<String> {
    kept.into_iter()
        .map(|path| path_for_display(&path))
        .collect()
}

fn unwritable_paths() -> Vec<PathBuf> {
    let mut candidates = vec![
        paths::quadra_data_directory(),
        config_directory().join("quadra"),
        paths::downloads_directory(),
        paths::quadra_prefix_directory(),
        paths::quadra_rosemary_versions_directory(),
        paths::roblox_directory(),
        paths::logs_directory(),
    ];
    candidates.retain(|path| path.exists());
    candidates.retain(|path| {
        fs::metadata(path)
            .map(|metadata| metadata.permissions().readonly())
            .unwrap_or(false)
    });
    candidates.sort();
    candidates.dedup();
    candidates
}

fn add_owner_access(path: &Path) -> std::io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_mode(permissions.mode() | OWNER_ACCESS);
    fs::set_permissions(path, permissions)
}

fn update_leftovers() -> Vec<PathBuf> {
    let mut leftovers = Vec::new();
    if let Ok(entries) = fs::read_dir(paths::downloads_directory()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "partial")
            {
                leftovers.push(path);
            }
        }
    }
    for directory in [paths::roblox_directory(), paths::studio_directory()] {
        let unpacking = directory.join(".unpacking");
        if unpacking.exists() {
            leftovers.push(unpacking);
        }
    }
    if let Ok(entries) = fs::read_dir(paths::quadra_rosemary_versions_directory()) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') && name.ends_with(".unpacking") {
                leftovers.push(entry.path());
            }
        }
    }
    if let Some(appimage) = super::updater::running_appimage()
        && let Some(name) = appimage.file_name()
    {
        let staged = appimage.with_file_name(format!(".{}.update", name.to_string_lossy()));
        if staged.exists() {
            leftovers.push(staged);
        }
    }
    leftovers.sort();
    leftovers
}

fn originals_left() -> bool {
    let Ok(entries) = fs::read_dir(paths::mods_backup_directory()) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let directory = entry.path();
        directory.join("originals").exists() || directory.join("created.json").exists()
    })
}

fn fast_flags_are_readable() -> bool {
    let file = paths::fast_flags_file();
    match fs::read_to_string(&file) {
        Ok(contents) => serde_json::from_str::<serde_json::Value>(&contents)
            .is_ok_and(|value| value.is_object()),
        Err(_) => true,
    }
}

fn missing_libraries(executable: &Path) -> Option<Vec<String>> {
    let output = Command::new("ldd").arg(executable).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let mut missing: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once("not found").map(|(name, _)| name))
        .map(|name| name.trim().trim_end_matches("=>").trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect();
    missing.sort();
    missing.dedup();
    Some(missing)
}

fn library_present(name: &str) -> bool {
    const LIBRARY_DIRECTORIES: [&str; 6] = [
        "/usr/lib",
        "/usr/lib64",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/lib",
        "/lib64",
    ];
    LIBRARY_DIRECTORIES.iter().any(|directory| {
        fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy() == name)
    })
}

fn described_drivers(drivers: &[String]) -> String {
    match drivers {
        [] => "No Vulkan drivers".to_owned(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [first, ..] => format!("{first} and {} more", drivers.len() - 1),
    }
}

fn files_text(count: usize) -> String {
    match count {
        1 => "1 file".to_owned(),
        count => format!("{count} files"),
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(area: Area, health: Health) -> Finding {
        check(area, "Something", health, "Detail")
    }

    #[test]
    fn the_headline_counts_what_needs_work() {
        let report = HealthReport {
            findings: vec![
                finding(Area::Roblox, Health::Fail),
                finding(Area::Vulkan, Health::Warn),
                finding(Area::OpenGl, Health::Pass),
                finding(Area::Zink, Health::Pass),
                finding(Area::Vr, Health::Skip),
            ],
            checked_at: 1,
            ..HealthReport::default()
        };

        assert_eq!(report.headline(), "1 need repair, 1 worth a look, 2 ready");
        assert_eq!(report.count(Health::Pass), 2);
    }

    #[test]
    fn an_empty_report_is_not_called_healthy() {
        assert_eq!(HealthReport::default().headline(), "Nothing checked yet");
    }

    #[test]
    fn findings_are_ordered_by_what_needs_attention() {
        let report = collect(&snapshot_for_tests(), RepairBackupUsage::default());

        assert!(report.findings.len() >= Area::ALL.len());
        assert!(
            report
                .findings
                .windows(2)
                .all(|pair| pair[0].health <= pair[1].health)
        );
    }

    #[test]
    fn every_area_is_checked() {
        let report = collect(&snapshot_for_tests(), RepairBackupUsage::default());
        for area in Area::ALL {
            assert!(
                report.findings.iter().any(|finding| finding.area == area),
                "{area:?} has no finding"
            );
        }
    }

    #[test]
    fn a_repair_plan_says_what_it_changes_and_that_no_admin_is_needed() {
        let plan = plan(
            Repair::ResetZink,
            &["Turns zink off."],
            vec!["the prefix".to_owned()],
        );

        let described = plan.described();

        assert!(described.contains("Turns zink off."));
        assert!(described.contains("Kept for you: the prefix"));
        assert!(described.contains("never runs administrator commands"));
        assert_eq!(plan.repair, Repair::ResetZink);
    }

    #[test]
    fn a_repair_is_offered_once_even_when_two_findings_share_it() {
        let mut report = HealthReport::default();
        for title in ["One", "Two"] {
            report.findings.push(checked(
                Area::Configuration,
                title,
                Health::Fail,
                "detail",
                plan(Repair::ResetSettings, &["change"], Vec::new()),
            ));
        }

        assert_eq!(report.repairs().len(), 1);
    }

    #[test]
    fn a_file_repair_keeps_a_copy_before_touching_it() {
        let root = std::env::temp_dir().join(format!("quadra-health-keep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let settings = root.join("config.toml");
        fs::write(&settings, "broken").unwrap();

        let kept = keep_file_in(&root.join("backups"), &settings, 7)
            .unwrap()
            .unwrap();

        assert!(settings.is_file());
        assert_eq!(fs::read_to_string(&kept).unwrap(), "broken");
        assert!(kept.ends_with("7/config.toml"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_repair_moves_the_old_one_aside_instead_of_deleting_it() {
        let root = std::env::temp_dir().join(format!("quadra-health-aside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let prefix = root.join("prefix");
        fs::create_dir_all(prefix.join("root")).unwrap();

        let kept = move_aside(&prefix, 9).unwrap().unwrap();

        assert!(!prefix.exists());
        assert!(kept.ends_with("prefix-before-repair-9"));
        assert!(kept.join("root").is_dir());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn adding_owner_access_makes_a_read_only_folder_writable_again() {
        let root = std::env::temp_dir().join(format!("quadra-health-mode-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o500)).unwrap();

        add_owner_access(&root).unwrap();

        let mode = fs::metadata(&root).unwrap().permissions().mode();
        assert_eq!(mode & 0o200, 0o200);
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_state_only_repairs_are_not_file_repairs() {
        assert!(Repair::SignOut.is_state_only());
        assert!(Repair::ResetZink.is_state_only());
        assert!(!Repair::InstallRoblox.is_state_only());
        assert!(!Repair::ResetSettings.is_state_only());
    }

    fn snapshot_for_tests() -> HealthSnapshot {
        HealthSnapshot {
            runner: QUADRA_RUNNER.to_owned(),
            custom_runner_path: String::new(),
            prefix: QUADRA_PREFIX.to_owned(),
            vr: false,
            vr_zink: false,
            vr_auto_setup: true,
            vr_last_failure: String::new(),
            signed_in: false,
            launch_wrapper: String::new(),
            death_sound: DeathSound::Stock,
            custom_death_sound: PathBuf::new(),
            cursor_style: CursorStyle::Stock,
            custom_cursor: PathBuf::new(),
            font_style: FontStyle::Stock,
            custom_font: PathBuf::new(),
            update_status: String::new(),
            newer_rosemary: String::new(),
            fast_flags: FastFlags::default(),
        }
    }
}
