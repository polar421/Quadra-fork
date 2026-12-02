use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::rc::Rc;

pub const MAX_COMPATIBILITY_REPORTS: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostProfile {
    pub distro: String,
    pub kernel: String,
    pub desktop: String,
    pub session: String,
    pub gpu_vendor: String,
    pub gpu_model: String,
    pub gpu_driver: String,
    pub gpu_driver_version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchOutcome {
    Clean,
    Crashed,
    Stopped,
    Failed,
    ClosedBeforeGraphics,
}

impl LaunchOutcome {
    pub fn label(self) -> &'static str {
        match self {
            Self::Clean => "Closed normally",
            Self::Crashed => "Crashed",
            Self::Stopped => "Stopped by you",
            Self::Failed => "Didn't launch",
            Self::ClosedBeforeGraphics => "Closed before graphics",
        }
    }

    pub fn is_crash(self) -> bool {
        self == Self::Crashed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCategory {
    None,
    Graphics,
    Startup,
    Download,
    Prefix,
    Mods,
    Vr,
    Process,
    Unknown,
}

impl ErrorCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Graphics => "Graphics",
            Self::Startup => "Startup",
            Self::Download => "Download",
            Self::Prefix => "Prefix",
            Self::Mods => "Mods",
            Self::Vr => "VR",
            Self::Process => "Process",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionLength {
    Brief,
    Short,
    Medium,
    Long,
    VeryLong,
}

impl SessionLength {
    pub fn label(self) -> &'static str {
        match self {
            Self::Brief => "under a minute",
            Self::Short => "1–10 minutes",
            Self::Medium => "10–60 minutes",
            Self::Long => "1–4 hours",
            Self::VeryLong => "over 4 hours",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityReport {
    pub schema: u8,
    pub collected_on: String,
    pub quadra_version: String,
    pub rosemary_version: String,
    pub client: String,
    pub distro: String,
    pub kernel: String,
    pub desktop: String,
    pub session: String,
    pub gpu_vendor: String,
    pub gpu_model: String,
    pub gpu_driver: String,
    pub gpu_driver_version: String,
    pub vulkan_version: String,
    pub graphics_api: String,
    pub requested_graphics_api: String,
    pub vulkan: bool,
    pub zink: bool,
    pub vr: bool,
    pub roblox_version: String,
    pub runner: String,
    pub flatpak: bool,
    pub launched: bool,
    pub outcome: LaunchOutcome,
    pub error_category: ErrorCategory,
    pub session_length: SessionLength,
}

impl CompatibilityReport {
    pub fn gpu_label(&self) -> String {
        match (self.gpu_vendor.trim(), self.gpu_model.trim()) {
            ("", "") => "Unknown GPU".to_owned(),
            ("", model) => model.to_owned(),
            (vendor, "") => vendor.to_owned(),
            (vendor, model) if model.to_lowercase().starts_with(&vendor.to_lowercase()) => {
                model.to_owned()
            }
            (vendor, model) => format!("{vendor} {model}"),
        }
    }

    pub fn successful(&self) -> bool {
        self.launched && !self.outcome.is_crash()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityEntry {
    pub report: CompatibilityReport,
    #[serde(default)]
    pub uploaded: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompatibilityReports(pub Rc<Vec<CompatibilityEntry>>);

impl CompatibilityReports {
    pub fn from_entries(entries: Vec<CompatibilityEntry>) -> Self {
        let start = entries.len().saturating_sub(MAX_COMPATIBILITY_REPORTS);
        Self(Rc::new(entries[start..].to_vec()))
    }

    pub fn entries(&self) -> &[CompatibilityEntry] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn pending(&self) -> usize {
        self.0.iter().filter(|entry| !entry.uploaded).count()
    }

    pub fn latest(&self) -> Option<&CompatibilityEntry> {
        self.0.last()
    }

    pub fn push(&self, report: CompatibilityReport) -> Self {
        let mut entries = self.0.as_ref().clone();
        entries.push(CompatibilityEntry {
            report,
            uploaded: false,
        });
        let start = entries.len().saturating_sub(MAX_COMPATIBILITY_REPORTS);
        Self(Rc::new(entries[start..].to_vec()))
    }

    pub fn mark_uploaded(&self, sent: &[CompatibilityReport]) -> Self {
        let mut entries = self.0.as_ref().clone();
        for report in sent {
            if let Some(entry) = entries
                .iter_mut()
                .find(|entry| !entry.uploaded && entry.report == *report)
            {
                entry.uploaded = true;
            }
        }
        Self(Rc::new(entries))
    }

    pub fn overview(&self) -> CompatibilityOverview {
        let mut overview = CompatibilityOverview {
            total: self.len(),
            ..CompatibilityOverview::default()
        };
        let mut gpus: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut backends: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut distros: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut errors: BTreeMap<String, usize> = BTreeMap::new();

        for entry in self.0.iter() {
            let report = &entry.report;
            let successful = report.successful();
            if successful {
                overview.successful += 1;
            }
            match report.outcome {
                LaunchOutcome::Crashed => overview.crashed += 1,
                LaunchOutcome::Failed => overview.failed += 1,
                LaunchOutcome::Stopped => overview.stopped += 1,
                LaunchOutcome::Clean | LaunchOutcome::ClosedBeforeGraphics => overview.closed += 1,
            }
            if !report.launched {
                overview.not_launched += 1;
            }
            if report.error_category != ErrorCategory::None {
                *errors
                    .entry(report.error_category.label().to_owned())
                    .or_default() += 1;
            }
            add_group(&mut gpus, report.gpu_label(), successful);
            add_group(&mut backends, report.graphics_api.clone(), successful);
            add_group(&mut distros, report.distro.clone(), successful);
        }

        overview.by_gpu = groups(gpus);
        overview.by_backend = groups(backends);
        overview.by_distro = groups(distros);
        overview.by_error = errors
            .into_iter()
            .map(|(label, total)| CompatibilityGroup {
                label,
                total,
                successful: 0,
            })
            .collect();
        overview.by_error.sort_by(|left, right| {
            right
                .total
                .cmp(&left.total)
                .then_with(|| left.label.cmp(&right.label))
        });
        overview
    }
}

fn add_group(groups: &mut BTreeMap<String, (usize, usize)>, label: String, successful: bool) {
    let group = groups.entry(label).or_default();
    group.0 += 1;
    if successful {
        group.1 += 1;
    }
}

fn groups(groups: BTreeMap<String, (usize, usize)>) -> Vec<CompatibilityGroup> {
    let mut groups: Vec<CompatibilityGroup> = groups
        .into_iter()
        .map(|(label, (total, successful))| CompatibilityGroup {
            label,
            total,
            successful,
        })
        .collect();
    groups.sort_by(|left, right| {
        right
            .total
            .cmp(&left.total)
            .then_with(|| left.label.cmp(&right.label))
    });
    groups
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityOverview {
    pub total: usize,
    pub successful: usize,
    pub crashed: usize,
    pub failed: usize,
    pub stopped: usize,
    pub closed: usize,
    pub not_launched: usize,
    pub by_gpu: Vec<CompatibilityGroup>,
    pub by_backend: Vec<CompatibilityGroup>,
    pub by_distro: Vec<CompatibilityGroup>,
    pub by_error: Vec<CompatibilityGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityGroup {
    pub label: String,
    pub total: usize,
    pub successful: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(
        gpu: &str,
        backend: &str,
        outcome: LaunchOutcome,
        launched: bool,
    ) -> CompatibilityReport {
        CompatibilityReport {
            schema: 1,
            collected_on: "2026-12-01".to_owned(),
            quadra_version: "0.52.0".to_owned(),
            rosemary_version: "0.5.0".to_owned(),
            client: "player".to_owned(),
            distro: "Fedora Linux 42".to_owned(),
            kernel: "6.15.4".to_owned(),
            desktop: "KDE".to_owned(),
            session: "wayland".to_owned(),
            gpu_vendor: gpu.split_whitespace().next().unwrap_or_default().to_owned(),
            gpu_model: gpu.to_owned(),
            gpu_driver: "amdgpu".to_owned(),
            gpu_driver_version: "6.15.4".to_owned(),
            vulkan_version: "1.4.0".to_owned(),
            graphics_api: backend.to_owned(),
            requested_graphics_api: "Automatic".to_owned(),
            vulkan: true,
            zink: backend.contains("Zink"),
            vr: false,
            roblox_version: "0.700".to_owned(),
            runner: "quadra".to_owned(),
            flatpak: false,
            launched,
            outcome,
            error_category: if outcome == LaunchOutcome::Failed {
                ErrorCategory::Process
            } else {
                ErrorCategory::None
            },
            session_length: SessionLength::Medium,
        }
    }

    #[test]
    fn reports_are_trimmed_to_the_newest_two_hundred() {
        let mut reports = CompatibilityReports::default();
        for index in 0..(MAX_COMPATIBILITY_REPORTS + 5) {
            reports = reports.push(report(
                &format!("GPU {index}"),
                "Vulkan",
                LaunchOutcome::Clean,
                true,
            ));
        }
        assert_eq!(reports.len(), MAX_COMPATIBILITY_REPORTS);
        assert_eq!(reports.entries()[0].report.gpu_model, "GPU 5");
    }

    #[test]
    fn uploaded_reports_are_tracked_without_renaming_them() {
        let first = report("AMD Radeon", "Vulkan", LaunchOutcome::Clean, true);
        let second = report("Intel Arc", "OpenGL", LaunchOutcome::Crashed, true);
        let reports = CompatibilityReports::default()
            .push(first.clone())
            .push(second.clone());
        assert_eq!(reports.pending(), 2);
        let reports = reports.mark_uploaded(&[first]);
        assert_eq!(reports.pending(), 1);
        assert!(reports.entries()[0].uploaded);
        assert!(!reports.entries()[1].uploaded);
    }

    #[test]
    fn overviews_round_trip_through_the_community_json() {
        let reports = CompatibilityReports::default()
            .push(report("AMD Radeon", "Vulkan", LaunchOutcome::Clean, true))
            .push(report("Intel Arc", "OpenGL", LaunchOutcome::Crashed, true));
        let overview = reports.overview();
        let json = serde_json::to_string(&overview).unwrap();
        assert_eq!(
            serde_json::from_str::<CompatibilityOverview>(&json).unwrap(),
            overview
        );
    }

    #[test]
    fn overview_counts_launches_crashes_and_groups() {
        let reports = CompatibilityReports::default()
            .push(report("AMD Radeon", "Vulkan", LaunchOutcome::Clean, true))
            .push(report("AMD Radeon", "Vulkan", LaunchOutcome::Clean, true))
            .push(report(
                "Intel Arc",
                "OpenGL via Zink",
                LaunchOutcome::Crashed,
                true,
            ))
            .push(report("Unknown", "OpenGL", LaunchOutcome::Failed, false));
        let overview = reports.overview();
        assert_eq!(overview.total, 4);
        assert_eq!(overview.successful, 2);
        assert_eq!(overview.crashed, 1);
        assert_eq!(overview.failed, 1);
        assert_eq!(overview.not_launched, 1);
        assert_eq!(overview.by_gpu[0].label, "AMD Radeon");
        assert_eq!(overview.by_gpu[0].successful, 2);
        assert_eq!(overview.by_backend[0].label, "Vulkan");
        assert_eq!(overview.by_error[0].label, "Process");
    }
}
