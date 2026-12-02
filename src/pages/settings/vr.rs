use super::SettingsMessage;
use super::bound_rows::{SpinRange, spin_row, switch, switch_row_when};
use crate::backend::{self, CheckState, RuntimeKind, Support, VrReport};
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{icon_button, preference_group, preference_row, push_button};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, GraphicsReport, VR_RENDER_SCALE_RANGE};
use iced::Element;
use iced::widget::text;

const RENDER_SCALE_STEP: u32 = 5;

fn last_vr_graphics_status(report: &GraphicsReport) -> String {
    if let Some(error) = &report.vr_error {
        return format!("Last VR attempt failed: {error}");
    }
    match report.backend {
        Some(_) => format!("Last VR launch: {}", report.summary()),
        None if report.vr_requested || report.fallback.is_some() => {
            "Last VR launch: no usable renderer".to_owned()
        }
        None => "No VR launch yet".to_owned(),
    }
}

pub fn vr_section<'a>(state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
    let report = state.vr_report();
    let mut sections = vec![vr_group(state, look)];
    if report.scanned {
        sections.push(runtimes_group(state, look, &report));
        sections.push(headset_group(state, look, &report));
        sections.push(graphics_group(state, look, &report));
        sections.push(profiles_group(state, look, &report));
        sections.push(troubleshooting_group(look, &report));
    }
    sections
}

fn vr_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let vr_enabled = state.vr();
    let automatic = state.vr_auto_setup();
    let setup = backend::effective_setup(state);
    let manual = vr_enabled && !automatic;
    let report = state.vr_report();
    let runtime_found = report.active_runtime().is_some();
    let headset_ready = report.headset_ready();
    let mirror_subtitle = if report.scanned && !runtime_found {
        "No VR runtime was detected, so Roblox opens in its desktop window"
    } else if report.scanned && !headset_ready {
        "VR isn't running, so Roblox opens in its desktop window"
    } else {
        "Mirrors what the headset shows into Roblox's window"
    };

    let render_scale_subtitle = match (&setup, automatic) {
        (Some(setup), true) => format!("Chosen automatically: {}%", setup.render_scale),
        _ => "Percent of the headset's recommended resolution".to_owned(),
    };
    let zink_subtitle = match (&setup, automatic) {
        (Some(setup), true) => format!(
            "Chosen automatically: {}",
            if setup.zink { "on" } else { "off" }
        ),
        _ => "Runs Roblox's OpenGL renderer on Mesa's Vulkan driver".to_owned(),
    };
    let graphics_status = last_vr_graphics_status(&state.last_vr_graphics_report());

    preference_group(look)
        .title("VR")
        .description(
            "Plays Roblox on a headset through this computer's OpenXR runtime, \
             like SteamVR, WiVRn or Monado. VR uses Roblox's OpenGL renderer.",
        )
        .push(
            preference_row(look, "Play in VR")
                .subtitle(state.vr_status())
                .suffix(switch(look, vr_enabled, true, |on| {
                    Message::Settings(SettingsMessage::VrToggled(on))
                })),
        )
        .push(
            switch_row_when(
                look,
                "Choose the setup automatically",
                automatic,
                |state, on| state.set_vr_auto_setup(on),
                vr_enabled,
            )
            .subtitle("Picks the renderer and render scale for the runtime and headset"),
        )
        .push(
            spin_row(
                look,
                "Render scale (%)",
                state.vr_render_scale(),
                SpinRange {
                    values: VR_RENDER_SCALE_RANGE,
                    step: RENDER_SCALE_STEP,
                },
                |state, scale| state.set_vr_render_scale(scale),
                manual,
            )
            .subtitle(render_scale_subtitle),
        )
        .push(
            switch_row_when(
                look,
                "OpenGL on Vulkan (zink)",
                state.vr_zink(),
                |state, on| state.set_vr_zink(on),
                manual,
            )
            .subtitle(zink_subtitle),
        )
        .push(
            preference_row(look, "Graphics for VR")
                .subtitle("The backend used the last time VR started")
                .suffix(text(graphics_status).font(look.font).size(look.sized(13.0))),
        )
        .push(
            switch_row_when(
                look,
                "Show the game in its window too",
                state.vr_mirror(),
                |state, on| state.set_vr_mirror(on),
                vr_enabled && (!report.scanned || (runtime_found && headset_ready)),
            )
            .subtitle(mirror_subtitle),
        )
        .into()
}

fn runtimes_group<'a>(state: &AppState, look: Look, report: &VrReport) -> Element<'a, Message> {
    let testing = state.vr_testing();
    let mut group = preference_group(look).title("OpenXR runtimes").description(
        "Every runtime Quadra found on this computer. VR starts with the active one, \
             and each runtime can be started here to see what it reports.",
    );

    if report.runtimes.is_empty() {
        group = group.push(
            preference_row(look, "No runtime found")
                .subtitle("Install SteamVR, WiVRn or Monado, then look again.")
                .suffix(scan_button(look)),
        );
    }

    for runtime in &report.runtimes {
        let is_testing = testing == runtime.name;
        let manifest = runtime.manifest.clone();
        let name = runtime.name.clone();
        let mut listed = preference_row(look, runtime.name.clone()).subtitle(format!(
            "{}\n{}",
            runtime.status(),
            runtime.manifest.display()
        ));
        if runtime.active {
            listed = listed.suffix(
                text("Active")
                    .font(look.mono)
                    .size(look.sized(11.0))
                    .style(style::colored(look.accent_text)),
            );
        }
        listed = listed.suffix(
            push_button(
                look,
                if is_testing { "Testing…" } else { "Test" },
                Emphasis::Normal,
            )
            .on_press_maybe((runtime.is_usable() && testing.is_empty()).then(|| {
                act(move |state| backend::test_vr_runtime(state, manifest.clone(), name.clone()))
            })),
        );
        group = group.push(listed);
    }

    group
        .push(
            preference_row(look, "Looking for more")
                .subtitle(
                    "Checks the usual runtime folders, Steam libraries and Flatpak installs again",
                )
                .suffix(scan_button(look)),
        )
        .into()
}

fn headset_group<'a>(state: &AppState, look: Look, report: &VrReport) -> Element<'a, Message> {
    let testing = state.vr_testing();
    let active = report.active_runtime().cloned();
    let last_test = match &report.probe {
        Some(probe) => probe.described(),
        None => "Test the runtime to ask it about the headset".to_owned(),
    };

    let test_button = match active {
        Some(runtime) => push_button(
            look,
            if testing.is_empty() {
                "Test"
            } else {
                "Testing…"
            },
            Emphasis::Suggested,
        )
        .on_press_maybe((testing.is_empty()).then(|| {
            let manifest = runtime.manifest.clone();
            let name = runtime.name.clone();
            act(move |state| backend::test_vr_runtime(state, manifest.clone(), name.clone()))
        })),
        None => push_button(look, "Test", Emphasis::Suggested),
    };

    preference_group(look)
        .title("Headset and controllers")
        .description(
            "Quadra asks the active runtime about the headset when it is tested, \
             and reads controllers from the computer's USB and Bluetooth devices.",
        )
        .push(
            preference_row(look, "Headset")
                .subtitle(report.headset())
                .suffix(test_button),
        )
        .push(preference_row(look, "Controllers").subtitle(report.controllers()))
        .push(preference_row(look, "Runtime services").subtitle(report.services_described()))
        .push(preference_row(look, "Last test").subtitle(last_test))
        .into()
}

fn graphics_group<'a>(state: &AppState, look: Look, report: &VrReport) -> Element<'a, Message> {
    let mut group = preference_group(look).title("Graphics").description(
        "The renderer and render scale Quadra gives each runtime. SteamVR composites through \
         Vulkan, so Roblox's OpenGL goes through zink there.",
    );

    if let Some(setup) = backend::effective_setup(state) {
        group =
            group.push(
                preference_row(look, format!("Setup for {}", setup.runtime.label()))
                    .subtitle(format!("{} ({})", setup.described(), setup.source.label())),
            );
        if !setup.reasons.is_empty() {
            group = group
                .push(preference_row(look, "Why this setup").subtitle(setup.reasons.join(" ")));
        }
    }

    for kind in RuntimeKind::SUPPORTED {
        let support = report.compatibility(kind);
        let detail = match (
            &support,
            report.runtimes.iter().any(|runtime| runtime.kind == kind),
        ) {
            (Support::Supported, true) => "Installed and ready".to_owned(),
            (Support::Supported, false) => "Ready once it is installed".to_owned(),
            _ => support.detail().unwrap_or("Ready").to_owned(),
        };
        group = group.push(
            preference_row(look, kind.label())
                .prefix(support_icon(look, &support))
                .subtitle(format!("{}: {detail}", support.label())),
        );
    }

    group = group.push(preference_row(look, "Graphics card").subtitle(report.graphics.described()));

    if !state.vr_auto_setup() {
        group = group.push(
            preference_row(look, "Recommended setup")
                .subtitle("Copies the recommendation into the renderer and render scale above")
                .suffix(
                    push_button(look, "Use it", Emphasis::Normal)
                        .on_press(act(backend::apply_recommended_vr_setup)),
                ),
        );
    }

    group.into()
}

fn profiles_group<'a>(state: &AppState, look: Look, report: &VrReport) -> Element<'a, Message> {
    let profiles = state.vr_profiles();
    let setup = backend::effective_setup(state);
    let mut group = preference_group(look).title("VR profiles").description(
        "A profile keeps the renderer and render scale for one runtime. With automatic setup on, \
         the active runtime's profile is used instead of the recommendation.",
    );

    for profile in profiles.iter() {
        let kind = profile.runtime;
        group = group.push(
            preference_row(look, profile.name())
                .subtitle(profile.described())
                .suffix(icon_button(
                    look,
                    Symbol::Trash,
                    "Remove this profile",
                    Some(act(move |state| backend::remove_vr_profile(state, kind))),
                )),
        );
    }

    if report.active_runtime().is_none() {
        return group
            .push(
                preference_row(look, "Save the current setup")
                    .subtitle("Install a VR runtime first"),
            )
            .into();
    }

    let described = setup.map(|setup| setup.described()).unwrap_or_default();
    let kind = report
        .active_runtime()
        .map(|runtime| runtime.kind.label())
        .unwrap_or("the active runtime");
    group
        .push(
            preference_row(look, "Save the current setup")
                .subtitle(format!("Stores {described} for {kind}"))
                .suffix(
                    push_button(look, "Save", Emphasis::Normal)
                        .on_press(act(backend::save_vr_profile)),
                ),
        )
        .into()
}

fn troubleshooting_group<'a>(look: Look, report: &VrReport) -> Element<'a, Message> {
    let last_start = if report.last_failure.is_empty() {
        "No failed VR start was recorded since Quadra opened".to_owned()
    } else {
        report.last_failure.clone()
    };

    let mut group = preference_group(look)
        .title("VR troubleshooting")
        .description(report.checks_headline())
        .push(
            preference_row(look, "Look again")
                .subtitle("Checks runtimes, headsets, controllers and graphics again")
                .suffix(scan_button(look)),
        )
        .push(preference_row(look, "Last VR start").subtitle(last_start));

    for check in &report.checks {
        group = group.push(
            preference_row(look, check.title)
                .prefix(check_icon(look, check.state))
                .subtitle(check.detail.clone())
                .suffix(
                    text(check.state.label())
                        .font(look.mono)
                        .size(look.sized(11.0))
                        .style(style::colored(state_color(look, check.state))),
                ),
        );
    }

    group.into()
}

fn scan_button<'a>(look: Look) -> Element<'a, Message> {
    push_button(look, "Scan", Emphasis::Normal)
        .on_press(act(backend::refresh_vr_report))
        .into()
}

fn support_icon<'a>(look: Look, support: &Support) -> Element<'a, Message> {
    match support {
        Support::Supported => icon::tinted(Symbol::Check, look.success),
        Support::NeedsSetup(_) => icon::tinted(Symbol::Warning, look.warning),
        Support::Untested(_) => icon::tinted(Symbol::Clear, look.dimmed),
    }
}

fn check_icon<'a>(look: Look, state: CheckState) -> Element<'a, Message> {
    match state {
        CheckState::Pass => icon::tinted(Symbol::Check, look.success),
        CheckState::Warn => icon::tinted(Symbol::Warning, look.warning),
        CheckState::Fail => icon::tinted(Symbol::Warning, look.destructive),
        CheckState::Skip => icon::tinted(Symbol::Clear, look.dimmed),
    }
}

fn state_color(look: Look, state: CheckState) -> iced::Color {
    match state {
        CheckState::Pass => look.success,
        CheckState::Warn => look.warning,
        CheckState::Fail => look.destructive,
        CheckState::Skip => look.dimmed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{GraphicsBackend, GraphicsReport};

    #[test]
    fn the_vr_graphics_row_reports_the_last_vr_launch() {
        assert_eq!(
            last_vr_graphics_status(&GraphicsReport::default()),
            "No VR launch yet"
        );
        assert_eq!(
            last_vr_graphics_status(&GraphicsReport {
                backend: Some(GraphicsBackend::Zink),
                ..GraphicsReport::default()
            }),
            "Last VR launch: OpenGL via Zink"
        );
        assert_eq!(
            last_vr_graphics_status(&GraphicsReport {
                vr_requested: true,
                vr_error: Some("No VR headset is connected".to_owned()),
                ..GraphicsReport::default()
            }),
            "Last VR attempt failed: No VR headset is connected"
        );
    }
}
