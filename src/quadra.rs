use crate::backend::{self, LaunchRequest};
use crate::components::animated_background::animated_background;
use crate::components::close_roblox_dialog::confirm_closing_roblox;
use crate::components::error_dialog::show_errors_from;
use crate::components::grid_backdrop::grid_backdrop;
use crate::components::header::bar;
use crate::components::launch_window::launch_window;
use crate::components::line_field_backdrop::line_field_backdrop;
use crate::components::play_action::PlayAction;
use crate::components::tray::{TrayIcon, TrayRequest};
use crate::components::update_banner::update_banner;
use crate::pages::home::home_page;
use crate::pages::servers::servers_page;
use crate::pages::settings::settings_page;
use crate::state::{AppState, LaunchMode, Layout};
use crate::utils::show_only_while_roblox_is_selected;
use adw::{
    Application, ApplicationWindow, HeaderBar, ToolbarView, ViewStack, ViewSwitcherBar,
    ViewSwitcherSidebar, WindowTitle, prelude::*,
};
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_STAYING_OPEN: [&str; 5] = [
    "busy",
    "running",
    "run-in-background",
    "launch-mode",
    "hide-launcher-while-playing",
];
const PROPERTIES_THAT_DECIDE_TRAY_ICON: [&str; 2] = ["run-in-background", "launch-mode"];

#[derive(Clone, Copy)]
enum Page {
    Home,
    Servers,
    Settings,
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Servers => "servers",
            Self::Settings => "settings",
        }
    }
}

pub struct Quadra {
    app: Application,
    state: AppState,
    window: ApplicationWindow,
    launch_window: ApplicationWindow,
    pages: ViewStack,
    content: gtk::Box,
    tray_icon: RefCell<Option<TrayIcon>>,
    launched_directly: Cell<bool>,
    quits_once_roblox_exits: Cell<bool>,
}

impl Quadra {
    pub fn start(app: &Application, state: &AppState) -> Rc<Self> {
        let pages = pages(state);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.set_hexpand(true);
        content.set_vexpand(true);
        let window = window(app, state, &content);
        let quadra = Rc::new(Self {
            app: app.clone(),
            state: state.clone(),
            window,
            launch_window: launch_window(app, state),
            pages,
            content,
            tray_icon: RefCell::new(None),
            launched_directly: Cell::new(false),
            quits_once_roblox_exits: Cell::new(false),
        });

        quadra.window.connect_visible_notify(glib::clone!(
            #[weak]
            quadra,
            move |_| quadra.quit_if_nothing_keeps_it_open()
        ));
        quadra.window.connect_close_request(glib::clone!(
            #[weak]
            quadra,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_| quadra.close_window()
        ));
        state.connect_running_notify(glib::clone!(
            #[weak]
            quadra,
            move |_| quadra.adjust_window_to_running_roblox()
        ));
        state.connect_properties_notify(
            &PROPERTIES_THAT_DECIDE_STAYING_OPEN,
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.quit_if_nothing_keeps_it_open()
            ),
        );
        state.follow_properties(
            &PROPERTIES_THAT_DECIDE_TRAY_ICON,
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.show_tray_icon_when_wanted()
            ),
        );
        state.follow_properties(
            &["layout"],
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.apply_layout()
            ),
        );
        quadra.apply_layout();

        quadra
    }

    fn apply_layout(&self) {
        // The page stack is shared by all three shells. Detach it from the old
        // shell before clearing the host, otherwise GTK would try to parent it
        // twice when the new shell is built.
        self.pages.unparent();
        while let Some(child) = self.content.first_child() {
            self.content.remove(&child);
        }
        let shell = match self.state.layout() {
            Layout::Quadra => self.quadra_shell(),
            Layout::Bootstrapper => self.bootstrapper_shell(),
            Layout::Modern => self.modern_shell(),
        };
        self.content.append(&shell);
    }

    fn quadra_shell(&self) -> gtk::Widget {
        let toolbar = ToolbarView::new();
        toolbar.set_vexpand(true);
        toolbar.add_top_bar(&bar(&self.pages));
        toolbar.add_top_bar(&update_banner(&self.state));
        toolbar.set_content(Some(&self.pages));
        self.with_backdrop(&toolbar)
    }

    fn bootstrapper_shell(&self) -> gtk::Widget {
        let header = HeaderBar::new();
        header.add_css_class("app-header");
        header.set_title_widget(Some(&WindowTitle::new("Quadra", "Bootstrapper")));

        let toolbar = ToolbarView::new();
        toolbar.set_vexpand(true);
        toolbar.add_top_bar(&header);
        toolbar.add_top_bar(&update_banner(&self.state));
        toolbar.set_content(Some(&self.pages));

        let switcher = ViewSwitcherBar::builder()
            .stack(&self.pages)
            .reveal(true)
            .build();
        toolbar.add_bottom_bar(&switcher);
        self.with_backdrop(&toolbar)
    }

    fn modern_shell(&self) -> gtk::Widget {
        let sidebar = ViewSwitcherSidebar::builder()
            .stack(&self.pages)
            .width_request(220)
            .build();

        let header = HeaderBar::new();
        header.set_title_widget(Some(&WindowTitle::new("Quadra", "Modern")));

        let toolbar = ToolbarView::new();
        toolbar.set_hexpand(true);
        toolbar.set_vexpand(true);
        toolbar.add_top_bar(&header);
        toolbar.add_top_bar(&update_banner(&self.state));
        toolbar.set_content(Some(&self.pages));

        let columns = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        columns.append(&sidebar);
        columns.append(&gtk::Separator::new(gtk::Orientation::Vertical));
        columns.append(&toolbar);
        self.with_backdrop(&columns)
    }

    fn with_backdrop(&self, content: &impl IsA<gtk::Widget>) -> gtk::Widget {
        let backdrop = gtk::Overlay::builder()
            .child(&grid_backdrop(&self.state))
            .build();
        backdrop.add_overlay(&animated_background(&self.state));
        backdrop.add_overlay(&line_field_backdrop(&self.state));
        backdrop.add_overlay(content);
        backdrop.set_measure_overlay(content, true);
        backdrop.upcast()
    }

    pub fn activate(&self) {
        if self.state.launch_mode() == LaunchMode::LaunchRoblox {
            self.launch_directly(LaunchRequest::Roblox { link: None });
        } else {
            self.show(Page::Home);
        }
    }

    pub fn launch_directly(&self, request: LaunchRequest) {
        if backend::finish_sign_in(&self.state, &request) {
            return;
        }
        if self.state.running() || self.state.busy() {
            self.show(Page::Home);
            return;
        }

        self.launched_directly.set(true);
        self.state.set_selected_client(request.client());
        backend::launch(&self.state, request);
        if self.state.busy() {
            self.launch_window.present();
        }
    }

    fn show(&self, page: Page) {
        self.launched_directly.set(false);
        self.pages.set_visible_child_name(page.name());
        self.window.present();
    }

    fn handle(self: &Rc<Self>, request: TrayRequest) {
        match request {
            TrayRequest::OpenHome => self.show(Page::Home),
            TrayRequest::OpenSettings => self.show(Page::Settings),
            TrayRequest::PerformPlayAction => {
                let action = PlayAction::for_client(&self.state, self.state.current_client());
                if action.is_available(&self.state) {
                    action.perform(&self.state);
                }
            }
            TrayRequest::Quit => self.confirm_quit(),
        }
    }

    fn close_window(self: &Rc<Self>) -> glib::Propagation {
        if self.state.running() && !self.should_keep_running_without_window() {
            self.confirm_quit();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    }

    fn confirm_quit(self: &Rc<Self>) {
        if !self.state.running() {
            self.app.quit();
            return;
        }
        self.window.present();
        let quadra = Rc::downgrade(self);
        confirm_closing_roblox(&self.window, move || {
            if let Some(quadra) = quadra.upgrade() {
                quadra.quit();
            }
        });
    }

    fn quit(&self) {
        if !self.state.running() {
            self.app.quit();
            return;
        }
        self.quits_once_roblox_exits.set(true);
        self.window.set_visible(false);
        backend::stop(&self.state);
    }

    fn adjust_window_to_running_roblox(&self) {
        if self.quits_once_roblox_exits.get() && !self.state.running() {
            self.app.quit();
            return;
        }
        if self.state.running() && self.state.hide_launcher_while_playing() {
            self.window.set_visible(false);
        } else if !self.state.running() && self.state.open_after_exit() {
            self.show(Page::Home);
        }
    }

    fn wants_tray_icon(&self) -> bool {
        self.state.run_in_background() || self.state.launch_mode() == LaunchMode::LaunchRoblox
    }

    fn should_keep_running_without_window(&self) -> bool {
        let can_be_reopened_from_tray = self.tray_icon.borrow().is_some();
        let launches_without_window =
            self.state.launch_mode() == LaunchMode::LaunchRoblox || self.launched_directly.get();
        let is_launching_right_away =
            launches_without_window && (self.state.busy() || self.state.running());
        let is_hidden_while_playing =
            self.state.hide_launcher_while_playing() && self.state.running();
        let is_closing_roblox_first = self.quits_once_roblox_exits.get();

        (self.state.run_in_background() && can_be_reopened_from_tray)
            || is_launching_right_away
            || is_hidden_while_playing
            || is_closing_roblox_first
    }

    fn quit_if_nothing_keeps_it_open(&self) {
        if !self.window.is_visible() && !self.should_keep_running_without_window() {
            self.app.quit();
        }
    }

    fn show_tray_icon_when_wanted(self: &Rc<Self>) {
        let wants_tray_icon = self.wants_tray_icon();
        let has_tray_icon = self.tray_icon.borrow().is_some();

        if wants_tray_icon && !has_tray_icon {
            let quadra = Rc::downgrade(self);
            let tray_icon = TrayIcon::show(&self.state, move |request| {
                if let Some(quadra) = quadra.upgrade() {
                    quadra.handle(request);
                }
            });
            match tray_icon {
                Ok(tray_icon) => *self.tray_icon.borrow_mut() = Some(tray_icon),
                Err(error) => eprintln!("Failed to show the tray icon: {error}"),
            }
        } else if !wants_tray_icon && has_tray_icon {
            self.tray_icon.borrow_mut().take();
        }
    }
}

fn pages(state: &AppState) -> ViewStack {
    let pages = ViewStack::new();

    pages.add_titled_with_icon(
        &home_page(state),
        Some(Page::Home.name()),
        "Home",
        "go-home-symbolic",
    );
    let servers = pages.add_titled_with_icon(
        &servers_page(state),
        Some(Page::Servers.name()),
        "Servers",
        "network-server-symbolic",
    );
    show_only_while_roblox_is_selected(&servers, state);
    pages.add_titled_with_icon(
        &settings_page(state),
        Some(Page::Settings.name()),
        "Settings",
        "emblem-system-symbolic",
    );

    pages
}

fn window(app: &Application, state: &AppState, content: &gtk::Box) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Quadra")
        .default_width(800)
        .default_height(600)
        .hide_on_close(true)
        .content(content)
        .build();

    state.connect_error_message_notify(glib::clone!(
        #[weak]
        window,
        move |_| window.present()
    ));
    show_errors_from(state, &window);

    window
}
