mod about;
mod account;
mod appearance;
mod bound_rows;
mod butter_access;
mod controller_access;
mod discord_access;
mod general;
mod mangohud;
mod mods;
mod overlay;
mod privacy;
mod roblox_settings;
mod rosemary_options;
mod rosemary_runtime;
mod runtime;
mod session;
mod support;
mod updates;
mod vr;
mod vr_access;

use crate::state::{AppState, Client, Layout};
use crate::utils::{scrollable, show_only_while_roblox_is_selected, unfocus_on_outside_click};
use adw::prelude::*;
use appearance::appearance_section;
use general::general_section;
use gtk::glib;
use mods::mods_section;
use overlay::overlay_section;
use roblox_settings::roblox_settings_section;
use vr::vr_section;

const PROPERTIES_THAT_DECIDE_ROBLOX_SETTINGS_VISIBILITY: [&str; 2] =
    ["advanced-settings-visible", "selected-client"];

pub fn settings_page(state: &AppState) -> gtk::Widget {
    let stack = adw::ViewStack::new();
    stack.set_vexpand(true);

    stack.add_titled_with_icon(
        &scrollable(&general_section(state)),
        Some("general"),
        "General",
        "preferences-system-symbolic",
    );
    let roblox = stack.add_titled_with_icon(
        &scrollable(&roblox_settings_section(state)),
        Some("roblox"),
        "Roblox",
        "video-display-symbolic",
    );
    let mods = stack.add_titled_with_icon(
        &scrollable(&mods_section(state)),
        Some("mods"),
        "Mods",
        "application-x-addon-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&appearance_section(state)),
        Some("appearance"),
        "Appearance",
        "applications-graphics-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&overlay_section()),
        Some("overlay"),
        "Overlay",
        "video-display-symbolic",
    );
    // VR is deliberately the final navigation entry. Health, Backups and the
    // old Integration/Advanced pages below it were removed in this frontend.
    let vr = stack.add_titled_with_icon(
        &scrollable(&vr_section(state)),
        Some("vr"),
        "VR",
        "input-gaming-symbolic",
    );

    show_only_for_advanced_roblox_settings(&roblox, state);
    show_only_while_roblox_is_selected(&mods, state);
    show_only_while_roblox_is_selected(&vr, state);

    stack.set_hexpand(true);

    let sidebar = adw::ViewSwitcherSidebar::builder()
        .stack(&stack)
        .width_request(200)
        .build();
    let separator = gtk::Separator::new(gtk::Orientation::Vertical);

    // In the Modern shell the window already has a permanent main sidebar.
    // Showing a second settings sidebar would leave too little width for the
    // content, so the sub-navigation moves to a compact top switcher instead.
    let switcher = adw::ViewSwitcher::builder().stack(&stack).build();
    let switcher_bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    switcher_bar.add_css_class("toolbar");
    switcher_bar.set_halign(gtk::Align::Center);
    switcher_bar.set_margin_top(6);
    switcher_bar.set_margin_bottom(6);
    switcher_bar.append(&switcher);

    let content = adw::ToolbarView::new();
    content.set_hexpand(true);
    content.set_vexpand(true);
    content.add_top_bar(&switcher_bar);
    content.set_content(Some(&stack));

    let page = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    page.append(&sidebar);
    page.append(&separator);
    page.append(&content);
    unfocus_on_outside_click(&page);

    state.follow_properties(
        &["layout"],
        glib::clone!(
            #[weak]
            sidebar,
            #[weak]
            separator,
            #[weak]
            switcher_bar,
            move |state| {
                let modern = state.layout() == Layout::Modern;
                sidebar.set_visible(!modern);
                separator.set_visible(!modern);
                switcher_bar.set_visible(modern);
            }
        ),
    );

    page.upcast()
}

fn show_only_for_advanced_roblox_settings(page: &adw::ViewStackPage, state: &AppState) {
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROBLOX_SETTINGS_VISIBILITY,
        glib::clone!(
            #[weak]
            page,
            move |state| page.set_visible(
                state.advanced_settings_visible() && state.selected_client() == Client::Player
            )
        ),
    );
}
