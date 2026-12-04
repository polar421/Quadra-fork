use super::bound_rows::switch_row;
use super::vr_access::ask_for_vr_access_when_turned_on;
use crate::state::{AppState, VR_RENDER_SCALE_RANGE};
use adw::prelude::*;

const RENDER_SCALE_STEP: f64 = 5.0;

pub fn vr_section(state: &AppState) -> gtk::Box {
    let vr_row = switch_row(state, "vr", "Play in VR");
    state
        .bind_property("vr-status", &vr_row, "subtitle")
        .sync_create()
        .build();
    ask_for_vr_access_when_turned_on(&vr_row);

    let mirror_row = switch_row(state, "vr-mirror", "Show the game in its window too");
    mirror_row.set_subtitle("Mirrors what the headset shows into Roblox's window");

    let auto_row = switch_row(state, "vr-auto", "Automatic VR setup");
    auto_row.set_subtitle(
        "Uses OpenGL via Zink for a real VR session when it is usable, otherwise native OpenGL. \
         A connected headset alone does not change desktop rendering.",
    );

    let zink_row = switch_row(state, "vr-zink", "OpenGL on Vulkan (zink)");
    zink_row.set_subtitle("Runs Roblox's OpenGL renderer on Mesa's Vulkan driver");
    state
        .bind_property("vr-auto", &zink_row, "sensitive")
        .transform_to(|_, automatic: bool| Some(!automatic))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("VR")
        .description(
            "Plays Roblox on a headset through this computer's OpenXR runtime, \
             like SteamVR, WiVRn or Monado. VR always uses an OpenGL renderer; \
             Automatic VR setup chooses Zink only for a confirmed headset session.",
        )
        .build();
    group.add(&vr_row);
    for row in [
        mirror_row.upcast::<gtk::Widget>(),
        render_scale_row(state).upcast(),
        auto_row.upcast(),
        zink_row.upcast(),
    ] {
        state
            .bind_property("vr", &row, "sensitive")
            .sync_create()
            .build();
        group.add(&row);
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);

    section
}

fn render_scale_row(state: &AppState) -> adw::SpinRow {
    let row = adw::SpinRow::with_range(
        f64::from(*VR_RENDER_SCALE_RANGE.start()),
        f64::from(*VR_RENDER_SCALE_RANGE.end()),
        RENDER_SCALE_STEP,
    );
    row.set_title("Render scale (%)");
    row.set_subtitle("Percent of the headset's recommended resolution");

    state
        .bind_property("vr-render-scale", &row, "value")
        .transform_to(|_, scale: u32| Some(f64::from(scale)))
        .transform_from(|_, value: f64| Some(value.round() as u32))
        .bidirectional()
        .sync_create()
        .build();

    row
}
