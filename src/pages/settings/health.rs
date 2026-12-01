use super::SettingsMessage;
use crate::backend::{
    self, BEFORE_REPAIR_KEPT, Health, HealthRepair, HealthRepairPlan, HealthReport,
    REPAIR_BACKUPS_KEPT, RepairBackupUsage,
};
use crate::components::dialog::{Alert, Response};
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{preference_group, preference_row, push_button};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::Message;
use crate::state::AppState;
use crate::utils::{format_bytes, path_for_display};
use iced::widget::{row, text};
use iced::{Element, Task};

#[derive(Debug, Clone)]
pub enum HealthMessage {
    Check,
    Repair(HealthRepair),
    ConfirmRepair(HealthRepair),
    RepairEverything,
    ConfirmRepairEverything,
    OpenBackups,
    OpenData,
    SaveReport,
}

pub fn update(state: &AppState, message: HealthMessage) -> Task<Message> {
    match message {
        HealthMessage::Check => backend::refresh_health(state),
        HealthMessage::Repair(repair) => {
            let plan = state
                .health_report()
                .repairs()
                .into_iter()
                .find(|plan| plan.repair == repair);
            if let Some(plan) = plan {
                return Task::done(Message::Alert(repair_dialog(&plan)));
            }
        }
        HealthMessage::ConfirmRepair(repair) => backend::repair_health(state, repair),
        HealthMessage::RepairEverything => {
            let plans = batch_repairs(&state.health_report());
            if !plans.is_empty() {
                return Task::done(Message::Alert(repair_everything_dialog(&plans)));
            }
        }
        HealthMessage::ConfirmRepairEverything => {
            let repairs = batch_repairs(&state.health_report())
                .into_iter()
                .map(|plan| plan.repair)
                .collect();
            backend::repair_all_health(state, repairs);
        }
        HealthMessage::OpenBackups => backend::open_repair_backups(),
        HealthMessage::OpenData => backend::open_quadra_data_folder(),
        HealthMessage::SaveReport => backend::collect_diagnostics_in_background(state),
    }
    Task::none()
}

pub fn health_section<'a>(state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
    let report = state.health_report();
    let is_idle = !state.busy();

    let mut sections = vec![findings_group(&report, look, is_idle)];
    if !state.health_note().is_empty() {
        sections.push(note_group(state, look));
    }
    sections.push(backups_group(look, is_idle, report.repair_backups));
    sections
}

fn findings_group<'a>(report: &HealthReport, look: Look, is_idle: bool) -> Element<'a, Message> {
    let repairs = batch_repairs(report);
    let mut actions: Vec<Element<Message>> = vec![
        push_button(look, "Check everything", Emphasis::Suggested)
            .on_press_maybe(is_idle.then_some(message(HealthMessage::Check)))
            .into(),
    ];
    if !repairs.is_empty() {
        actions.push(
            push_button(look, "Repair everything", Emphasis::Normal)
                .on_press_maybe(is_idle.then_some(message(HealthMessage::RepairEverything)))
                .into(),
        );
    }
    let actions: Element<Message> = row(actions).spacing(8).into();

    let mut group = preference_group(look)
        .title("System health")
        .description(format!(
            "{}. Quadra checks Rosemary, Roblox, Vulkan, OpenGL, zink, VR, libraries, permissions, \
             its settings, updates and your sign-in.",
            report.headline()
        ))
        .header_suffix(actions);

    if report.findings.is_empty() {
        group = group.push(
            preference_row(look, "Nothing checked yet")
                .subtitle("Run the checks to see what's ready and what needs repair"),
        );
        return group.into();
    }

    for finding in &report.findings {
        let mut suffix = row![status_text(finding.health, look)].spacing(8);
        if let Some(plan) = &finding.repair {
            let repair = plan.repair;
            suffix = suffix.push(
                push_button(look, "Repair", Emphasis::Normal)
                    .on_press(message(HealthMessage::Repair(repair))),
            );
        }

        group = group.push(
            preference_row(look, finding.title.clone())
                .prefix(health_icon(look, finding.health))
                .subtitle(format!("{} · {}", finding.area.label(), finding.detail))
                .suffix(suffix),
        );
    }

    group.into()
}

fn note_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Last repair")
        .push(
            preference_row(look, "What Quadra changed")
                .prefix(icon::tinted(Symbol::Check, look.success))
                .subtitle(state.health_note()),
        )
        .into()
}

fn backups_group<'a>(
    look: Look,
    is_idle: bool,
    repair_backups: RepairBackupUsage,
) -> Element<'a, Message> {
    let backups_path = path_for_display(&backend::health_backups_directory());
    let backups_summary = match (repair_backups.backup_folders, repair_backups.backup_bytes) {
        (0, 0) => format!("Nothing kept yet · {backups_path}"),
        (0, bytes) => format!(
            "{} in unrecognized files · {backups_path}",
            format_bytes(bytes)
        ),
        (folders, bytes) => format!(
            "{} in {} · {backups_path}",
            format_bytes(bytes),
            backups_text(folders)
        ),
    };
    let before_repair_summary = match repair_backups.before_repair_folders {
        0 => "None kept yet · kept beside the prefix and Roblox app".to_owned(),
        folders => format!(
            "{} in {} · kept beside the prefix and Roblox app",
            format_bytes(repair_backups.before_repair_bytes),
            folders_text(folders)
        ),
    };
    preference_group(look)
        .title("Backups and reports")
        .description(format!(
            "Every repair keeps what it replaces in one folder, so it can be put back. Quadra \
             keeps the newest {REPAIR_BACKUPS_KEPT} repair backups and {BEFORE_REPAIR_KEPT} \
             before-repair folder for each repaired item. It never runs administrator commands.",
        ))
        .push(
            preference_row(look, "Repair backups")
                .subtitle(backups_summary)
                .suffix(
                    push_button(look, "Open", Emphasis::Normal)
                        .on_press(message(HealthMessage::OpenBackups)),
                ),
        )
        .push(
            preference_row(look, "Before-repair folders")
                .subtitle(before_repair_summary)
                .suffix(
                    push_button(look, "Open data", Emphasis::Normal)
                        .on_press(message(HealthMessage::OpenData)),
                ),
        )
        .push(
            preference_row(look, "Diagnostics report")
                .subtitle(
                    "Saves your settings, hardware details and recent Roblox log for a bug report, \
                     with cookies and join tickets removed",
                )
                .suffix(
                    push_button(look, "Collect", Emphasis::Normal)
                        .on_press_maybe(is_idle.then_some(message(HealthMessage::SaveReport))),
                ),
        )
        .into()
}

fn backups_text(count: usize) -> String {
    match count {
        1 => "1 backup".to_owned(),
        count => format!("{count} backups"),
    }
}

fn folders_text(count: usize) -> String {
    match count {
        1 => "1 folder".to_owned(),
        count => format!("{count} folders"),
    }
}

fn batch_repairs(report: &HealthReport) -> Vec<HealthRepairPlan> {
    report
        .repairs()
        .into_iter()
        .filter(|plan| plan.repair != HealthRepair::SignOut)
        .collect()
}

fn repair_dialog(plan: &HealthRepairPlan) -> Alert {
    let confirm = message(HealthMessage::ConfirmRepair(plan.repair));
    let response = match plan.repair {
        HealthRepair::SignOut => Response::destructive("Sign out", confirm),
        _ => Response::suggested("Repair", confirm),
    };

    Alert::new(plan.title.clone(), plan.described())
        .with_response(Response::close("Cancel"))
        .with_response(response)
}

fn repair_everything_dialog(plans: &[HealthRepairPlan]) -> Alert {
    let mut body = format!(
        "Quadra will make these {} changes, one after another:\n",
        plans.len()
    );
    for plan in plans {
        let first = plan.changes.first().cloned().unwrap_or_default();
        body.push_str(&format!("\n• {}: {first}", plan.title));
    }
    body.push_str(
        "\n\nSigning out is never part of this, because it would remove your saved session; \
         use the Sign-in row's own repair if you need it.",
    );
    body.push_str(
        "\n\nEvery repair keeps a copy of what it replaces in the repair backups. It never asks \
         for administrator rights, and Quadra checks the result afterwards.",
    );

    Alert::new("Repair everything Quadra can?", body)
        .with_response(Response::close("Cancel"))
        .with_response(Response::suggested(
            "Repair all",
            message(HealthMessage::ConfirmRepairEverything),
        ))
}

fn health_icon<'a>(look: Look, health: Health) -> Element<'a, Message> {
    match health {
        Health::Pass => icon::tinted(Symbol::Check, look.success),
        Health::Warn => icon::tinted(Symbol::Warning, look.warning),
        Health::Fail => icon::tinted(Symbol::Warning, look.destructive),
        Health::Skip => icon::tinted(Symbol::Clear, look.dimmed),
    }
}

fn status_text<'a>(health: Health, look: Look) -> Element<'a, Message> {
    let color = match health {
        Health::Pass => look.success,
        Health::Warn => look.warning,
        Health::Fail => look.destructive,
        Health::Skip => look.dimmed,
    };
    text(health.label())
        .font(look.mono)
        .size(look.sized(11.0))
        .style(style::colored(color))
        .into()
}

fn message(message: HealthMessage) -> Message {
    Message::Settings(SettingsMessage::Health(message))
}
