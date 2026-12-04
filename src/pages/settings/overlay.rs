use crate::backend;
use adw::prelude::*;
use gtk::gio;
use gtk::glib;
use overlay_config::{
    AnimationStyle, Appearance, DockAnimation, DockPosition, Easing, OverlayPosition,
    OverlaySettings, OverlayThemeExport, ThemePreset, ThemeSettings, ToastAnimation, ToastStyle,
};
use std::cell::RefCell;
use std::rc::Rc;

struct PageState {
    settings: Rc<RefCell<OverlaySettings>>,
    status: gtk::Label,
    save_source: RefCell<Option<glib::SourceId>>,
    color_buttons: RefCell<Vec<(ColorSlot, gtk::ColorDialogButton)>>,
}

impl PageState {
    fn new(status: gtk::Label) -> Rc<Self> {
        Rc::new(Self {
            settings: Rc::new(RefCell::new(backend::overlay_settings())),
            status,
            save_source: RefCell::new(None),
            color_buttons: RefCell::new(Vec::new()),
        })
    }

    fn update(self: &Rc<Self>, change: impl FnOnce(&mut OverlaySettings)) {
        {
            let mut settings = self.settings.borrow_mut();
            change(&mut settings);
            settings.clamp();
        }
        self.sync_colors();
        self.schedule_save();
    }

    fn schedule_save(self: &Rc<Self>) {
        if let Some(previous) = self.save_source.borrow_mut().take() {
            previous.remove();
        }
        let state = self.clone();
        let source =
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                state.save_source.borrow_mut().take();
                state.save_now();
            });
        *self.save_source.borrow_mut() = Some(source);
    }

    fn save_now(&self) {
        match backend::apply_overlay_settings(&self.settings.borrow()) {
            Ok(()) => self.status.set_text("Saved. Running overlay reloaded."),
            Err(error) => self.status.set_text(&error),
        }
    }

    fn sync_colors(&self) {
        let settings = self.settings.borrow();
        for (slot, button) in self.color_buttons.borrow().iter() {
            set_button_color(button, slot.get(&settings.theme));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColorSlot {
    Panel,
    Card,
    Border,
    Text,
    SecondaryText,
    Accent,
    Button,
    ButtonHover,
    Dock,
    Notification,
    Shadow,
}

impl ColorSlot {
    const ALL: [ColorSlot; 11] = [
        ColorSlot::Panel,
        ColorSlot::Card,
        ColorSlot::Border,
        ColorSlot::Text,
        ColorSlot::SecondaryText,
        ColorSlot::Accent,
        ColorSlot::Button,
        ColorSlot::ButtonHover,
        ColorSlot::Dock,
        ColorSlot::Notification,
        ColorSlot::Shadow,
    ];

    fn label(self) -> &'static str {
        match self {
            ColorSlot::Panel => "Panel background",
            ColorSlot::Card => "Card background",
            ColorSlot::Border => "Border",
            ColorSlot::Text => "Text",
            ColorSlot::SecondaryText => "Secondary text",
            ColorSlot::Accent => "Accent",
            ColorSlot::Button => "Button",
            ColorSlot::ButtonHover => "Button hover",
            ColorSlot::Dock => "Dock",
            ColorSlot::Notification => "Notification",
            ColorSlot::Shadow => "Shadow",
        }
    }

    fn get(self, theme: &ThemeSettings) -> &str {
        match self {
            ColorSlot::Panel => &theme.panel,
            ColorSlot::Card => &theme.card,
            ColorSlot::Border => &theme.border,
            ColorSlot::Text => &theme.text,
            ColorSlot::SecondaryText => &theme.secondary_text,
            ColorSlot::Accent => &theme.accent,
            ColorSlot::Button => &theme.button,
            ColorSlot::ButtonHover => &theme.button_hover,
            ColorSlot::Dock => &theme.dock,
            ColorSlot::Notification => &theme.notification,
            ColorSlot::Shadow => &theme.shadow,
        }
    }

    fn set(self, theme: &mut ThemeSettings, value: String) {
        theme.preset = ThemePreset::Custom;
        match self {
            ColorSlot::Panel => theme.panel = value,
            ColorSlot::Card => theme.card = value,
            ColorSlot::Border => theme.border = value,
            ColorSlot::Text => theme.text = value,
            ColorSlot::SecondaryText => theme.secondary_text = value,
            ColorSlot::Accent => theme.accent = value,
            ColorSlot::Button => theme.button = value,
            ColorSlot::ButtonHover => theme.button_hover = value,
            ColorSlot::Dock => theme.dock = value,
            ColorSlot::Notification => theme.notification = value,
            ColorSlot::Shadow => theme.shadow = value,
        }
    }
}

pub fn overlay_section() -> gtk::Box {
    let status = gtk::Label::new(Some("Changes save automatically."));
    status.add_css_class("dim-label");
    status.set_xalign(0.0);
    status.set_wrap(true);
    let state = PageState::new(status.clone());

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&run_group(&state));
    section.append(&position_group(&state));
    section.append(&theme_group(&state));
    section.append(&appearance_group(&state));
    section.append(&dock_group(&state));
    section.append(&animation_group(&state));
    section.append(&toast_group(&state));
    section.append(&maintenance_group(&state, &status));
    section.append(&status);
    section
}

fn run_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let status_label = gtk::Label::new(Some("Checking…"));
    status_label.add_css_class("dim-label");
    let running = gtk::Button::with_label("Check status");
    running.connect_clicked(glib::clone!(
        #[weak]
        status_label,
        move |_| refresh_running(&status_label)
    ));
    let row = adw::ActionRow::builder()
        .title("Quadra overlay")
        .subtitle("A separate GTK 4 layer-surface process, above the game and below nothing else.")
        .build();
    row.add_suffix(&status_label);
    row.add_suffix(&running);

    let show = gtk::Button::with_label("Show overlay");
    show.add_css_class("suggested-action");
    let preview = gtk::Button::with_label("Preview with sample data");
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    buttons.set_valign(gtk::Align::Center);
    buttons.append(&show);
    buttons.append(&preview);
    let actions = adw::ActionRow::builder()
        .title("Open the overlay")
        .subtitle(
            "Show the running overlay or start it. Preview uses sample data in a second process.",
        )
        .build();
    actions.add_suffix(&buttons);

    show.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        status_label,
        move |_| {
            backend::open_overlay();
            state
                .status
                .set_text("Starting the overlay. The game keeps running underneath.");
            glib::timeout_add_seconds_local_once(1, move || refresh_running(&status_label));
        }
    ));
    preview.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        status_label,
        move |_| match backend::preview_overlay() {
            Ok("live") => {
                state.status.set_text(
                    "The live overlay is showing. Close it before opening a sample preview.",
                );
                refresh_running(&status_label);
            }
            Ok(_) => state
                .status
                .set_text("Opening a sample-data overlay preview."),
            Err(error) => state.status.set_text(&error),
        }
    ));

    let shortcut_entry = gtk::Entry::new();
    shortcut_entry.set_text(&state.settings.borrow().shortcut);
    shortcut_entry.set_width_chars(12);
    shortcut_entry.set_valign(gtk::Align::Center);
    let shortcut_apply = gtk::Button::with_label("Apply");
    let shortcut_buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    shortcut_buttons.set_valign(gtk::Align::Center);
    shortcut_buttons.append(&shortcut_entry);
    shortcut_buttons.append(&shortcut_apply);
    let shortcut_row = adw::ActionRow::builder()
        .title("Shortcut")
        .subtitle("Ctrl or Alt plus a letter. The KWin helper reads this value when installed.")
        .build();
    shortcut_row.add_suffix(&shortcut_buttons);
    shortcut_apply.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| {
            let text = shortcut_entry.text().to_string();
            match overlay_config::Shortcut::parse(&text).filter(overlay_config::Shortcut::is_safe) {
                Some(shortcut) => {
                    state.update(|settings| settings.shortcut = shortcut.to_string());
                    state.save_now();
                }
                None => state
                    .status
                    .set_text("Use a combination with Ctrl or Alt and a letter."),
            }
        }
    ));

    let script = gtk::Button::with_label("Install KWin helper");
    script.set_valign(gtk::Align::Center);
    let script_row = adw::ActionRow::builder()
        .title("Global shortcut")
        .subtitle("Installs a KWin script for the saved shortcut and display. Enable it in System Settings → KWin Scripts.")
        .build();
    script_row.add_suffix(&script);
    script.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        status_label,
        move |_| match backend::install_overlay_kwin_script() {
            Ok(path) => state.status.set_text(&format!(
                "KWin helper installed at {}. Enable Quadra Overlay in KWin Scripts.",
                path.display()
            )),
            Err(error) => state.status.set_text(&error),
        }
    ));

    let layer_note = adw::ActionRow::builder()
        .title("Wayland layer")
        .subtitle(
            "Uses zwlr_layer_shell_v1 through gtk4-layer-shell on KDE Plasma and wlroots. \
             X11 and GNOME Wayland use a normal GTK window fallback with a visible diagnostic.",
        )
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("Overlay")
        .description("The overlay has its own navigation, dock and settings panel. It does not use Quadra's layout presets.")
        .build();
    group.add(&row);
    group.add(&actions);
    group.add(&shortcut_row);
    group.add(&script_row);
    group.add(&layer_note);
    refresh_running(&status_label);
    group
}

fn refresh_running(status: &gtk::Label) {
    let running = backend::overlay_running();
    status.set_text(if running { "Running" } else { "Not running" });
}

fn position_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Position")
        .description("Anchors, margins and output are applied to the layer surface. Exclusive zone stays at 0, so the overlay never reserves desktop space.")
        .build();

    let settings = state.settings.borrow().clone();
    group.add(&combo_row(
        "Anchor",
        "Fill stretches across the output; the other anchors place the 1600×900 overlay.",
        OverlayPosition::ALL.map(OverlayPosition::label),
        OverlayPosition::ALL
            .iter()
            .position(|position| *position == settings.position)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| {
                state.update(|settings| {
                    settings.position = OverlayPosition::ALL[index as usize];
                });
            }
        ),
    ));

    let mut displays = vec!["Primary output".to_owned()];
    displays.extend(display_names());
    let selected = displays
        .iter()
        .position(|display| display == &settings.display)
        .unwrap_or(0) as u32;
    let display_names_snapshot = displays.clone();
    group.add(&combo_row(
        "Display",
        "The compositor chooses the primary output when this is left on Primary.",
        displays,
        selected,
        glib::clone!(
            #[weak]
            state,
            move |index| {
                let display = display_names_snapshot
                    .get(index as usize)
                    .filter(|display| display.as_str() != "Primary output")
                    .cloned()
                    .unwrap_or_default();
                state.update(|settings| settings.display = display);
            }
        ),
    ));
    group.add(&spin_row(
        "Horizontal margin",
        "Space between the anchored edge and the overlay.",
        0.0,
        800.0,
        1.0,
        settings.margin_x as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.margin_x = value as f32)
        ),
    ));
    group.add(&spin_row(
        "Vertical margin",
        "Space between the anchored edge and the overlay.",
        0.0,
        800.0,
        1.0,
        settings.margin_y as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.margin_y = value as f32)
        ),
    ));
    group
}

fn theme_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Overlay theme")
        .description("Independent from Quadra's main theme. Every built-in preset, including Fishstrap, is a GTK CSS palette.")
        .build();
    let settings = state.settings.borrow().clone();
    let presets = ThemePreset::ALL;
    group.add(&combo_row(
        "Preset",
        "Choosing a preset replaces the palette. Editing a colour switches to Custom.",
        presets.map(ThemePreset::label),
        presets
            .iter()
            .position(|preset| *preset == settings.theme.preset)
            .unwrap_or(1) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| {
                state.update(|settings| {
                    settings.theme = overlay_config::theme_preset(
                        ThemePreset::ALL[index as usize],
                        &settings.theme,
                    );
                });
            }
        ),
    ));

    for slot in ColorSlot::ALL {
        let button = gtk::ColorDialogButton::new(Some(gtk::ColorDialog::new()));
        button.set_valign(gtk::Align::Center);
        button.set_rgba(&parse_color(slot.get(&settings.theme)));
        button.connect_rgba_notify(glib::clone!(
            #[weak]
            state,
            move |button| {
                let value = color_to_hex(&button.rgba());
                if slot.get(&state.settings.borrow().theme) != value {
                    state.update(|settings| slot.set(&mut settings.theme, value));
                }
            }
        ));
        state
            .color_buttons
            .borrow_mut()
            .push((slot, button.clone()));
        let row = adw::ActionRow::builder().title(slot.label()).build();
        row.add_suffix(&button);
        group.add(&row);
    }
    group
}

fn appearance_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Appearance")
        .description("Transparent GTK surface with CSS-drawn panels, borders, rounded corners and shadows. Blur is not promised on compositors that cannot provide it.")
        .build();
    let settings = state.settings.borrow().clone();
    let appearance = &settings.appearance;
    group.add(&scale_row(
        "Panel opacity",
        "Higher values stay readable over bright games.",
        0.35,
        1.0,
        0.01,
        appearance.opacity as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.opacity = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Scale",
        "Scales the whole overlay, its panels and text.",
        0.8,
        1.4,
        0.01,
        appearance.scale as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.scale = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Corner radius",
        "Rounded panel corners drawn by GTK CSS.",
        0.0,
        20.0,
        1.0,
        appearance.corner_radius as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.corner_radius = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Border width",
        "A thin rim keeps panels legible over busy scenes.",
        0.0,
        4.0,
        0.5,
        appearance.border_width as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.border_width = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Border opacity",
        "Border strength independent of panel opacity.",
        0.0,
        1.0,
        0.01,
        appearance.border_opacity as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.border_opacity = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Text scale",
        "Only scales labels, not the rest of the panel.",
        0.85,
        1.25,
        0.01,
        appearance.text_scale as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.text_scale = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Header height",
        "Height of each panel's drag handle.",
        22.0,
        56.0,
        1.0,
        appearance.header_height as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.header_height = value as f32)
        ),
    ));
    group.add(&entry_row(
        "Font family",
        "Empty uses the bundled Inter and falls back for missing glyphs.",
        &appearance.font_family,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.appearance.font_family = value)
        ),
    ));
    group.add(&switch_row(
        "Panel shadows",
        "Draw a soft shadow around panels and the dock.",
        appearance.shadow,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.appearance.shadow = active)
        ),
    ));
    group.add(&switch_row(
        "Animations",
        "Enables the animation settings below. Reduced motion is respected separately.",
        appearance.animations,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.appearance.animations = active)
        ),
    ));
    group.add(&switch_row(
        "Acrylic",
        "Persisted for themes that use translucency. The overlay never depends on compositor blur.",
        appearance.acrylic,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.appearance.acrylic = active)
        ),
    ));
    group
}

fn dock_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Dock")
        .description("The always-available player bar. Its buttons mirror the overlay panels.")
        .build();
    let settings = state.settings.borrow().clone();
    let dock = &settings.dock;
    group.add(&switch_row(
        "Show dock",
        "Hide it to leave only the panel layout.",
        settings.dock_visible,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.dock_visible = active)
        ),
    ));
    group.add(&combo_row(
        "Dock side",
        "Top or bottom of the output.",
        DockPosition::ALL.map(DockPosition::label),
        DockPosition::ALL
            .iter()
            .position(|position| *position == dock.position)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| state
                .update(|settings| { settings.dock.position = DockPosition::ALL[index as usize] })
        ),
    ));
    group.add(&scale_row(
        "Dock opacity",
        "Background strength of the dock only.",
        0.2,
        1.0,
        0.01,
        dock.opacity as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.opacity = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Dock scale",
        "Scales icons, labels and spacing.",
        0.75,
        1.3,
        0.01,
        dock.scale as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.scale = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Dock radius",
        "Pill-shaped at the maximum.",
        0.0,
        999.0,
        1.0,
        dock.radius as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.radius = value as f32)
        ),
    ));
    group.add(&spin_row(
        "Dock width",
        "0 sizes the dock to its contents.",
        0.0,
        1200.0,
        1.0,
        dock.width as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.width = value as f32)
        ),
    ));
    group.add(&spin_row(
        "Dock height",
        "0 sizes the dock to its contents.",
        0.0,
        120.0,
        1.0,
        dock.height as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.height = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Icon size",
        "Dock button icon size before dock scale.",
        18.0,
        40.0,
        1.0,
        dock.icon_size as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.icon_size = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Spacing",
        "Gap between dock buttons.",
        2.0,
        24.0,
        1.0,
        dock.spacing as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.dock.spacing = value as f32)
        ),
    ));
    group
}

fn animation_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Motion")
        .description(
            "Motion runs only while the overlay is visible. Reduced motion keeps content static.",
        )
        .build();
    let settings = state.settings.borrow().clone();
    let animation = &settings.animation;
    group.add(&switch_row(
        "Enable animations",
        "Master switch for opening, closing and hover motion.",
        animation.enabled,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.enabled = active)
        ),
    ));
    group.add(&combo_row(
        "Opening style",
        "How panels enter when the overlay opens.",
        AnimationStyle::ALL.map(AnimationStyle::label),
        AnimationStyle::ALL
            .iter()
            .position(|style| *style == animation.open)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| state.update(|settings| {
                settings.animation.open = AnimationStyle::ALL[index as usize]
            })
        ),
    ));
    group.add(&combo_row(
        "Closing style",
        "How panels leave when the overlay hides.",
        AnimationStyle::ALL.map(AnimationStyle::label),
        AnimationStyle::ALL
            .iter()
            .position(|style| *style == animation.close)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| state.update(|settings| {
                settings.animation.close = AnimationStyle::ALL[index as usize]
            })
        ),
    ));
    group.add(&spin_row(
        "Duration",
        "Milliseconds for panel transitions.",
        40.0,
        900.0,
        10.0,
        animation.duration_ms as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.animation.duration_ms = value as u32)
        ),
    ));
    group.add(&combo_row(
        "Easing",
        "Curve used by panel transitions.",
        Easing::ALL.map(Easing::label),
        Easing::ALL
            .iter()
            .position(|easing| *easing == animation.easing)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| state
                .update(|settings| { settings.animation.easing = Easing::ALL[index as usize] })
        ),
    ));
    group.add(&switch_row(
        "Stagger panels",
        "Open panels one after another instead of together.",
        animation.stagger,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.stagger = active)
        ),
    ));
    group.add(&spin_row(
        "Stagger delay",
        "Milliseconds between panels.",
        0.0,
        120.0,
        5.0,
        animation.stagger_ms as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.animation.stagger_ms = value as u32)
        ),
    ));
    group.add(&combo_row(
        "Dock animation",
        "Dock entrance when showing the overlay.",
        DockAnimation::ALL.map(DockAnimation::label),
        DockAnimation::ALL
            .iter()
            .position(|animation| *animation == settings.animation.dock)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| state.update(|settings| {
                settings.animation.dock = DockAnimation::ALL[index as usize]
            })
        ),
    ));
    group.add(&switch_row(
        "Reduce motion",
        "Draw panels immediately; also honoured when the desktop asks for less motion.",
        animation.reduced_motion,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.reduced_motion = active)
        ),
    ));
    group.add(&switch_row(
        "Hover effects",
        "Highlight controls under the pointer.",
        animation.hover,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.hover = active)
        ),
    ));
    group.add(&switch_row(
        "Hover buttons",
        "Brighten dock and panel buttons.",
        animation.hover_buttons,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.hover_buttons = active)
        ),
    ));
    group.add(&switch_row(
        "Hover dock",
        "Lift the dock slightly when covered.",
        animation.hover_dock,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.hover_dock = active)
        ),
    ));
    group.add(&switch_row(
        "Hover notifications",
        "Highlight toasts under the pointer.",
        animation.hover_notifications,
        glib::clone!(
            #[weak]
            state,
            move |active| state.update(|settings| settings.animation.hover_notifications = active)
        ),
    ));
    group.add(&scale_row(
        "Hover intensity",
        "Strength of hover highlights.",
        0.0,
        1.5,
        0.01,
        animation.hover_intensity as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.animation.hover_intensity = value as f32)
        ),
    ));
    group
}

fn toast_group(state: &Rc<PageState>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Notifications")
        .description("Toasts for server changes, friends and hints.")
        .build();
    let settings = state.settings.borrow().clone();
    let toast = &settings.toast;
    group.add(&combo_row(
        "Style",
        "Corner toasts stay out of the play area.",
        ["Corner", "Floating"],
        if toast.style == ToastStyle::Corner {
            0
        } else {
            1
        },
        glib::clone!(
            #[weak]
            state,
            move |index| state.update(|settings| {
                settings.toast.style = if index == 0 {
                    ToastStyle::Corner
                } else {
                    ToastStyle::Floating
                }
            })
        ),
    ));
    group.add(&combo_row(
        "Animation",
        "Entrance style for notifications.",
        ToastAnimation::ALL.map(ToastAnimation::label),
        ToastAnimation::ALL
            .iter()
            .position(|animation| *animation == toast.animation)
            .unwrap_or(0) as u32,
        glib::clone!(
            #[weak]
            state,
            move |index| state.update(|settings| {
                settings.toast.animation = ToastAnimation::ALL[index as usize]
            })
        ),
    ));
    group.add(&spin_row(
        "Duration",
        "Seconds a notification stays on screen.",
        3.0,
        15.0,
        1.0,
        toast.duration_seconds as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.toast.duration_seconds = value as u32)
        ),
    ));
    group.add(&scale_row(
        "Opacity",
        "Toast background opacity.",
        0.35,
        1.0,
        0.01,
        toast.opacity as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.toast.opacity = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Scale",
        "Scales toast text and padding.",
        0.8,
        1.4,
        0.01,
        toast.scale as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.toast.scale = value as f32)
        ),
    ));
    group.add(&scale_row(
        "Corner radius",
        "Toast corner rounding.",
        0.0,
        20.0,
        1.0,
        toast.corner_radius as f64,
        glib::clone!(
            #[weak]
            state,
            move |value| state.update(|settings| settings.toast.corner_radius = value as f32)
        ),
    ));
    group
}

fn maintenance_group(state: &Rc<PageState>, status: &gtk::Label) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Maintenance")
        .description("Reset or move an overlay theme. Theme files contain colours, appearance, motion, dock and toast settings.")
        .build();

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    buttons.set_valign(gtk::Align::Center);
    let reset_panels = gtk::Button::with_label("Reset panels");
    let reset_theme = gtk::Button::with_label("Reset theme");
    let reset_all = gtk::Button::with_label("Reset all");
    let import = gtk::Button::with_label("Import…");
    let export = gtk::Button::with_label("Export…");
    for button in [&reset_panels, &reset_theme, &reset_all, &import, &export] {
        buttons.append(button);
    }
    let row = adw::ActionRow::builder()
        .title("Overlay settings")
        .subtitle("Reset actions keep the overlay process running; it reloads immediately.")
        .build();
    row.add_suffix(&buttons);

    reset_panels.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| {
            state.update(|settings| settings.restore_default_panels());
            state.save_now();
        }
    ));
    reset_theme.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| {
            state.update(|settings| {
                settings.theme = ThemeSettings::default();
                settings.appearance = Appearance::default();
                settings.animation = Default::default();
                settings.toast = Default::default();
            });
            state.save_now();
        }
    ));
    reset_all.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| {
            let shortcut = state.settings.borrow().shortcut.clone();
            *state.settings.borrow_mut() = OverlaySettings {
                shortcut,
                ..OverlaySettings::default()
            };
            state.sync_colors();
            state.save_now();
        }
    ));
    import.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        status,
        move |button| {
            let window = button.root().and_downcast::<gtk::Window>();
            let dialog = gtk::FileDialog::builder()
                .title("Import overlay theme")
                .modal(true)
                .build();
            let state = state.clone();
            dialog.open(window.as_ref(), gio::Cancellable::NONE, move |chosen| {
                let Some(path) = chosen.ok().and_then(|file| file.path()) else {
                    return;
                };
                match backend::read_overlay_theme(&path) {
                    Ok(theme) => {
                        state.update(|settings| theme.apply_to(settings));
                        state.save_now();
                        status.set_text("Imported the overlay theme.");
                    }
                    Err(error) => status.set_text(&error),
                }
            });
        }
    ));
    export.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        status,
        move |button| {
            let window = button.root().and_downcast::<gtk::Window>();
            let dialog = gtk::FileDialog::builder()
                .title("Export overlay theme")
                .initial_name("quadra-overlay-theme.toml")
                .modal(true)
                .build();
            let export = OverlayThemeExport::from_settings(&state.settings.borrow());
            dialog.save(window.as_ref(), gio::Cancellable::NONE, move |chosen| {
                let Some(path) = chosen.ok().and_then(|file| file.path()) else {
                    return;
                };
                match backend::export_overlay_theme(&path, &export) {
                    Ok(()) => status.set_text("Exported the overlay theme."),
                    Err(error) => status.set_text(&error),
                }
            });
        }
    ));
    group.add(&row);

    let footer = gtk::Label::new(Some(
        "The overlay runs as its own GTK process. The main window can close without stopping it, \
         and restarting Quadra never changes a running overlay's surface role.",
    ));
    footer.add_css_class("dim-label");
    footer.set_wrap(true);
    footer.set_xalign(0.0);
    group.add(&footer);
    group
}

fn combo_row(
    title: &str,
    subtitle: &str,
    labels: impl IntoIterator<Item = impl AsRef<str>>,
    selected: u32,
    change: impl Fn(u32) + 'static,
) -> adw::ComboRow {
    let labels: Vec<String> = labels
        .into_iter()
        .map(|label| label.as_ref().to_owned())
        .collect();
    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let row = adw::ComboRow::builder()
        .title(title)
        .subtitle(subtitle)
        .model(&gtk::StringList::new(&refs))
        .selected(selected)
        .build();
    row.connect_selected_notify(move |row| change(row.selected()));
    row
}

fn switch_row(
    title: &str,
    subtitle: &str,
    active: bool,
    change: impl Fn(bool) + 'static,
) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(title)
        .subtitle(subtitle)
        .active(active)
        .build();
    row.connect_active_notify(move |row| change(row.is_active()));
    row
}

fn scale_row(
    title: &str,
    subtitle: &str,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    change: impl Fn(f64) + 'static,
) -> adw::ActionRow {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, step);
    scale.set_value(value);
    scale.set_size_request(220, -1);
    scale.set_valign(gtk::Align::Center);
    scale.set_draw_value(true);
    scale.set_digits(if step < 1.0 { 2 } else { 0 });
    scale.connect_value_changed(move |scale| change(scale.value()));
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    row.add_suffix(&scale);
    row
}

fn spin_row(
    title: &str,
    subtitle: &str,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    change: impl Fn(f64) + 'static,
) -> adw::ActionRow {
    let spin = gtk::SpinButton::with_range(min, max, step);
    spin.set_value(value);
    spin.set_numeric(true);
    spin.set_valign(gtk::Align::Center);
    spin.connect_value_changed(move |spin| change(spin.value()));
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    row.add_suffix(&spin);
    row
}

fn entry_row(
    title: &str,
    subtitle: &str,
    value: &str,
    change: impl Fn(String) + 'static,
) -> adw::ActionRow {
    let entry = gtk::Entry::new();
    entry.set_text(value);
    entry.set_width_chars(18);
    entry.set_valign(gtk::Align::Center);
    entry.connect_changed(move |entry| change(entry.text().to_string()));
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    row.add_suffix(&entry);
    row
}

fn display_names() -> Vec<String> {
    let Some(display) = gtk::gdk::Display::default() else {
        return Vec::new();
    };
    let monitors = display.monitors();
    let mut names = Vec::new();
    for index in 0..monitors.n_items() {
        let Some(monitor) = monitors
            .item(index)
            .and_then(|item| item.downcast::<gtk::gdk::Monitor>().ok())
        else {
            continue;
        };
        if let Some(connector) = monitor.connector() {
            names.push(connector.to_string());
        } else if let Some(model) = monitor.model() {
            names.push(model.to_string());
        }
    }
    names
}

fn parse_color(value: &str) -> gtk::gdk::RGBA {
    gtk::gdk::RGBA::parse(value).unwrap_or_else(|_| gtk::gdk::RGBA::new(0.1, 0.1, 0.12, 1.0))
}

fn set_button_color(button: &gtk::ColorDialogButton, value: &str) {
    let color = parse_color(value);
    if color_to_hex(&button.rgba()) != color_to_hex(&color) {
        button.set_rgba(&color);
    }
}

fn color_to_hex(color: &gtk::gdk::RGBA) -> String {
    let alpha = (color.alpha() * 255.0).round() as u8;
    if alpha == 255 {
        format!(
            "#{:02x}{:02x}{:02x}",
            (color.red() * 255.0).round() as u8,
            (color.green() * 255.0).round() as u8,
            (color.blue() * 255.0).round() as u8
        )
    } else {
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            (color.red() * 255.0).round() as u8,
            (color.green() * 255.0).round() as u8,
            (color.blue() * 255.0).round() as u8,
            alpha
        )
    }
}
