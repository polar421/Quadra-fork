use super::bound_rows::{
    choice_row, choice_row_when, choice_with_options, switch_row, switch_row_when,
};
use super::controller_access::controller_access_row;
use super::mangohud::mangohud_row;
use super::{Settings, SettingsMessage};
use crate::backend;
use crate::components::preferences::{preference_group, preference_row};
use crate::components::style::{self, Look};
use crate::quadra::Message;
use crate::state::{
    AppState, Availability, CommandKey, GraphicsCapabilities, GraphicsReport, Renderer,
    USE_MONITOR_REFRESH_RATE,
};
use iced::Element;
use iced::widget::{text, text_input};

const REFRESH_RATE_INPUT_WIDTH: f32 = 140.0;

pub fn graphics_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let renderer = state.renderer();
    let capabilities = state.detected_graphics_capabilities();
    let report = state.graphics_report();
    let options = capabilities.renderer_options(renderer);

    preference_group(look)
        .title("Graphics")
        .description(
            "How Roblox draws. Automatic checks this computer's graphics support \
             and follows the VR or desktop launch mode.",
        )
        .push(
            preference_row(look, "Graphics API")
                .subtitle(renderer_subtitle(renderer, &capabilities))
                .suffix(choice_with_options(
                    look,
                    renderer,
                    options,
                    |state, renderer| state.set_renderer(renderer),
                )),
        )
        .push(last_launch_row(renderer, &report, look))
        .push(
            choice_row_when(
                look,
                "Vulkan presentation mode",
                state.presentation_mode(),
                |state, mode| state.set_presentation_mode(mode),
                matches!(renderer, Renderer::Automatic | Renderer::Metal),
            )
            .subtitle("Used whenever a launch selects Vulkan. Immediate turns V-Sync off."),
        )
        .push(
            choice_row_when(
                look,
                "OpenGL swap interval",
                state.opengl_swap_interval(),
                |state, interval| state.set_opengl_swap_interval(interval),
                matches!(
                    renderer,
                    Renderer::Automatic | Renderer::OpenGl | Renderer::Zink
                ),
            )
            .subtitle("Used whenever a launch selects OpenGL or Zink."),
        )
        .push(refresh_rate_row(settings, state, look))
        .push(mangohud_row(state, look))
        .into()
}

pub fn graphics_details_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let capabilities = state.detected_graphics_capabilities();
    let report = state.graphics_report();
    let gpu = if capabilities.vulkan_device.is_empty() {
        "Not detected".to_owned()
    } else {
        capabilities.vulkan_device.clone()
    };

    preference_group(look)
        .title("Graphics details")
        .description("Detected values, cached briefly and refreshed when Quadra starts.")
        .push(detail_row(look, "Vulkan", capabilities.vulkan.status()))
        .push(detail_row(look, "Graphics card", gpu))
        .push_maybe(value_row(
            look,
            "Vulkan version",
            &capabilities.vulkan_version,
        ))
        .push_maybe(value_row(
            look,
            "Vulkan driver",
            &capabilities.vulkan_driver,
        ))
        .push_maybe(value_row(look, "Vulkan devices", &capabilities.vulkan_note))
        .push(detail_row(look, "OpenGL", capabilities.opengl.status()))
        .push_maybe(value_row(
            look,
            "OpenGL renderer",
            &capabilities.opengl_renderer,
        ))
        .push_maybe(value_row(
            look,
            "OpenGL version",
            &capabilities.opengl_version,
        ))
        .push_maybe(
            capabilities
                .opengl_egl_vendor
                .as_deref()
                .map(|vendor| detail_row(look, "OpenGL EGL vendor", vendor.to_owned())),
        )
        .push(detail_row(look, "Zink", capabilities.zink.status()))
        .push_maybe(value_row(
            look,
            "Zink renderer",
            &capabilities.zink_renderer,
        ))
        .push_maybe(value_row(
            look,
            "Zink OpenGL version",
            &capabilities.zink_version,
        ))
        .push_maybe(
            capabilities
                .zink_egl_vendor
                .as_deref()
                .map(|vendor| detail_row(look, "EGL vendor", vendor.to_owned())),
        )
        .push(detail_row(look, "Backend used", report.summary()))
        .push_maybe(
            (report.vr_requested || report.vr_active)
                .then(|| detail_row(look, "VR status", report.vr_status_label())),
        )
        .push_maybe(
            (report.backend.is_some() || report.fallback.is_some())
                .then(|| detail_row(look, "Selection reason", report.reason())),
        )
        .push(detail_row(
            look,
            "Roblox graphics started",
            if state.roblox_graphics_started() {
                "Yes".to_owned()
            } else {
                "Not yet".to_owned()
            },
        ))
        .into()
}

fn last_launch_row<'a>(
    renderer: Renderer,
    report: &GraphicsReport,
    look: Look,
) -> Element<'a, Message> {
    let title = launch_status_title(renderer, report);
    let subtitle = launch_status_reason(renderer, report);
    let status = launch_status_summary(report);

    preference_row(look, title)
        .subtitle(subtitle)
        .suffix(text(status).font(look.mono).size(look.sized(12.0)))
        .into()
}

fn launch_status_title(renderer: Renderer, report: &GraphicsReport) -> &'static str {
    if renderer != report.requested {
        return "Last launch";
    }
    if report.vr_error.is_some() {
        return if renderer == Renderer::Automatic {
            "Automatic — VR unavailable"
        } else {
            "Last launch"
        };
    }
    let automatic = renderer == Renderer::Automatic;
    let attempted = report.backend.is_some() || report.fallback.is_some();
    match (automatic, attempted, report.vr_active) {
        (true, false, _) => "Automatic",
        (true, true, true) => "Automatic — VR launch",
        (true, true, false) => "Automatic — desktop launch",
        (false, false, _) => "Last launch",
        (false, true, true) => "Last VR launch",
        (false, true, false) => "Last desktop launch",
    }
}

fn launch_status_reason(renderer: Renderer, report: &GraphicsReport) -> String {
    if let Some(error) = &report.vr_error {
        return format!("VR couldn't start, so Roblox used the desktop graphics path. {error}");
    }
    match report.backend {
        Some(_) if renderer == report.requested => report.reason(),
        Some(_) => format!(
            "The saved setting changed; it applies to the next launch. {}",
            report.reason()
        ),
        None if report.fallback.is_some() => report.reason(),
        None if renderer == Renderer::Automatic => {
            "No launch yet. The first launch will check Vulkan, OpenGL and Mesa Zink before choosing."
                .to_owned()
        }
        None => "No launch yet.".to_owned(),
    }
}

fn launch_status_summary(report: &GraphicsReport) -> String {
    match report.backend {
        Some(_) => report.summary(),
        None if report.fallback.is_some() => "No usable renderer".to_owned(),
        None => "Not selected yet".to_owned(),
    }
}

fn renderer_subtitle(renderer: Renderer, capabilities: &GraphicsCapabilities) -> String {
    match renderer {
        Renderer::Metal if capabilities.vulkan == Availability::Unknown => format!(
            "{} Checking Vulkan support for this computer.",
            renderer.explanation()
        ),
        Renderer::Metal if !capabilities.vulkan_available() => format!(
            "{} Vulkan isn't available right now, so launches fall back.",
            renderer.explanation()
        ),
        Renderer::OpenGl if capabilities.opengl == Availability::Unknown => format!(
            "{} Checking native OpenGL support for this computer.",
            renderer.explanation()
        ),
        Renderer::OpenGl if !capabilities.opengl_available() => format!(
            "{} Native OpenGL's probe failed ({}), but your manual choice is still used.",
            renderer.explanation(),
            capabilities.opengl.reason().unwrap_or("not available")
        ),
        Renderer::Zink if capabilities.zink == Availability::Unknown => format!(
            "{} Checking Zink support for this computer.",
            renderer.explanation()
        ),
        Renderer::Zink if !capabilities.zink_available() => format!(
            "{} Zink isn't available right now, so a launch falls back or is refused.",
            renderer.explanation()
        ),
        _ => renderer.explanation().to_owned(),
    }
}

fn detail_row<'a>(look: Look, title: &'a str, value: String) -> Element<'a, Message> {
    preference_row(look, title).subtitle(value).into()
}

fn value_row<'a>(look: Look, title: &'a str, value: &str) -> Option<Element<'a, Message>> {
    (!value.is_empty()).then(|| detail_row(look, title, value.to_owned()))
}

pub fn input_group<'a>(settings: &Settings, state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Input & windows")
        .description("Rosemary options for the keyboard, mouse and window.")
        .push(
            choice_row(look, "Title bar", state.title_bar(), |state, title_bar| {
                state.set_title_bar(title_bar)
            })
            .subtitle("Mac-style shows Roblox's menus inside the title bar."),
        )
        .push(
            switch_row(
                look,
                "Show Roblox's menus",
                state.show_menu_bar(),
                |state, on| state.set_show_menu_bar(on),
            )
            .subtitle(
                "The Roblox, Edit and Window menus. Their shortcuts keep working when hidden.",
            ),
        )
        .push(
            choice_row(look, "Command key", state.command_key(), |state, key| {
                state.set_command_key(key)
            })
            .subtitle("The key Roblox sees as ⌘ Command."),
        )
        .push(
            switch_row_when(
                look,
                "Ctrl for editing shortcuts",
                state.ctrl_for_edit_shortcuts(),
                |state, on| state.set_ctrl_for_edit_shortcuts(on),
                state.command_key() != CommandKey::Ctrl,
            )
            .subtitle("Ctrl+A, C, V, X, Y and Z act as their ⌘ Command versions."),
        )
        .push(
            switch_row(
                look,
                "Plain Ctrl+click",
                state.plain_ctrl_click(),
                |state, on| state.set_plain_ctrl_click(on),
            )
            .subtitle("Treat Ctrl+left click as a left click instead of a right click."),
        )
        .push(
            switch_row_when(
                look,
                "Open web pages in a separate window",
                state.web_window(),
                |state, on| state.set_web_window(on),
                backend::web_window_is_installed(),
            )
            .subtitle(if backend::web_window_is_installed() {
                "Try this if Roblox's web pages are blank or freeze. Works with Quadra's Rosemary."
            } else {
                "This build of Quadra doesn't include the web page window."
            }),
        )
        .push_maybe(controller_access_row(settings.allows_controllers, look))
        .into()
}

fn refresh_rate_row<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let shown = settings
        .invalid_refresh_rate
        .clone()
        .unwrap_or_else(|| refresh_rate_as_text(state.refresh_rate()));

    let input = text_input("The monitor's", &shown)
        .font(look.font)
        .size(look.sized(14.0))
        .width(REFRESH_RATE_INPUT_WIDTH)
        .padding([6, 10])
        .style(style::input(look, settings.invalid_refresh_rate.is_none()))
        .on_input(|text| Message::Settings(SettingsMessage::RefreshRateChanged(text)));

    preference_row(look, "Refresh rate (Hz)")
        .subtitle("The refresh rate Roblox is told the display has. Default's to the monitor's refresh rate.")
        .suffix(input)
        .into()
}

fn refresh_rate_as_text(rate: u32) -> String {
    if rate == USE_MONITOR_REFRESH_RATE {
        String::new()
    } else {
        rate.to_string()
    }
}

pub fn refresh_rate_from_text(text: &str) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() {
        Some(USE_MONITOR_REFRESH_RATE)
    } else {
        text.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::GraphicsBackend;

    #[test]
    fn automatic_status_names_the_launch_and_explains_the_choice() {
        let vr = GraphicsReport {
            vr_active: true,
            backend: Some(GraphicsBackend::Zink),
            ..GraphicsReport::default()
        };
        assert_eq!(
            launch_status_title(Renderer::Automatic, &vr),
            "Automatic — VR launch"
        );
        assert!(launch_status_reason(Renderer::Automatic, &vr).contains("VR launch"));
        assert_eq!(launch_status_summary(&vr), "OpenGL via Zink");

        let desktop = GraphicsReport {
            backend: Some(GraphicsBackend::Vulkan),
            ..GraphicsReport::default()
        };
        assert_eq!(
            launch_status_title(Renderer::Automatic, &desktop),
            "Automatic — desktop launch"
        );
        assert!(launch_status_reason(Renderer::Automatic, &desktop).contains("Desktop launch"));
        assert_eq!(launch_status_summary(&desktop), "Vulkan");
    }

    #[test]
    fn automatic_status_does_not_claim_a_renderer_before_a_launch() {
        let report = GraphicsReport::default();
        assert_eq!(
            launch_status_title(Renderer::Automatic, &report),
            "Automatic"
        );
        assert!(launch_status_reason(Renderer::Automatic, &report).contains("No launch yet"));
        assert_eq!(launch_status_summary(&report), "Not selected yet");
    }

    #[test]
    fn automatic_status_does_not_apply_an_old_launch_to_a_new_setting() {
        let report = GraphicsReport {
            requested: Renderer::Metal,
            backend: Some(GraphicsBackend::Vulkan),
            ..GraphicsReport::default()
        };
        assert_eq!(
            launch_status_title(Renderer::Automatic, &report),
            "Last launch"
        );
        assert!(
            launch_status_reason(Renderer::Automatic, &report)
                .contains("applies to the next launch")
        );
    }

    #[test]
    fn automatic_status_shows_a_failed_vr_attempt() {
        let report = GraphicsReport {
            requested: Renderer::Automatic,
            vr_requested: true,
            backend: Some(GraphicsBackend::Vulkan),
            vr_error: Some("No VR headset is connected".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(
            launch_status_title(Renderer::Automatic, &report),
            "Automatic — VR unavailable"
        );
        assert!(
            launch_status_reason(Renderer::Automatic, &report)
                .contains("No VR headset is connected")
        );
    }

    #[test]
    fn automatic_status_reports_when_no_renderer_was_usable() {
        let report = GraphicsReport {
            fallback: Some("Vulkan is unavailable. Native OpenGL is also unavailable.".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(
            launch_status_title(Renderer::Automatic, &report),
            "Automatic — desktop launch"
        );
        assert_eq!(launch_status_summary(&report), "No usable renderer");
        assert!(launch_status_reason(Renderer::Automatic, &report).contains("Native OpenGL"));
    }

    #[test]
    fn automatic_status_shows_a_fallback_reason() {
        let report = GraphicsReport {
            vr_active: true,
            backend: Some(GraphicsBackend::OpenGl),
            fallback: Some("Zink is missing".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(
            launch_status_reason(Renderer::Automatic, &report),
            "Zink is missing"
        );
        assert!(launch_status_summary(&report).contains("fallback: Zink is missing"));
    }
}
