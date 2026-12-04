use super::bound_rows::{choice_row, switch_row};
use crate::backend;
use crate::components::animated_background::{background_preview, effect_previews, preset_button};
use crate::state::{
    AppState, Availability, BACKGROUND_INTENSITY_RANGE, BACKGROUND_SPEED_RANGE, BackgroundEffect,
    BackgroundPreset, GraphicsCapabilities, Layout, Theme,
};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

pub fn appearance_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&layout_group(state));
    section.append(&theme_group(state));
    section.append(&background_group(state));
    section.append(&graphics_status_group(state));
    section
}

fn layout_group(state: &AppState) -> adw::PreferencesGroup {
    let layout_row = choice_row::<Layout>(state, "layout", "Layout");
    state
        .bind_property("layout", &layout_row, "subtitle")
        .transform_to(|_, layout: Layout| Some(layout.description()))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("Layout")
        .description(
            "Choose how Quadra arranges the shared Home, Servers and Settings pages. \
             The layout changes immediately and is remembered.",
        )
        .build();
    group.add(&layout_row);
    group
}

fn theme_group(state: &AppState) -> adw::PreferencesGroup {
    let theme_row = choice_row::<Theme>(state, "theme", "Theme");
    theme_row.set_subtitle("The window colours used behind the animated background.");

    let group = adw::PreferencesGroup::builder().title("Theme").build();
    group.add(&theme_row);
    group
}

fn background_group(state: &AppState) -> adw::PreferencesGroup {
    let effect_row =
        choice_row::<BackgroundEffect>(state, "background-effect", "Animated background");
    effect_row
        .set_subtitle("Seven GTK-drawn effects. None keeps the theme's grid or line backdrop.");

    let preview_row = adw::ActionRow::builder()
        .title("Live preview")
        .subtitle("The same renderer is used behind the main window.")
        .build();
    let preview = background_preview(state);
    preview.set_halign(gtk::Align::Center);
    preview.set_margin_top(8);
    preview.set_margin_bottom(8);
    preview_row.set_child(Some(&preview));

    let preset_row = adw::ActionRow::builder()
        .title("Presets")
        .subtitle("Set the effect, colours, intensity and speed in one click.")
        .build();
    let presets = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .max_children_per_line(5)
        .min_children_per_line(2)
        .margin_top(6)
        .margin_bottom(6)
        .build();
    for preset in BackgroundPreset::ALL {
        let button = preset_button(state, *preset);
        button.set_halign(gtk::Align::Center);
        presets.insert(&button, -1);
    }
    preset_row.set_child(Some(&presets));

    let primary_row = color_row(
        state,
        "background-primary",
        "Primary colour",
        "The main effect colour.",
    );
    let secondary_row = color_row(
        state,
        "background-secondary",
        "Secondary colour",
        "The shading and highlight colour.",
    );
    let intensity_row = scale_row(
        state,
        "background-intensity",
        "Intensity",
        "How strongly the effect covers the theme backdrop.",
        *BACKGROUND_INTENSITY_RANGE.start(),
        *BACKGROUND_INTENSITY_RANGE.end(),
        "%",
    );
    let speed_row = scale_row(
        state,
        "background-speed",
        "Speed",
        "Animation speed. The frame rate stays capped to save power.",
        *BACKGROUND_SPEED_RANGE.start(),
        *BACKGROUND_SPEED_RANGE.end(),
        "%",
    );
    let reduced_motion_row = switch_row(state, "background-reduced-motion", "Reduce motion");
    reduced_motion_row.set_subtitle(
        "Draws a still frame instead of animating. The system's animation setting is respected too.",
    );
    let pause_while_playing_row = switch_row(
        state,
        "background-pause-while-playing",
        "Pause while Roblox runs",
    );
    pause_while_playing_row.set_subtitle(
        "Keeps the animation from competing with the game. The last frame stays visible and \
         animating resumes when Roblox exits.",
    );

    let previews = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(10)
        .row_spacing(10)
        .max_children_per_line(4)
        .min_children_per_line(2)
        .homogeneous(true)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(12)
        .margin_end(12)
        .build();
    for effect in BackgroundEffect::ANIMATED {
        previews.insert(&effect_previews(state, *effect), -1);
    }

    let group = adw::PreferencesGroup::builder()
        .title("Animated background")
        .description(
            "Effects are drawn by GTK into a small texture, so they work without a WebView, \
             Iced or a separate GPU window. They pause when the window is hidden and redraw \
             only while the window is mapped.",
        )
        .build();
    group.add(&effect_row);
    group.add(&preview_row);
    group.add(&preset_row);
    group.add(&primary_row);
    group.add(&secondary_row);
    group.add(&intensity_row);
    group.add(&speed_row);
    group.add(&reduced_motion_row);
    group.add(&pause_while_playing_row);

    let previews_row = adw::ActionRow::builder()
        .title("Effect previews")
        .subtitle("Static previews; the selected effect animates in the live preview and window.")
        .build();
    group.add(&previews_row);
    group.add(&previews);
    group
}

fn color_row(
    state: &AppState,
    property: &'static str,
    title: &str,
    subtitle: &str,
) -> adw::ActionRow {
    let button = gtk::ColorDialogButton::new(Some(gtk::ColorDialog::new()));
    button.set_valign(gtk::Align::Center);
    set_button_color(&button, &state.property::<String>(property));

    button.connect_rgba_notify(glib::clone!(
        #[weak]
        state,
        #[weak]
        button,
        move |_| {
            let value = color_to_hex(&button.rgba());
            if state.property::<String>(property) != value {
                state.set_property(property, value);
            }
        }
    ));

    state.connect_notify_local(
        Some(property),
        glib::clone!(
            #[weak]
            button,
            move |state, _| set_button_color(&button, &state.property::<String>(property))
        ),
    );

    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    row.add_suffix(&button);
    row
}

fn set_button_color(button: &gtk::ColorDialogButton, value: &str) {
    if let Ok(color) = gtk::gdk::RGBA::parse(value)
        && color_to_hex(&button.rgba()) != color_to_hex(&color)
    {
        button.set_rgba(&color);
    }
}

fn color_to_hex(color: &gtk::gdk::RGBA) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (color.red() * 255.0).round() as u8,
        (color.green() * 255.0).round() as u8,
        (color.blue() * 255.0).round() as u8
    )
}

fn scale_row(
    state: &AppState,
    property: &'static str,
    title: &str,
    subtitle: &str,
    minimum: u32,
    maximum: u32,
    suffix: &'static str,
) -> adw::ActionRow {
    let scale = gtk::Scale::builder()
        .orientation(gtk::Orientation::Horizontal)
        .digits(0)
        .draw_value(false)
        .width_request(180)
        .valign(gtk::Align::Center)
        .build();
    scale.set_range(f64::from(minimum), f64::from(maximum));
    scale.set_increments(1.0, 5.0);
    scale.set_value(f64::from(state.property::<u32>(property)));

    let value = gtk::Label::builder()
        .label(format!("{} {suffix}", state.property::<u32>(property)))
        .width_chars(5)
        .halign(gtk::Align::End)
        .css_classes(["dim-label", "numeric"])
        .valign(gtk::Align::Center)
        .build();

    let is_updating = Rc::new(Cell::new(false));
    scale.connect_value_changed(glib::clone!(
        #[weak]
        state,
        #[weak]
        value,
        #[strong]
        is_updating,
        move |scale| {
            if is_updating.get() {
                return;
            }
            let new_value = scale.value().round() as u32;
            if state.property::<u32>(property) != new_value {
                state.set_property(property, new_value);
            }
            value.set_label(&format!("{new_value} {suffix}"));
        }
    ));

    state.connect_notify_local(
        Some(property),
        glib::clone!(
            #[weak]
            scale,
            #[weak]
            value,
            #[strong]
            is_updating,
            move |state, _| {
                let new_value = state.property::<u32>(property);
                is_updating.set(true);
                scale.set_value(f64::from(new_value));
                is_updating.set(false);
                value.set_label(&format!("{new_value} {suffix}"));
            }
        ),
    );

    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    let controls = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    controls.set_valign(gtk::Align::Center);
    controls.append(&scale);
    controls.append(&value);
    row.add_suffix(&controls);
    row
}

fn graphics_status_group(state: &AppState) -> adw::PreferencesGroup {
    let report_row = adw::ActionRow::builder()
        .title("What Automatic chooses")
        .subtitle(report_text(state))
        .build();
    state.connect_notify_local(
        Some("graphics-report"),
        glib::clone!(
            #[weak]
            report_row,
            move |state, _| report_row.set_subtitle(&report_text(state))
        ),
    );

    let vr_row = adw::ActionRow::builder()
        .title("VR launch check")
        .subtitle(vr_text(state))
        .build();
    state.connect_notify_local(
        Some("graphics-report"),
        glib::clone!(
            #[weak]
            vr_row,
            move |state, _| vr_row.set_subtitle(&vr_text(state))
        ),
    );

    let vulkan_row = capability_row(
        state,
        "Vulkan",
        "Native Metal renderer. Preferred for desktop launches.",
        |capabilities| {
            detail(
                &capabilities.vulkan,
                &[&capabilities.vulkan_device, &capabilities.vulkan_version],
            )
        },
    );
    let opengl_row = capability_row(
        state,
        "Native OpenGL",
        "The fallback when Vulkan or Zink cannot be used.",
        |capabilities| detail(&capabilities.opengl, &[&capabilities.opengl_renderer]),
    );
    let zink_row = capability_row(
        state,
        "OpenGL via Zink",
        "Used for an actual VR launch when Mesa Zink is usable.",
        |capabilities| detail(&capabilities.zink, &[&capabilities.zink_renderer]),
    );

    let check_row = adw::ActionRow::builder()
        .title("Hardware check")
        .subtitle("Probes Vulkan, OpenGL and Mesa Zink without starting Roblox.")
        .build();
    let check_button = gtk::Button::with_label("Check again");
    check_button.set_valign(gtk::Align::Center);
    check_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| backend::redetect_graphics(&state)
    ));
    check_row.add_suffix(&check_button);

    let group = adw::PreferencesGroup::builder()
        .title("Automatic graphics")
        .description(
            "Automatic uses native Vulkan for a desktop launch. Only a successfully prepared \
             OpenXR session counts as a VR launch; then Vulkan plus Mesa Zink is used, with \
             native OpenGL as the fallback. A connected headset alone does not trigger Zink.",
        )
        .build();
    group.add(&report_row);
    group.add(&vr_row);
    group.add(&vulkan_row);
    group.add(&opengl_row);
    group.add(&zink_row);
    group.add(&check_row);
    group
}

fn capability_row(
    state: &AppState,
    title: &str,
    description: &str,
    text: impl Fn(&GraphicsCapabilities) -> String + 'static,
) -> adw::ActionRow {
    let text = std::rc::Rc::new(text);
    let description = description.to_owned();
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(description.clone())
        .build();
    let initial = text(&state.graphics_capabilities());
    row.set_subtitle(&format!("{description} · {initial}"));
    state.connect_notify_local(
        Some("graphics-capabilities"),
        glib::clone!(
            #[weak]
            row,
            #[strong]
            text,
            #[strong]
            description,
            move |state, _| {
                let capabilities = state.graphics_capabilities();
                row.set_subtitle(&format!("{description} · {}", text(&capabilities)));
            }
        ),
    );
    row
}

fn capability_text(availability: &Availability) -> String {
    availability.status()
}

fn detail(availability: &Availability, extra: &[&String]) -> String {
    let details: Vec<&str> = extra
        .iter()
        .map(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .collect();
    if details.is_empty() {
        capability_text(availability)
    } else {
        format!(
            "{} · {}",
            capability_text(availability),
            details.join(" · ")
        )
    }
}

fn report_text(state: &AppState) -> String {
    let report = state.graphics_report();
    format!("{} — {}", report.summary(), report.reason())
}

fn vr_text(state: &AppState) -> String {
    state.graphics_report().vr_status_label()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_round_trip_as_lowercase_hex() {
        let color = gtk::gdk::RGBA::parse("#6C8CFF").unwrap();
        assert_eq!(color_to_hex(&color), "#6c8cff");
    }

    #[test]
    fn capability_details_leave_out_empty_probe_values() {
        let available = Availability::Available;
        assert_eq!(
            detail(&available, &[&String::new(), &String::new()]),
            "Available"
        );
        assert_eq!(
            detail(&available, &[&"GPU".to_owned(), &"1.3.0".to_owned()]),
            "Available · GPU · 1.3.0"
        );
    }
}
