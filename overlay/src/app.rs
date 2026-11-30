use iced::widget::{Space, column, container, image, stack};
use iced::{
    Alignment, Element, Length, Padding, Point, Size, Subscription, Task, keyboard, mouse, window,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::data::{self, Load, Snapshot};
use crate::dock;
use crate::icons::Icon;
use crate::kwin;
use crate::mock;
use crate::notes::Notes;
use crate::panels;
use crate::settings::{
    AnimationStyle, DESIGN_HEIGHT, DESIGN_WIDTH, DockAnimation, DockPosition, Easing,
    OverlaySettings, PanelId, ToastAnimation, ToastStyle,
};
use crate::style;
use crate::toast::{self, Toast, ToastKind};
use crate::widgets::{self, panel_frame, sized, title_bar};

pub const WINDOW_TITLE: &str = "Quadra Overlay";
const MIN_SHOW: Duration = Duration::from_millis(420);
const PIN_WINDOW_PADDING: f32 = 12.0;
const NOTIFICATION_PADDING: f32 = 16.0;
const NOTIFICATION_SPACING: f32 = 8.0;
const EDGE_SNAP_DISTANCE: f32 = 12.0;
const PANEL_MIN_WIDTH: f32 = 160.0;
const PANEL_MIN_HEIGHT: f32 = 90.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinStatus {
    Unpinned,
    Pending,
    Applied,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServersTab {
    Public,
    Private,
    Recent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderId {
    PanelOpacity,
    ToastX,
    ToastY,
    CornerRadius,
    ToastScale,
    ToastOpacity,
    Duration,
}

pub struct ServersState {
    pub tab: ServersTab,
    pub hide_full: bool,
    pub most_players: bool,
    pub region: String,
}

impl Default for ServersTab {
    fn default() -> Self {
        ServersTab::Private
    }
}

impl Default for ServersState {
    fn default() -> Self {
        Self {
            tab: ServersTab::Private,
            hide_full: false,
            most_players: true,
            region: String::new(),
        }
    }
}

pub struct GamesState {
    pub query: String,
    pub favorites_only: bool,
    pub favorites: HashSet<u64>,
    pub search: Load<Vec<data::Game>>,
    pub search_generation: u64,
    pub favorites_seeded: bool,
}

impl Default for GamesState {
    fn default() -> Self {
        Self {
            query: String::new(),
            favorites_only: false,
            favorites: HashSet::new(),
            search: Load::Ready(Vec::new()),
            search_generation: 0,
            favorites_seeded: false,
        }
    }
}

#[derive(Clone)]
pub struct LaunchTarget {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub access_code: Option<String>,
}

impl std::fmt::Debug for LaunchTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LaunchTarget")
            .field("place_id", &self.place_id)
            .field("job_id", &self.job_id)
            .field(
                "access_code",
                &self.access_code.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

pub struct BrowserState {
    pub address: String,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self {
            address: "https://www.roblox.com".to_owned(),
        }
    }
}

pub struct Drag {
    pub id: PanelId,
    pub anchor: Option<Point>,
    pub origin: (f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    North,
    South,
    East,
    West,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

impl ResizeEdge {
    fn left(self) -> bool {
        matches!(self, Self::West | Self::NorthWest | Self::SouthWest)
    }

    fn right(self) -> bool {
        matches!(self, Self::East | Self::NorthEast | Self::SouthEast)
    }

    fn top(self) -> bool {
        matches!(self, Self::North | Self::NorthWest | Self::NorthEast)
    }

    fn bottom(self) -> bool {
        matches!(self, Self::South | Self::SouthWest | Self::SouthEast)
    }

    pub fn cursor(self) -> mouse::Interaction {
        match self {
            Self::North | Self::South => mouse::Interaction::ResizingVertically,
            Self::East | Self::West => mouse::Interaction::ResizingHorizontally,
            Self::NorthWest | Self::SouthEast => mouse::Interaction::ResizingDiagonallyDown,
            Self::NorthEast | Self::SouthWest => mouse::Interaction::ResizingDiagonallyUp,
        }
    }

    pub fn direction(self) -> window::Direction {
        match self {
            Self::North => window::Direction::North,
            Self::South => window::Direction::South,
            Self::East => window::Direction::East,
            Self::West => window::Direction::West,
            Self::NorthWest => window::Direction::NorthWest,
            Self::NorthEast => window::Direction::NorthEast,
            Self::SouthWest => window::Direction::SouthWest,
            Self::SouthEast => window::Direction::SouthEast,
        }
    }
}

struct Resize {
    id: PanelId,
    edge: ResizeEdge,
    anchor: Option<Point>,
    origin: (f32, f32, f32, f32),
}

struct PinnedResize {
    id: PanelId,
    edge: ResizeEdge,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PanelRect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Transition {
    start: Instant,
    from: f32,
    target: f32,
    duration: f32,
}

#[derive(Debug, Clone, PartialEq)]
struct NotificationLayout {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    display: String,
}

impl Transition {
    fn settled(value: f32) -> Self {
        Self {
            start: Instant::now(),
            from: value,
            target: value,
            duration: 0.0,
        }
    }

    fn progress(&self) -> f32 {
        if self.duration <= 0.0 {
            return self.target;
        }
        let elapsed = self.start.elapsed().as_secs_f32();
        let amount = (elapsed / self.duration).clamp(0.0, 1.0);
        (self.from + (self.target - self.from) * amount).clamp(0.0, 1.0)
    }

    fn target_reached(&self) -> bool {
        (self.target - self.progress()).abs() < 0.001
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    DataLoaded(u64, Snapshot),
    ArtworkLoaded(u64, data::ArtworkBytes),
    SearchArtworkLoaded(u64, HashMap<u64, Vec<u8>>),
    SearchLoaded(u64, Result<Vec<data::Game>, String>),
    Launch(LaunchTarget),
    Compositor(kwin::Command),
    Escape,
    FocusNext,
    FocusPrevious,
    Resized(window::Id, Size),
    MainOpened(window::Id),
    PanelOpened(PanelId, window::Id),
    PanelReady(PanelId),
    WindowClosed(window::Id),
    WindowFocused(window::Id),
    WindowUnfocused(window::Id),
    WindowCloseRequested(window::Id),
    PinApplyResult(PanelId, Result<(), String>),
    RetryPin(PanelId),
    NotificationOpened,
    PlaceNotifications,
    NotificationsPlaced(Result<(), String>),
    PlaceOverlay,
    ScreenshotReady,
    BeginDrag(PanelId),
    BeginResize(PanelId, ResizeEdge),
    BeginPinnedResize(PanelId, ResizeEdge),
    ClosePanel(PanelId),
    PinPanel(PanelId),
    TogglePanel(PanelId),
    CursorMoved(Point),
    DragReleased,
    PreviewAction(&'static str),
    ServersTab(ServersTab),
    CycleServerSort,
    ToggleHideFull,
    RefreshServers,
    RefreshBadges,
    GameSearch(String),
    ToggleFavoritesOnly,
    ToggleFavorite(u64),
    NotesAction(iced::widget::text_editor::Action),
    SaveNotes(u64),
    ClearNotes,
    CloseOverlay,
    TestToast,
    ToastClose(u64),
    SetToastStyle(ToastStyle),
    SetToastAnimation(ToastAnimation),
    SliderChanged(SliderId, f32),
    SliderReleased,
    ShortcutChanged(String),
    DisplayChanged(String),
    DisplaysLoaded(Vec<kwin::Output>),
    ResetLayout,
    OpenPrivacySettings,
    BrowserAddress(String),
    OpenBrowser,
    HideHistory(u64),
    ClearHistory,
    RestoreHistory,
    Poll,
    SaveOverlaySettings(u64),
}

pub struct Overlay {
    pub preview: bool,
    pub data: Snapshot,
    pub artwork: Artwork,
    pub data_generation: u64,
    pub data_refreshing: bool,
    pub last_data_refresh: Instant,
    pub settings: OverlaySettings,
    pub notes: Notes,
    pub editor: iced::widget::text_editor::Content,
    pub window_size: Size,
    pub scale: f32,
    pub toasts: Vec<Toast>,
    pub shown: bool,
    pub surface_hidden: bool,
    pub window_ready: bool,
    pub transition: Transition,
    pub servers: ServersState,
    pub games: GamesState,
    pub browser: BrowserState,
    pub drag: Option<Drag>,
    resize: Option<Resize>,
    pinned_resize: Option<PinnedResize>,
    save_generation: u64,
    pub order: Vec<PanelId>,
    pub focused: Option<PanelId>,
    pub focused_window: Option<window::Id>,
    pub opened_at: HashMap<PanelId, Instant>,
    pub notes_generation: u64,
    pub next_toast: u64,
    pub started: Instant,
    pub animating_until: Instant,
    pub screenshot: Option<PathBuf>,
    pub window: Option<window::Id>,
    pub panel_windows: HashMap<PanelId, window::Id>,
    pub notification_window: Option<window::Id>,
    notification_window_size: Option<Size>,
    notification_layout: Option<NotificationLayout>,
    pub pin_status: HashMap<PanelId, PinStatus>,
    pub displays: Vec<kwin::Output>,
    pub data_loaded_once: bool,
}

#[derive(Default)]
pub struct Artwork {
    avatar: Option<image::Handle>,
    badges: HashMap<u64, image::Handle>,
    places: HashMap<u64, image::Handle>,
    friends: HashMap<u64, image::Handle>,
}

impl Artwork {
    fn from_bytes(bytes: data::ArtworkBytes) -> Self {
        Self {
            avatar: bytes.avatar.map(image::Handle::from_bytes),
            badges: bytes
                .badges
                .into_iter()
                .map(|(id, bytes)| (id, image::Handle::from_bytes(bytes)))
                .collect(),
            places: bytes
                .places
                .into_iter()
                .map(|(id, bytes)| (id, image::Handle::from_bytes(bytes)))
                .collect(),
            friends: bytes
                .friends
                .into_iter()
                .map(|(id, bytes)| (id, image::Handle::from_bytes(bytes)))
                .collect(),
        }
    }

    pub fn avatar(&self) -> Option<&image::Handle> {
        self.avatar.as_ref()
    }

    pub fn badge(&self, id: u64) -> Option<&image::Handle> {
        self.badges.get(&id)
    }

    pub fn place(&self, id: u64) -> Option<&image::Handle> {
        self.places.get(&id)
    }

    pub fn friend(&self, id: u64) -> Option<&image::Handle> {
        self.friends.get(&id)
    }

    fn insert_places(&mut self, places: HashMap<u64, Vec<u8>>) {
        self.places.extend(
            places
                .into_iter()
                .map(|(id, bytes)| (id, image::Handle::from_bytes(bytes))),
        );
    }
}

impl Overlay {
    pub fn boot() -> (Self, Task<Message>) {
        let settings = OverlaySettings::load();
        let notes = Notes::load();
        let editor = iced::widget::text_editor::Content::with_text(&notes.text);
        let order = settings.panels.iter().map(|panel| panel.id).collect();
        let mut games = GamesState::default();
        games.favorites = settings.favorites.iter().copied().collect();
        let preview = crate::cli::preview();
        if preview {
            for game in mock::GAMES.iter().filter(|game| game.favorite) {
                games.favorites.insert(game.id);
            }
        }
        let screenshot = crate::cli::screenshot();
        if !preview && screenshot.is_none() {
            kwin::refresh_script(&settings.shortcut, &settings.display);
        }
        style::install_theme(&settings.theme, &settings.appearance, &settings.animation);
        let animations = settings.animations();
        let duration = if animations {
            transition_span(&settings)
        } else {
            0.0
        };
        let transition = Transition {
            start: Instant::now(),
            from: if animations { 0.0 } else { 1.0 },
            target: 1.0,
            duration,
        };
        let pin_status = settings
            .panels
            .iter()
            .filter(|panel| panel.pinned)
            .map(|panel| (panel.id, PinStatus::Pending))
            .collect();
        let (main_id, main_task) = window::open(main_window_settings());

        let mut overlay = Self {
            preview,
            data: Snapshot::loading(),
            artwork: Artwork::default(),
            data_generation: 0,
            data_refreshing: false,
            last_data_refresh: Instant::now(),
            settings,
            notes,
            editor,
            window_size: Size::new(DESIGN_WIDTH, DESIGN_HEIGHT),
            scale: 1.0,
            toasts: Vec::new(),
            shown: true,
            surface_hidden: false,
            window_ready: false,
            transition,
            servers: ServersState::default(),
            games,
            browser: BrowserState::default(),
            drag: None,
            resize: None,
            pinned_resize: None,
            save_generation: 0,
            order,
            focused: None,
            focused_window: Some(main_id),
            opened_at: HashMap::new(),
            notes_generation: 0,
            next_toast: 1,
            started: Instant::now(),
            animating_until: Instant::now() + MIN_SHOW,
            screenshot,
            window: Some(main_id),
            panel_windows: HashMap::new(),
            notification_window: None,
            notification_window_size: None,
            notification_layout: None,
            pin_status,
            displays: Vec::new(),
            data_loaded_once: false,
        };

        let mut tasks = Vec::new();
        tasks.push(main_task.map(Message::MainOpened));
        tasks.push(Task::perform(
            async { kwin::outputs() },
            Message::DisplaysLoaded,
        ));
        if !preview {
            tasks.push(overlay.refresh());
        } else {
            tasks.push(Task::perform(
                async { data::load_preview_artwork() },
                |artwork| Message::ArtworkLoaded(0, artwork),
            ));
        }
        if overlay.screenshot.is_some() {
            tasks.push(Task::perform(
                async {
                    std::thread::sleep(Duration::from_millis(5000));
                },
                |()| Message::ScreenshotReady,
            ));
        }
        (overlay, Task::batch(tasks))
    }

    fn apply_slider(&mut self, id: SliderId, fraction: f32) {
        let fraction = fraction.clamp(0.0, 1.0);
        match id {
            SliderId::PanelOpacity => {
                self.settings.appearance.opacity = round_to(0.5 + fraction * 0.5, 100.0)
            }
            SliderId::ToastX => self.settings.toast.x = round_to(fraction, 100.0),
            SliderId::ToastY => self.settings.toast.y = round_to(fraction, 100.0),
            SliderId::CornerRadius => self.settings.toast.corner_radius = (fraction * 20.0).round(),
            SliderId::ToastScale => {
                self.settings.toast.scale = round_to(0.8 + fraction * 0.6, 100.0)
            }
            SliderId::ToastOpacity => {
                self.settings.toast.opacity = round_to(0.5 + fraction * 0.5, 100.0)
            }
            SliderId::Duration => {
                self.settings.toast.duration_seconds = (3.0 + fraction * 12.0).round() as u32
            }
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.toasts.retain(|toast| !toast.is_done());
                let notifications = self.sync_notification_window();
                if !self.shown && self.transition.target_reached() && !self.surface_hidden {
                    let hide = self.finish_hide();
                    return Task::batch([notifications, hide]);
                }
                return notifications;
            }
            Message::DataLoaded(generation, mut snapshot) => {
                if generation == self.data_generation {
                    if snapshot.session != data::live_session() {
                        self.data_refreshing = false;
                        self.last_data_refresh = Instant::now();
                        return Task::none();
                    }
                    let previous_session = self.data.session.clone();
                    let previous_game = self.data.game_name().map(str::to_owned);
                    let previous_friends = self.data.friends.clone();
                    if matches!(snapshot.friends, data::Load::Failed(_))
                        && matches!(previous_friends, data::Load::Ready(_))
                    {
                        snapshot.friends = previous_friends;
                    }
                    let previous_auth_failed = matches!(self.data.auth, data::Auth::Failed(_));
                    let previous_friend_ids: HashSet<u64> = match &self.data.friends {
                        data::Load::Ready(friends) => {
                            friends.iter().map(|friend| friend.id).collect()
                        }
                        _ => HashSet::new(),
                    };
                    let next_session = snapshot.session.clone();
                    let next_game = snapshot.game_name().map(str::to_owned);
                    let next_auth_failed = matches!(snapshot.auth, data::Auth::Failed(_));
                    let auth_error = match &snapshot.auth {
                        data::Auth::Failed(error) => Some(error.clone()),
                        _ => None,
                    };
                    let first_load = !self.data_loaded_once;
                    let artwork_input = snapshot.clone();
                    self.data = snapshot;
                    self.data_refreshing = false;
                    self.last_data_refresh = Instant::now();
                    self.data_loaded_once = true;
                    if !self.games.favorites_seeded
                        && matches!(&self.data.auth, data::Auth::SignedIn(_))
                    {
                        if let data::Load::Ready(games) = &self.data.games {
                            let before = self.games.favorites.len();
                            for game in games.iter().filter(|game| game.favorited) {
                                self.games.favorites.insert(game.place_id);
                            }
                            self.games.favorites_seeded = true;
                            if self.games.favorites.len() != before {
                                self.settings.favorites =
                                    self.games.favorites.iter().copied().collect();
                                self.settings.favorites.sort_unstable();
                                self.save();
                            }
                        }
                    }
                    if !first_load {
                        match (&previous_session, &next_session) {
                            (None, Some(_)) => self.notify(
                                "Server joined",
                                next_game.as_deref().unwrap_or("Roblox session started"),
                                ToastKind::Server,
                            ),
                            (Some(_), None) => self.notify(
                                "Server left",
                                previous_game.as_deref().unwrap_or("Roblox session ended"),
                                ToastKind::Hint,
                            ),
                            (Some(previous), Some(next))
                                if previous.place_id != next.place_id
                                    || previous.job_id != next.job_id =>
                            {
                                self.notify(
                                    "Server joined",
                                    next_game.as_deref().unwrap_or("Roblox session changed"),
                                    ToastKind::Server,
                                )
                            }
                            _ => {}
                        }
                    }
                    if !first_load && !previous_auth_failed && next_auth_failed {
                        if let Some(error) = auth_error {
                            self.notify("Roblox session", &error, ToastKind::General);
                        }
                    }
                    if !first_load {
                        let new_friend = match &self.data.friends {
                            data::Load::Ready(friends) => friends
                                .iter()
                                .find(|friend| !previous_friend_ids.contains(&friend.id)),
                            _ => None,
                        };
                        if let Some(friend) = new_friend {
                            let name = if friend.display_name.is_empty() {
                                &friend.name
                            } else {
                                &friend.display_name
                            };
                            self.notify(
                                "Friend online",
                                &format!("{name} · {}", friend.detail()),
                                ToastKind::Hint,
                            );
                        }
                    }
                    return Task::perform(
                        async move { data::load_artwork(&artwork_input) },
                        move |artwork| Message::ArtworkLoaded(generation, artwork),
                    );
                }
            }
            Message::ArtworkLoaded(generation, artwork) => {
                if generation == self.data_generation {
                    self.artwork = Artwork::from_bytes(artwork);
                }
            }
            Message::SearchLoaded(generation, result) => {
                if generation == self.games.search_generation {
                    match result {
                        Ok(games) => {
                            let place_ids =
                                games.iter().map(|game| game.place_id).collect::<Vec<_>>();
                            self.games.search = Load::Ready(games);
                            return Task::perform(
                                async move { data::load_place_artwork(&place_ids) },
                                move |places| Message::SearchArtworkLoaded(generation, places),
                            );
                        }
                        Err(error) => self.games.search = Load::Failed(error),
                    }
                }
            }
            Message::SearchArtworkLoaded(generation, places) => {
                if generation == self.games.search_generation {
                    self.artwork.insert_places(places);
                }
            }
            Message::Launch(target) => return self.launch(target),
            Message::Compositor(kwin::Command::Toggle) => {
                if self.shown {
                    return self.hide();
                }
                return self.show();
            }
            Message::Compositor(kwin::Command::Show) => return self.show(),
            Message::Compositor(kwin::Command::Hide) => return self.hide(),
            Message::Compositor(kwin::Command::Reload) => {
                let settings = OverlaySettings::load();
                return self.apply_settings(settings);
            }
            Message::Compositor(kwin::Command::PanelWindowState {
                panel,
                keep_above,
                minimized,
                geometry,
            }) => {
                let Some(id) = PanelId::from_slug(&panel) else {
                    eprintln!("KWin reported an unknown Quadra panel window: {panel}");
                    return Task::none();
                };
                if keep_above {
                    self.pin_status.insert(id, PinStatus::Applied);
                    eprintln!("KWin pinned the {panel} panel: {geometry}");
                } else if geometry == "missing" {
                    // The one-shot script can run a frame before KWin has the
                    // new toplevel. Keep this pending; retries follow.
                    self.pin_status.insert(id, PinStatus::Pending);
                } else if self.settings.panel(id).is_some_and(|panel| panel.pinned) {
                    self.pin_status.insert(id, PinStatus::Failed);
                    eprintln!(
                        "KWin did not keep the {panel} panel above other windows (minimized={minimized}, geometry={geometry})"
                    );
                    self.notify(
                        "Pin failed",
                        "KWin did not apply keep-above. The panel remains requested as pinned; retry from its header.",
                        ToastKind::General,
                    );
                }
            }
            Message::Escape => return self.hide(),
            Message::FocusNext => return iced::widget::operation::focus_next::<Message>(),
            Message::FocusPrevious => return iced::widget::operation::focus_previous::<Message>(),
            Message::MainOpened(id) => {
                self.window = Some(id);
                self.focused_window = Some(id);
            }
            Message::PanelOpened(id, window) => {
                if !accept_panel_window(
                    self.settings.open(id),
                    self.panel_windows.get(&id),
                    &window,
                ) {
                    return window::close(window);
                }
                self.panel_windows.insert(id, window);
                self.pin_status.insert(id, PinStatus::Pending);
                return self.apply_pinned_panel(id);
            }
            Message::PanelReady(id) => return self.apply_pinned_panel(id),
            Message::WindowClosed(id) => {
                if self.notification_window == Some(id) {
                    self.notification_window = None;
                    self.notification_window_size = None;
                    self.notification_layout = None;
                } else if self.window == Some(id) {
                    self.window = None;
                    self.focused_window = None;
                } else {
                    let panel = self
                        .panel_windows
                        .iter()
                        .find(|(_, window)| **window == id)
                        .map(|(panel, _)| *panel);
                    if let Some(panel) = panel {
                        self.panel_windows.remove(&panel);
                        self.pin_status.insert(panel, PinStatus::Unpinned);
                        if self
                            .pinned_resize
                            .as_ref()
                            .is_some_and(|resize| resize.id == panel)
                        {
                            self.pinned_resize = None;
                        }
                    }
                }
            }
            Message::WindowFocused(id) => {
                if self.notification_window == Some(id) {
                    return Task::none();
                }
                self.focused_window = Some(id);
                if let Some(panel) = self
                    .panel_windows
                    .iter()
                    .find(|(_, window)| **window == id)
                    .map(|(panel, _)| *panel)
                {
                    self.focused = Some(panel);
                }
            }
            Message::WindowUnfocused(id) => {
                if self.notification_window == Some(id) {
                    return Task::none();
                }
                if self.focused_window == Some(id) {
                    self.focused_window = None;
                }
            }
            Message::WindowCloseRequested(id) => {
                if self.notification_window == Some(id) {
                    return Task::none();
                }
                if let Some(panel) = self
                    .panel_windows
                    .iter()
                    .find(|(_, window)| **window == id)
                    .map(|(panel, _)| *panel)
                {
                    return self.close_panel(panel);
                }
                if self.window == Some(id) {
                    return self.hide();
                }
            }
            Message::PinApplyResult(id, result) => {
                if let Err(error) = result {
                    self.pin_status.insert(id, PinStatus::Failed);
                    eprintln!("Couldn't apply KWin pinning to the {id:?} panel: {error}");
                    self.notify(
                        "Pin failed",
                        "KWin could not apply the panel window state. The saved pin remains; retry from its header.",
                        ToastKind::General,
                    );
                }
            }
            Message::NotificationOpened => {}
            Message::PlaceNotifications => return self.place_notification_window(),
            Message::NotificationsPlaced(Err(error)) => {
                eprintln!("Couldn't place the notification overlay: {error}");
            }
            Message::NotificationsPlaced(Ok(())) => {}
            Message::Resized(id, size) => {
                if let Some(panel) = self.panel_for_window(id) {
                    return self.resize_pinned_panel(panel, size);
                }
                if self.window != Some(id) {
                    return Task::none();
                }
                let first = !self.window_ready;
                self.window_ready = true;
                self.window_size = size;
                self.scale = (size.width / DESIGN_WIDTH)
                    .min(size.height / DESIGN_HEIGHT)
                    .clamp(0.5, 4.0);
                if first && self.screenshot.is_none() {
                    let display = self.settings.display.clone();
                    std::thread::spawn(move || kwin::invoke_show(&display));
                    let place = Task::perform(
                        async {
                            std::thread::sleep(Duration::from_millis(300));
                        },
                        |()| Message::PlaceOverlay,
                    );
                    return Task::batch([
                        place,
                        self.sync_pinned_windows(),
                        self.sync_notification_window(),
                    ]);
                }
                return Task::batch([self.sync_pinned_windows(), self.sync_notification_window()]);
            }
            Message::PlaceOverlay => {
                let display = self.settings.display.clone();
                std::thread::spawn(move || kwin::invoke_show(&display));
            }
            Message::ScreenshotReady => {
                self.take_screenshot();
                return iced::exit();
            }
            Message::BeginDrag(id) => {
                self.focused = Some(id);
                self.order.retain(|panel| *panel != id);
                self.order.push(id);
                let origin = self
                    .settings
                    .panel(id)
                    .map_or((0.0, 0.0), |panel| (panel.x, panel.y));
                self.resize = None;
                self.pinned_resize = None;
                self.drag = Some(Drag {
                    id,
                    anchor: None,
                    origin,
                });
                self.animating_until = Instant::now() + MIN_SHOW;
            }
            Message::BeginResize(id, edge) => {
                self.focused = Some(id);
                self.order.retain(|panel| *panel != id);
                self.order.push(id);
                let origin = self
                    .settings
                    .panel(id)
                    .map(|panel| (panel.x, panel.y, panel.width, panel.height));
                if let Some(origin) = origin {
                    self.drag = None;
                    self.resize = Some(Resize {
                        id,
                        edge,
                        anchor: None,
                        origin,
                    });
                }
                self.animating_until = Instant::now() + MIN_SHOW;
            }
            Message::BeginPinnedResize(id, edge) => {
                let Some(window) = self.panel_windows.get(&id).copied() else {
                    return Task::none();
                };
                self.focused = Some(id);
                self.order.retain(|panel| *panel != id);
                self.order.push(id);
                self.pinned_resize = Some(PinnedResize { id, edge });
                return window::drag_resize(window, edge.direction());
            }
            Message::ClosePanel(id) => {
                return self.close_panel(id);
            }
            Message::PinPanel(id) => return self.toggle_pin(id),
            Message::RetryPin(id) => return self.retry_pin(id),
            Message::TogglePanel(id) => {
                let toggle = toggle_panel(&mut self.settings, &mut self.panel_windows, id);
                let opened = toggle.opened;
                if opened {
                    self.opened_at.insert(id, Instant::now());
                    self.order.retain(|panel| *panel != id);
                    self.order.push(id);
                    self.animating_until = Instant::now() + MIN_SHOW;
                }
                self.save();
                let mut tasks = Vec::new();
                if opened && id == PanelId::Settings {
                    tasks.push(Task::perform(
                        async { kwin::outputs() },
                        Message::DisplaysLoaded,
                    ));
                }
                if opened
                    && !self.preview
                    && matches!(
                        id,
                        PanelId::Servers | PanelId::Badges | PanelId::Games | PanelId::History
                    )
                    && self.last_data_refresh.elapsed() > Duration::from_secs(30)
                {
                    tasks.push(self.refresh());
                }
                if opened && self.settings.panel(id).is_some_and(|panel| panel.pinned) {
                    tasks.push(self.open_pinned_window(id));
                } else if let Some(window) = toggle.closed_window {
                    self.pin_status.insert(id, PinStatus::Unpinned);
                    if self
                        .pinned_resize
                        .as_ref()
                        .is_some_and(|resize| resize.id == id)
                    {
                        self.pinned_resize = None;
                    }
                    tasks.push(window::close(window));
                }
                return Task::batch(tasks);
            }
            Message::CursorMoved(position) => {
                if self.resize.is_some() {
                    return self.resize_cursor_moved(position);
                }
                let (scale, offset_x, offset_y) = self.geometry();
                if let Some(drag) = &mut self.drag {
                    match drag.anchor {
                        None => drag.anchor = Some(position),
                        Some(anchor) => {
                            let delta = position - anchor;
                            let scale = scale.max(0.1);
                            let id = drag.id;
                            let (origin_x, origin_y) = drag.origin;
                            let Some(panel_size) = self
                                .settings
                                .panel(id)
                                .map(|panel| (panel.width, panel.height))
                            else {
                                return Task::none();
                            };
                            let (min_x, max_x, min_y, max_y) = panel_drag_bounds(
                                self.window_size,
                                scale,
                                offset_x,
                                offset_y,
                                panel_size.0,
                                panel_size.1,
                            );
                            let neighbors = self.snap_neighbors(id);
                            let x = snap_panel_axis(origin_x + delta.x / scale, min_x, max_x);
                            let y = snap_panel_axis(origin_y + delta.y / scale, min_y, max_y);
                            let (x, y) = snap_panel_to_neighbors(
                                x,
                                y,
                                panel_size.0,
                                panel_size.1,
                                &neighbors,
                            );
                            if let Some(panel) = self.settings.panel_mut(id) {
                                panel.x = snap_panel_axis(x, min_x, max_x);
                                panel.y = snap_panel_axis(y, min_y, max_y);
                            }
                        }
                    }
                }
            }
            Message::DragReleased => {
                if self.resize.take().is_some() {
                    self.save();
                    return self.sync_pinned_windows();
                }
                if let Some(drag) = self.drag.take() {
                    let (scale, offset_x, offset_y) = self.geometry();
                    let neighbors = self.snap_neighbors(drag.id);
                    if let Some(panel) = self.settings.panel_mut(drag.id) {
                        let (min_x, max_x, min_y, max_y) = panel_drag_bounds(
                            self.window_size,
                            scale.max(0.1),
                            offset_x,
                            offset_y,
                            panel.width,
                            panel.height,
                        );
                        let (x, y) = snap_panel_to_neighbors(
                            panel.x,
                            panel.y,
                            panel.width,
                            panel.height,
                            &neighbors,
                        );
                        panel.x = snap_panel_axis(x, min_x, max_x);
                        panel.y = snap_panel_axis(y, min_y, max_y);
                    }
                    self.save();
                    // A pinned panel lives in its own toplevel; Wayland does
                    // not move it when the pointer moves. Re-apply the saved
                    // position through KWin after the drag ends.
                    return self.sync_pinned_windows();
                }
            }
            Message::PreviewAction(text) => self.notify("Preview", text, ToastKind::Hint),
            Message::ServersTab(tab) => self.servers.tab = tab,
            Message::CycleServerSort => self.servers.most_players = !self.servers.most_players,
            Message::ToggleHideFull => self.servers.hide_full = !self.servers.hide_full,
            Message::RefreshServers | Message::RefreshBadges => return self.refresh(),
            Message::GameSearch(query) => {
                self.games.query = query.clone();
                self.games.search_generation = self.games.search_generation.wrapping_add(1);
                let generation = self.games.search_generation;
                if self.preview || query.trim().chars().count() < 2 {
                    self.games.search = Load::Ready(Vec::new());
                } else {
                    self.games.search = Load::Loading;
                    return Task::perform(
                        async move {
                            std::thread::sleep(Duration::from_millis(320));
                            data::search_games(&query).map_err(|error| error.to_string())
                        },
                        move |result| Message::SearchLoaded(generation, result),
                    );
                }
            }
            Message::ToggleFavoritesOnly => self.games.favorites_only = !self.games.favorites_only,
            Message::ToggleFavorite(id) => {
                if !self.games.favorites.remove(&id) {
                    self.games.favorites.insert(id);
                }
                self.settings.favorites = self.games.favorites.iter().copied().collect();
                self.settings.favorites.sort_unstable();
                self.save();
            }
            Message::NotesAction(action) => {
                self.editor.perform(action);
                self.notes_generation = self.notes.edit(self.editor.text());
                let generation = self.notes_generation;
                return Task::perform(
                    async {
                        std::thread::sleep(Duration::from_millis(650));
                    },
                    move |()| Message::SaveNotes(generation),
                );
            }
            Message::SaveNotes(generation) => {
                if generation == self.notes.generation()
                    && let Err(error) = self.notes.save()
                {
                    self.notify(
                        "Notes",
                        &format!("Couldn't save notes: {error}"),
                        ToastKind::General,
                    );
                }
            }
            Message::ClearNotes => {
                self.editor = iced::widget::text_editor::Content::new();
                self.notes_generation = self.notes.clear();
                if let Err(error) = self.notes.save() {
                    self.notify(
                        "Notes",
                        &format!("Couldn't save notes: {error}"),
                        ToastKind::General,
                    );
                }
            }
            Message::CloseOverlay => return self.hide(),
            Message::TestToast => self.notify(
                "Server joined",
                "Chicago, Illinois; 2 minutes; 12 of 25",
                ToastKind::Server,
            ),
            Message::ToastClose(id) => {
                self.toasts.retain(|toast| toast.id != id);
                if self.toasts.is_empty() {
                    return self.close_notification_window();
                }
            }
            Message::SetToastStyle(style) => {
                self.settings.toast.style = style;
                self.save();
            }
            Message::SetToastAnimation(animation) => {
                self.settings.toast.animation = animation;
                self.save();
            }
            Message::SliderChanged(id, fraction) => self.apply_slider(id, fraction),
            Message::SliderReleased => {
                self.save();
                return self.sync_notification_window();
            }
            Message::ShortcutChanged(text) => {
                self.settings.shortcut = text;
                self.save();
            }
            Message::DisplayChanged(display) => {
                if display != self.settings.display {
                    self.settings.display = display;
                    self.save();
                    kwin::refresh_script(&self.settings.shortcut, &self.settings.display);
                    let display = self.settings.display.clone();
                    std::thread::spawn(move || kwin::invoke_show(&display));
                }
            }
            Message::DisplaysLoaded(displays) => self.displays = displays,
            Message::ResetLayout => {
                self.settings.restore_default_panels();
                self.order = self.settings.panels.iter().map(|panel| panel.id).collect();
                self.save();
                self.notify(
                    "Overlay",
                    "Panels are back in their reference layout",
                    ToastKind::Hint,
                );
            }
            Message::OpenPrivacySettings => {
                if let Err(error) = std::process::Command::new("xdg-open")
                    .arg("https://www.roblox.com/my/account#!/privacy")
                    .spawn()
                {
                    self.notify("Privacy", &error.to_string(), ToastKind::General);
                }
            }
            Message::BrowserAddress(address) => self.browser.address = address,
            Message::OpenBrowser => return self.open_external_browser(),
            Message::HideHistory(place_id) => {
                self.settings.hidden_history.push(place_id);
                self.settings.hidden_history.sort_unstable();
                self.settings.hidden_history.dedup();
                self.save();
                self.notify(
                    "History hidden",
                    "This game's history is hidden from the overlay. Quadra's history file is unchanged.",
                    ToastKind::Hint,
                );
            }
            Message::ClearHistory => {
                if let data::Load::Ready(history) = &self.data.history {
                    self.settings
                        .hidden_history
                        .extend(history.iter().map(|game| game.place_id));
                    self.settings.hidden_history.sort_unstable();
                    self.settings.hidden_history.dedup();
                    self.save();
                    self.notify(
                        "History hidden",
                        "All current entries are hidden from the overlay. Quadra's history file is unchanged.",
                        ToastKind::Hint,
                    );
                }
            }
            Message::RestoreHistory => {
                self.settings.hidden_history.clear();
                self.save();
            }
            Message::Poll => {
                if !self.preview {
                    self.sync_session(self.data_loaded_once);
                }
                if self.shown
                    && !self.preview
                    && self.last_data_refresh.elapsed() >= Duration::from_secs(30)
                {
                    return self.refresh();
                }
            }
            Message::SaveOverlaySettings(generation) => {
                if generation == self.save_generation {
                    self.settings.save();
                }
            }
        }

        Task::none()
    }

    pub fn view(&self, window: window::Id) -> Element<'_, Message> {
        if self.window == Some(window) {
            self.main_view()
        } else if self.notification_window == Some(window) {
            self.notification_view()
        } else if let Some(panel) = self.panel_for_window(window) {
            self.pinned_view(panel)
        } else {
            self.main_view()
        }
    }

    fn main_view(&self) -> Element<'_, Message> {
        let (scale, offset_x, offset_y) = self.geometry();
        let mut layers: Vec<Element<'_, Message>> = Vec::new();

        for id in &self.order {
            if self.settings.open(*id)
                && !self.settings.panel(*id).is_some_and(|panel| panel.pinned)
            {
                layers.push(self.panel_layer(*id, scale, offset_x, offset_y));
            }
        }

        if self.settings.dock_visible {
            let presence = self.dock_presence();
            let slide = if self.settings.animations()
                && self.settings.animation.dock == DockAnimation::SlideUp
            {
                (1.0 - presence) * 90.0
            } else {
                0.0
            };
            let top = self.settings.dock.position == DockPosition::Top;
            layers.push(
                container(dock::view(self))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(if top {
                        Alignment::Start
                    } else {
                        Alignment::End
                    })
                    .padding(Padding {
                        top: if top { 14.0 + slide } else { 0.0 },
                        right: 0.0,
                        bottom: if top { 0.0 } else { 14.0 + slide },
                        left: 0.0,
                    })
                    .into(),
            );
        }

        stack(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn pinned_view(&self, id: PanelId) -> Element<'_, Message> {
        let active = self
            .focused_window
            .is_some_and(|window| self.panel_for_window(window) == Some(id));
        let padding = PIN_WINDOW_PADDING * self.scale;
        let Some(panel) = self.settings.panel(id) else {
            return Space::new().into();
        };
        let content = self.panel_content(id, self.scale, active, 1.0);
        let handles = widgets::panel_resize_handles(
            id,
            panel.width * self.scale,
            panel.height * self.scale,
            self.scale,
            true,
        );
        container(
            stack(vec![content, handles])
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(padding)
        .into()
    }

    fn notification_view(&self) -> Element<'_, Message> {
        self.toasts_layer(self.scale)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            window::events().filter_map(|(id, event)| match event {
                window::Event::Opened { size, .. } | window::Event::Resized(size) => {
                    Some(Message::Resized(id, size))
                }
                window::Event::Closed => Some(Message::WindowClosed(id)),
                window::Event::Focused => Some(Message::WindowFocused(id)),
                window::Event::Unfocused => Some(Message::WindowUnfocused(id)),
                _ => None,
            }),
            window::close_requests().map(Message::WindowCloseRequested),
            Subscription::run(|| kwin::stream()).map(Message::Compositor),
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::Escape),
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Tab),
                    modifiers,
                    ..
                } => Some(if modifiers.shift() {
                    Message::FocusPrevious
                } else {
                    Message::FocusNext
                }),
                _ => None,
            }),
        ];

        if self.shown && !self.preview {
            subscriptions.push(Subscription::run(poll_stream).map(|()| Message::Poll));
        }

        if self.drag.is_some() || self.resize.is_some() {
            subscriptions.push(iced::event::listen_with(
                |event, _status, _id| match event {
                    iced::Event::Mouse(mouse::Event::CursorMoved { position, .. }) => {
                        Some(Message::CursorMoved(position))
                    }
                    iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                        Some(Message::DragReleased)
                    }
                    _ => None,
                },
            ));
        }

        if self.animating() {
            subscriptions.push(Subscription::run(tick_stream).map(|()| Message::Tick));
        }

        Subscription::batch(subscriptions)
    }

    fn animating(&self) -> bool {
        !self.transition.target_reached()
            || !self.toasts.is_empty()
            || (self.shown && Instant::now() < self.animating_until)
            || self.opened_at.values().any(|at| at.elapsed() < MIN_SHOW)
    }

    fn panel_animation_style(&self) -> AnimationStyle {
        if self.shown {
            self.settings.animation.open
        } else {
            self.settings.animation.close
        }
    }

    fn panel_reveal(&self, id: PanelId) -> f32 {
        if !self.settings.animations() {
            return 1.0;
        }
        let base = self.transition.progress();
        let base_duration = self.settings.animation.duration().max(0.001);
        let local = if self.shown {
            if self.settings.animation.stagger {
                let index = PanelId::ALL
                    .iter()
                    .position(|panel| *panel == id)
                    .unwrap_or(0) as f32;
                let delay =
                    (index * self.settings.animation.stagger_ms as f32 / 1000.0 / base_duration)
                        .clamp(0.0, 0.7);
                ((base - delay) / (1.0 - delay)).clamp(0.0, 1.0)
            } else {
                base
            }
        } else {
            base
        };
        let global = ease(local, self.settings.animation.easing);
        let individual = self.opened_at.get(&id).map_or(1.0, |at| {
            ease(
                (at.elapsed().as_secs_f32() / base_duration).clamp(0.0, 1.0),
                self.settings.animation.easing,
            )
        });
        global.min(individual)
    }

    pub fn dock_presence(&self) -> f32 {
        if !self.settings.animations() || self.settings.animation.dock == DockAnimation::None {
            return 1.0;
        }
        let base = self.transition.progress();
        let base_duration = self.settings.animation.duration().max(0.001);
        let local = if self.shown && self.settings.animation.stagger {
            let delay = (7.5 * self.settings.animation.stagger_ms as f32 / 1000.0 / base_duration)
                .clamp(0.0, 0.72);
            ((base - delay) / (1.0 - delay)).clamp(0.0, 1.0)
        } else {
            base
        };
        ease(local, self.settings.animation.easing)
    }

    pub fn dock_scale(&self) -> f32 {
        let presence = self.dock_presence();
        let animated =
            self.settings.animations() && self.settings.animation.dock == DockAnimation::ScaleFade;
        let animation_scale = if animated {
            0.92 + 0.08 * presence
        } else {
            1.0
        };
        self.settings.dock.scale * animation_scale
    }

    fn apply_settings(&mut self, settings: OverlaySettings) -> Task<Message> {
        let previous_display = self.settings.display.clone();
        style::install_theme(&settings.theme, &settings.appearance, &settings.animation);
        self.games.favorites = settings.favorites.iter().copied().collect();
        self.settings = settings;
        kwin::refresh_script(&self.settings.shortcut, &self.settings.display);
        if self.settings.display != previous_display && self.shown && !self.surface_hidden {
            let display = self.settings.display.clone();
            std::thread::spawn(move || kwin::invoke_show(&display));
        }
        self.order.retain(|id| self.settings.panel(*id).is_some());
        for panel in &self.settings.panels {
            if !self.order.contains(&panel.id) {
                self.order.push(panel.id);
            }
        }
        if !self.settings.animations() {
            if self.shown {
                self.transition = Transition::settled(1.0);
            } else {
                self.transition = Transition::settled(0.0);
                if !self.surface_hidden {
                    return self.finish_hide();
                }
            }
        }
        Task::none()
    }

    fn finish_hide(&mut self) -> Task<Message> {
        self.surface_hidden = true;
        self.transition = Transition::settled(0.0);
        match self.window {
            Some(id) => window::minimize(id, true),
            None => Task::none(),
        }
    }

    fn toggle_pin(&mut self, id: PanelId) -> Task<Message> {
        let Some(panel) = self.settings.panel(id) else {
            return Task::none();
        };
        let was_pinned = panel.pinned;
        let pinned = !was_pinned;
        if let Some(panel) = self.settings.panel_mut(id) {
            panel.pinned = pinned;
        }
        self.pin_status.insert(
            id,
            if pinned {
                PinStatus::Pending
            } else {
                PinStatus::Unpinned
            },
        );
        self.order.retain(|other| *other != id);
        if pinned {
            self.order.push(id);
        } else {
            let first_pinned = self
                .order
                .iter()
                .position(|other| {
                    self.settings
                        .panel(*other)
                        .is_some_and(|panel| panel.pinned)
                })
                .unwrap_or(self.order.len());
            self.order.insert(first_pinned, id);
        }
        self.save();

        if pinned && self.settings.open(id) {
            self.open_pinned_window(id)
        } else if !pinned {
            match self.panel_windows.get(&id).copied() {
                Some(window) => window::close(window),
                None => Task::none(),
            }
        } else {
            Task::none()
        }
    }

    fn retry_pin(&mut self, id: PanelId) -> Task<Message> {
        let Some(panel) = self.settings.panel(id) else {
            return Task::none();
        };
        if !panel.pinned {
            return Task::none();
        }
        self.pin_status.insert(id, PinStatus::Pending);
        if !panel.open {
            return Task::none();
        }
        if self.panel_windows.contains_key(&id) {
            self.apply_pinned_panel(id)
        } else {
            self.open_pinned_window(id)
        }
    }

    fn close_panel(&mut self, id: PanelId) -> Task<Message> {
        self.settings.set_open(id, false);
        self.save();
        match self.panel_windows.remove(&id) {
            Some(window) => {
                self.pin_status.insert(id, PinStatus::Unpinned);
                if self
                    .pinned_resize
                    .as_ref()
                    .is_some_and(|resize| resize.id == id)
                {
                    self.pinned_resize = None;
                }
                window::close(window)
            }
            None => Task::none(),
        }
    }

    fn open_pinned_window(&mut self, id: PanelId) -> Task<Message> {
        if self.panel_windows.contains_key(&id) {
            return self.apply_pinned_panel(id);
        }
        let Some(settings) = self.pinned_window_settings(id) else {
            return Task::none();
        };
        let (window_id, opened) = window::open(settings);
        self.panel_windows.insert(id, window_id);
        self.pin_status.insert(id, PinStatus::Pending);
        let opened = opened.map(move |_| Message::PanelOpened(id, window_id));
        let retries = [220_u64, 800, 2_000].map(|delay| {
            Task::perform(
                async move {
                    std::thread::sleep(Duration::from_millis(delay));
                },
                move |()| Message::PanelReady(id),
            )
        });
        Task::batch(std::iter::once(opened).chain(retries))
    }

    fn apply_pinned_panel(&mut self, id: PanelId) -> Task<Message> {
        let Some(window) = self.panel_windows.get(&id).copied() else {
            return Task::none();
        };
        let Some(panel) = self.settings.panel(id) else {
            return Task::none();
        };
        if !panel.pinned || !panel.open {
            return Task::none();
        }
        let (scale, offset_x, offset_y) = self.geometry();
        let padding = PIN_WINDOW_PADDING * scale;
        let x = (offset_x + panel.x * scale - padding).round();
        let y = (offset_y + panel.y * scale - padding).round();
        let width = (panel.width * scale + padding * 2.0).round();
        let height = (panel.height * scale + padding * 2.0).round();
        let slug = id.slug().to_owned();
        let display = self.settings.display.clone();
        let _ = window;
        Task::perform(
            async move { kwin::place_panel(&slug, &display, x, y, width, height) },
            move |result| Message::PinApplyResult(id, result),
        )
    }

    fn sync_pinned_windows(&mut self) -> Task<Message> {
        let panels: Vec<(PanelId, bool, bool)> = self
            .settings
            .panels
            .iter()
            .map(|panel| (panel.id, panel.open, panel.pinned))
            .collect();
        let mut tasks = Vec::new();
        for (id, open, pinned) in panels {
            if open && pinned {
                if let Some(window) = self.panel_windows.get(&id).copied() {
                    if let Some(settings) = self.pinned_window_size(id) {
                        tasks.push(window::resize(window, settings));
                    }
                    tasks.push(self.apply_pinned_panel(id));
                } else {
                    tasks.push(self.open_pinned_window(id));
                }
            } else if let Some(window) = self.panel_windows.get(&id).copied() {
                tasks.push(window::close(window));
            }
        }
        Task::batch(tasks)
    }

    fn snap_neighbors(&self, id: PanelId) -> Vec<PanelRect> {
        self.settings
            .panels
            .iter()
            .filter(|panel| panel.id != id && panel.open)
            .map(|panel| PanelRect {
                x: panel.x,
                y: panel.y,
                width: panel.width,
                height: panel.height,
            })
            .collect()
    }

    fn notification_window_size(&self) -> Size {
        let scale = self.scale.max(0.4);
        let toast_scale = self.settings.toast.scale.max(0.1) * scale;
        let count = self.toasts.len().max(1) as f32;
        let width = toast::CARD_WIDTH * toast_scale + NOTIFICATION_PADDING * 2.0 * scale;
        let height = count * (94.0 * toast_scale + NOTIFICATION_SPACING * scale)
            + NOTIFICATION_PADDING * 2.0 * scale;
        Size::new(
            width.ceil().min(self.window_size.width.max(1.0)),
            height.ceil().min(self.window_size.height.max(1.0)),
        )
    }

    fn notification_layout(&self) -> NotificationLayout {
        let size = self.notification_window_size();
        let max_x = (self.window_size.width - size.width).max(0.0);
        let max_y = (self.window_size.height - size.height).max(0.0);
        NotificationLayout {
            x: (max_x * self.settings.toast.x.clamp(0.0, 1.0)).round(),
            y: (max_y * self.settings.toast.y.clamp(0.0, 1.0)).round(),
            width: size.width,
            height: size.height,
            display: self.settings.display.clone(),
        }
    }

    fn notification_window_settings(&self, layout: &NotificationLayout) -> window::Settings {
        window::Settings {
            size: Size::new(layout.width, layout.height),
            position: window::Position::Specific(Point::new(layout.x, layout.y)),
            resizable: false,
            decorations: false,
            transparent: true,
            blur: true,
            level: window::Level::AlwaysOnTop,
            closeable: false,
            minimizable: false,
            exit_on_close_request: false,
            platform_specific: window::settings::PlatformSpecific {
                application_id: kwin::NOTIFICATIONS_ID.to_owned(),
                ..Default::default()
            },
            ..window::Settings::default()
        }
    }

    fn sync_notification_window(&mut self) -> Task<Message> {
        if self.toasts.is_empty() {
            return self.close_notification_window();
        }
        let layout = self.notification_layout();
        let size = Size::new(layout.width, layout.height);
        if let Some(window) = self.notification_window {
            let mut tasks = Vec::new();
            if self.notification_window_size != Some(size) {
                self.notification_window_size = Some(size);
                tasks.push(window::resize(window, size));
            }
            if self.notification_layout.as_ref() != Some(&layout) {
                self.notification_layout = Some(layout.clone());
                tasks.push(self.place_notification_window());
            }
            return Task::batch(tasks);
        }

        let settings = self.notification_window_settings(&layout);
        let (window, opened) = window::open(settings);
        self.notification_window = Some(window);
        self.notification_window_size = Some(size);
        self.notification_layout = Some(layout);
        let opened = opened.map(|_| Message::NotificationOpened);
        let place = Task::perform(
            async {
                std::thread::sleep(Duration::from_millis(180));
            },
            |()| Message::PlaceNotifications,
        );
        Task::batch([opened, place])
    }

    fn place_notification_window(&self) -> Task<Message> {
        let Some(layout) = self.notification_layout.clone() else {
            return Task::none();
        };
        Task::perform(
            async move {
                kwin::place_notifications(
                    &layout.display,
                    layout.x,
                    layout.y,
                    layout.width,
                    layout.height,
                )
            },
            Message::NotificationsPlaced,
        )
    }

    fn close_notification_window(&mut self) -> Task<Message> {
        self.notification_window_size = None;
        self.notification_layout = None;
        match self.notification_window.take() {
            Some(window) => window::close(window),
            None => Task::none(),
        }
    }

    fn resize_cursor_moved(&mut self, position: Point) -> Task<Message> {
        let (scale, offset_x, offset_y) = self.geometry();
        let scale = scale.max(0.1);
        let (id, edge, anchor, origin) = {
            let Some(resize) = self.resize.as_mut() else {
                return Task::none();
            };
            let Some(anchor) = resize.anchor else {
                resize.anchor = Some(position);
                return Task::none();
            };
            (resize.id, resize.edge, anchor, resize.origin)
        };

        let bounds = panel_screen_bounds(self.window_size, scale, offset_x, offset_y);
        let (x, y, width, height) = resize_panel_rect(
            origin,
            edge,
            (position.x - anchor.x) / scale,
            (position.y - anchor.y) / scale,
            bounds,
        );
        if let Some(panel) = self.settings.panel_mut(id) {
            panel.x = x;
            panel.y = y;
            panel.width = width;
            panel.height = height;
        }
        Task::none()
    }

    fn resize_pinned_panel(&mut self, id: PanelId, size: Size) -> Task<Message> {
        let (scale, _, _) = self.geometry();
        let scale = scale.max(0.1);
        let padding = PIN_WINDOW_PADDING * scale;
        let width = ((size.width - padding * 2.0) / scale).max(PANEL_MIN_WIDTH);
        let height = ((size.height - padding * 2.0) / scale).max(PANEL_MIN_HEIGHT);
        let edge = self
            .pinned_resize
            .as_ref()
            .filter(|resize| resize.id == id)
            .map(|resize| resize.edge);
        let mut changed = false;

        if let Some(panel) = self.settings.panel_mut(id) {
            let old_width = panel.width;
            let old_height = panel.height;
            changed = (old_width - width).abs() > 0.01 || (old_height - height).abs() > 0.01;
            if edge.is_some_and(|edge| edge.left()) {
                panel.x += old_width - width;
            }
            if edge.is_some_and(|edge| edge.top()) {
                panel.y += old_height - height;
            }
            panel.width = width;
            panel.height = height;
        }

        if !changed {
            return Task::none();
        }
        self.save_generation = self.save_generation.wrapping_add(1);
        let generation = self.save_generation;
        Task::perform(
            async {
                std::thread::sleep(Duration::from_millis(180));
            },
            move |()| Message::SaveOverlaySettings(generation),
        )
    }

    fn pinned_window_size(&self, id: PanelId) -> Option<Size> {
        let panel = self.settings.panel(id)?;
        let (scale, _, _) = self.geometry();
        let padding = PIN_WINDOW_PADDING * scale;
        Some(Size::new(
            (panel.width * scale + padding * 2.0).round().max(1.0),
            (panel.height * scale + padding * 2.0).round().max(1.0),
        ))
    }

    fn pinned_window_settings(&self, id: PanelId) -> Option<window::Settings> {
        let panel = self.settings.panel(id)?;
        let (scale, offset_x, offset_y) = self.geometry();
        let padding = PIN_WINDOW_PADDING * scale;
        let size = self.pinned_window_size(id)?;
        Some(window::Settings {
            size,
            min_size: Some(Size::new(
                (PANEL_MIN_WIDTH * scale + padding * 2.0).round(),
                (PANEL_MIN_HEIGHT * scale + padding * 2.0).round(),
            )),
            position: window::Position::Specific(Point::new(
                (offset_x + panel.x * scale - padding).round(),
                (offset_y + panel.y * scale - padding).round(),
            )),
            resizable: true,
            decorations: false,
            transparent: true,
            blur: true,
            level: window::Level::AlwaysOnTop,
            exit_on_close_request: false,
            platform_specific: window::settings::PlatformSpecific {
                application_id: format!("{}.{}", kwin::APP_ID, id.slug()),
                ..Default::default()
            },
            ..window::Settings::default()
        })
    }

    fn panel_for_window(&self, id: window::Id) -> Option<PanelId> {
        self.panel_windows
            .iter()
            .find(|(_, window)| **window == id)
            .map(|(panel, _)| *panel)
    }

    pub fn title(&self, id: window::Id) -> String {
        if self.window == Some(id) {
            return WINDOW_TITLE.to_owned();
        }
        if self.notification_window == Some(id) {
            return kwin::NOTIFICATIONS_TITLE.to_owned();
        }
        self.panel_for_window(id)
            .map(|panel| format!("{}{}", kwin::PANEL_TITLE_PREFIX, panel.title()))
            .unwrap_or_else(|| WINDOW_TITLE.to_owned())
    }

    fn panel_layer(
        &self,
        id: PanelId,
        scale: f32,
        offset_x: f32,
        offset_y: f32,
    ) -> Element<'_, Message> {
        let Some(panel) = self.settings.panel(id) else {
            return Space::new().into();
        };

        let reveal = self.panel_reveal(id);
        let animation_style = self.panel_animation_style();
        let (motion, factor) = panel_motion(animation_style, reveal);
        let fade = if animation_style.fades() { reveal } else { 1.0 };

        let logical_width = panel.width * factor;
        let logical_height = panel.height * factor;
        let logical_x = panel.x + (panel.width - logical_width) / 2.0;
        let logical_y = panel.y + (panel.height - logical_height) / 2.0 + motion;

        // Snap panel surfaces to physical logical pixels. Fractional panel
        // offsets would force iced's SVG atlas and text to be resampled by the
        // GPU, which is what makes small icons look soft on scaled desktops.
        let x = (offset_x + logical_x * scale).round();
        let y = (offset_y + logical_y * scale).round();
        let width = (logical_width * scale).round().max(1.0);
        let height = (logical_height * scale).round().max(1.0);

        let active = self.focused == Some(id);
        let frame = self.panel_content(id, scale, active, fade);
        let handles = widgets::panel_resize_handles(id, width, height, scale, false);

        container(
            container(
                stack(vec![frame, handles])
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .width(Length::Fixed(width))
            .height(Length::Fixed(height)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Start)
        .align_y(Alignment::Start)
        .padding(Padding {
            top: y,
            right: 0.0,
            bottom: 0.0,
            left: x,
        })
        .into()
    }

    fn panel_content(
        &self,
        id: PanelId,
        scale: f32,
        active: bool,
        fade: f32,
    ) -> Element<'_, Message> {
        let Some(panel) = self.settings.panel(id) else {
            return Space::new().into();
        };
        let pin_status = self
            .pin_status
            .get(&id)
            .copied()
            .unwrap_or(if panel.pinned {
                PinStatus::Pending
            } else {
                PinStatus::Unpinned
            });
        let inner: Element<'_, Message> = if id.has_chrome() {
            column![
                title_bar(
                    id,
                    panel_icon(id),
                    id.title(),
                    panel.pinned,
                    pin_status,
                    active,
                    scale,
                ),
                panels::body(self, id),
            ]
            .into()
        } else {
            container(panels::body(self, id))
                .padding(Padding {
                    top: sized(10.0, scale),
                    right: sized(12.0, scale),
                    bottom: sized(10.0, scale),
                    left: sized(12.0, scale),
                })
                .into()
        };
        panel_frame(&self.settings.appearance, active, fade, inner)
    }

    fn toasts_layer(&self, scale: f32) -> Element<'_, Message> {
        let settings = &self.settings.toast;
        let mut column = column![].spacing(NOTIFICATION_SPACING * scale);
        for toast in self.toasts.iter().rev() {
            column = column.push(toast::view(
                toast,
                settings,
                self.settings.appearance.animations,
                scale,
            ));
        }
        container(column)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Self::notification_alignment(settings.x))
            .align_y(Self::notification_alignment(settings.y))
            .padding(NOTIFICATION_PADDING * scale)
            .into()
    }

    fn notification_alignment(value: f32) -> Alignment {
        let value = value.clamp(0.0, 1.0);
        if value <= 0.34 {
            Alignment::Start
        } else if value >= 0.66 {
            Alignment::End
        } else {
            Alignment::Center
        }
    }

    fn geometry(&self) -> (f32, f32, f32) {
        let scale = (self.window_size.width / DESIGN_WIDTH)
            .min(self.window_size.height / DESIGN_HEIGHT)
            .clamp(0.4, 4.0);
        let offset_x = (self.window_size.width - DESIGN_WIDTH * scale) / 2.0;
        let offset_y = (self.window_size.height - DESIGN_HEIGHT * scale) / 2.0;
        (scale, offset_x, offset_y)
    }

    fn show(&mut self) -> Task<Message> {
        let current = self.transition.progress();
        self.shown = true;
        self.started = Instant::now();
        self.animating_until = Instant::now() + MIN_SHOW;
        let animations = self.settings.animations();
        self.transition = if animations && current < 0.999 {
            Transition {
                start: Instant::now(),
                from: current,
                target: 1.0,
                duration: transition_span(&self.settings) * (1.0 - current).max(0.08),
            }
        } else {
            Transition::settled(1.0)
        };
        let mut tasks = Vec::new();
        if self.surface_hidden {
            self.surface_hidden = false;
            let display = self.settings.display.clone();
            std::thread::spawn(move || kwin::invoke_show(&display));
            if let Some(id) = self.window {
                tasks.push(window::minimize(id, false));
            }
        }
        if let Some(id) = self.window {
            tasks.push(window::gain_focus(id));
        }
        tasks.push(self.sync_pinned_windows());
        tasks.push(self.sync_notification_window());
        if !self.preview && self.last_data_refresh.elapsed() > Duration::from_secs(20) {
            tasks.push(self.refresh());
        }
        Task::batch(tasks)
    }

    fn hide(&mut self) -> Task<Message> {
        self.shown = false;
        if !self.settings.animations() {
            return self.finish_hide();
        }
        let current = self.transition.progress();
        if current <= 0.001 {
            return self.finish_hide();
        }
        self.transition = Transition {
            start: Instant::now(),
            from: current,
            target: 0.0,
            duration: self.settings.animation.duration() * current,
        };
        Task::none()
    }

    fn save(&self) {
        style::install_theme(
            &self.settings.theme,
            &self.settings.appearance,
            &self.settings.animation,
        );
        self.settings.save();
    }

    fn refresh(&mut self) -> Task<Message> {
        if self.preview || self.data_refreshing {
            return Task::none();
        }
        self.data_generation = self.data_generation.wrapping_add(1);
        self.data_refreshing = true;
        let generation = self.data_generation;
        Task::perform(async { data::load() }, move |snapshot| {
            Message::DataLoaded(generation, snapshot)
        })
    }

    fn sync_session(&mut self, notify: bool) {
        let next = data::live_session();
        let previous = self.data.session.clone();
        if previous == next {
            return;
        }
        let previous_game = self.game_title(previous.as_ref());
        let next_game = self.game_title(next.as_ref());
        if previous.as_ref().map(|session| session.place_id)
            != next.as_ref().map(|session| session.place_id)
        {
            self.data.game = None;
        }
        self.data.session = next.clone();
        if !notify {
            return;
        }
        match (&previous, &next) {
            (None, Some(_)) => self.notify(
                "Server joined",
                next_game.as_deref().unwrap_or("Roblox session started"),
                ToastKind::Server,
            ),
            (Some(_), None) => self.notify(
                "Server left",
                previous_game.as_deref().unwrap_or("Roblox session ended"),
                ToastKind::Hint,
            ),
            (Some(previous), Some(next))
                if previous.place_id != next.place_id || previous.job_id != next.job_id =>
            {
                self.notify(
                    "Server joined",
                    next_game.as_deref().unwrap_or("Roblox session changed"),
                    ToastKind::Server,
                )
            }
            _ => {}
        }
    }

    fn game_title(&self, session: Option<&data::Session>) -> Option<String> {
        let place_id = session?.place_id;
        if let Some(game) = &self.data.game
            && game.place_id == place_id
        {
            return Some(game.name.clone());
        }
        match &self.data.history {
            data::Load::Ready(history) => history
                .iter()
                .find(|game| game.place_id == place_id)
                .map(|game| game.name.clone()),
            _ => None,
        }
    }

    fn launch(&mut self, target: LaunchTarget) -> Task<Message> {
        if target.place_id == 0 {
            self.notify(
                "Roblox",
                "This experience has no launchable place id.",
                ToastKind::General,
            );
            return Task::none();
        }
        if self.preview {
            self.notify(
                "Preview",
                "Launching is disabled while preview data is shown.",
                ToastKind::Hint,
            );
            return Task::none();
        }
        let Some(uri) = launch_uri(&target) else {
            self.notify(
                "Roblox",
                "This launch target is not valid.",
                ToastKind::General,
            );
            return Task::none();
        };
        match std::process::Command::new("xdg-open").arg(&uri).spawn() {
            Ok(_) => self.notify(
                "Roblox",
                "Opening the experience through Quadra's Roblox handler.",
                ToastKind::Server,
            ),
            Err(error) => self.notify("Roblox", &error.to_string(), ToastKind::General),
        }
        Task::none()
    }

    fn open_external_browser(&mut self) -> Task<Message> {
        let address = self.browser.address.trim();
        if !(address.starts_with("https://") || address.starts_with("http://")) {
            self.notify(
                "Browser",
                "Enter an http:// or https:// address.",
                ToastKind::General,
            );
            return Task::none();
        }
        match std::process::Command::new("xdg-open").arg(address).spawn() {
            Ok(_) => {}
            Err(error) => self.notify("Browser", &error.to_string(), ToastKind::General),
        }
        Task::none()
    }

    fn notify(&mut self, title: &str, message: &str, kind: ToastKind) {
        let id = self.next_toast;
        self.next_toast += 1;
        let toast = Toast::new(
            id,
            title,
            message,
            kind,
            self.settings.toast.duration_seconds,
        );
        self.toasts.push(toast);
        self.animating_until = Instant::now() + MIN_SHOW;
    }

    fn take_screenshot(&self) {
        let Some(path) = &self.screenshot else {
            return;
        };
        let status = std::process::Command::new("timeout")
            .arg("10")
            .arg("spectacle")
            .arg("-a")
            .arg("-b")
            .arg("-n")
            .arg("-o")
            .arg(path)
            .status();
        match status {
            Ok(status) if status.success() => {
                println!("Overlay screenshot saved to {}", path.display())
            }
            Ok(status) => eprintln!("Spectacle exited with {status}"),
            Err(error) => eprintln!("Couldn't run spectacle: {error}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PanelToggle<W> {
    opened: bool,
    closed_window: Option<W>,
}

/// Flip a panel and, when closing, forget its native window immediately. The
/// compositor closes that window asynchronously; keeping the mapping until its
/// `WindowClosed` event would make a quick reopen reuse a window already going
/// away, leaving the panel marked open with nothing on screen.
fn toggle_panel<W>(
    settings: &mut OverlaySettings,
    windows: &mut HashMap<PanelId, W>,
    id: PanelId,
) -> PanelToggle<W> {
    settings.toggle(id);
    let opened = settings.open(id);
    let closed_window = if opened { None } else { windows.remove(&id) };
    PanelToggle {
        opened,
        closed_window,
    }
}

/// `window::open` resolves asynchronously. By the time its `PanelOpened`
/// arrives, a quick toggle may have closed the panel or opened a newer window;
/// only accept the event while the panel is open and this is its window.
fn accept_panel_window<W: PartialEq>(open: bool, current: Option<&W>, incoming: &W) -> bool {
    open && current.is_none_or(|current| current == incoming)
}

fn transition_span(settings: &OverlaySettings) -> f32 {
    let base = settings.animation.duration();
    if settings.animation.stagger {
        base + settings.animation.stagger_ms as f32 / 1000.0 * 7.5
    } else {
        base
    }
}

/// The visible screen edges expressed in the panel layout's design space.
/// The overlay letterboxes its 1600x900 canvas on non-16:9 displays, so using
/// the canvas bounds alone would leave a gap at the real screen edges.
fn panel_screen_bounds(
    window_size: Size,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
) -> (f32, f32, f32, f32) {
    let scale = scale.max(0.1);
    (
        -offset_x / scale,
        (window_size.width - offset_x) / scale,
        -offset_y / scale,
        (window_size.height - offset_y) / scale,
    )
}

fn panel_drag_bounds(
    window_size: Size,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    panel_width: f32,
    panel_height: f32,
) -> (f32, f32, f32, f32) {
    let (min_x, right, min_y, bottom) = panel_screen_bounds(window_size, scale, offset_x, offset_y);
    let max_x = (right - panel_width).max(min_x);
    let max_y = (bottom - panel_height).max(min_y);
    (min_x, max_x, min_y, max_y)
}

fn resize_panel_rect(
    origin: (f32, f32, f32, f32),
    edge: ResizeEdge,
    delta_x: f32,
    delta_y: f32,
    bounds: (f32, f32, f32, f32),
) -> (f32, f32, f32, f32) {
    let (x, y, width, height) = origin;
    let (left, right, top, bottom) = bounds;
    let right_edge = x + width;
    let bottom_edge = y + height;
    let mut new_x = x;
    let mut new_y = y;
    let mut new_width = width;
    let mut new_height = height;

    if edge.left() {
        let max_left = (right_edge - PANEL_MIN_WIDTH).max(left);
        new_x = (x + delta_x).clamp(left, max_left);
        new_width = right_edge - new_x;
    } else if edge.right() {
        let min_right = x + PANEL_MIN_WIDTH;
        let max_right = right.max(min_right);
        let new_right = (right_edge + delta_x).clamp(min_right, max_right);
        new_width = new_right - x;
    }

    if edge.top() {
        let max_top = (bottom_edge - PANEL_MIN_HEIGHT).max(top);
        new_y = (y + delta_y).clamp(top, max_top);
        new_height = bottom_edge - new_y;
    } else if edge.bottom() {
        let min_bottom = y + PANEL_MIN_HEIGHT;
        let max_bottom = bottom.max(min_bottom);
        let new_bottom = (bottom_edge + delta_y).clamp(min_bottom, max_bottom);
        new_height = new_bottom - y;
    }

    (new_x, new_y, new_width, new_height)
}

/// Clamp a panel to the screen and pull it flush to an edge when it is close.
/// The threshold is in design units; at the usual 1.2x scale it is about 14 px.
fn snap_panel_axis(value: f32, min: f32, max: f32) -> f32 {
    let max = max.max(min);
    let value = value.clamp(min, max);
    if value - min <= EDGE_SNAP_DISTANCE {
        min
    } else if max - value <= EDGE_SNAP_DISTANCE {
        max
    } else {
        value
    }
}

/// Snap a dragged panel to the nearest edge or centre line of another open
/// panel. Adjacency candidates place the panels flush against each other;
/// the shared alignment candidates keep columns and rows straight.
fn snap_panel_to_neighbors(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    neighbors: &[PanelRect],
) -> (f32, f32) {
    let mut snapped_x = x;
    let mut nearest_x = EDGE_SNAP_DISTANCE;
    let mut snapped_y = y;
    let mut nearest_y = EDGE_SNAP_DISTANCE;

    for neighbor in neighbors {
        let x_candidates = [
            neighbor.x,
            neighbor.x + neighbor.width - width,
            neighbor.x - width,
            neighbor.x + neighbor.width,
            neighbor.x + (neighbor.width - width) / 2.0,
        ];
        for candidate in x_candidates {
            let distance = (candidate - x).abs();
            if distance < nearest_x {
                nearest_x = distance;
                snapped_x = candidate;
            }
        }

        let y_candidates = [
            neighbor.y,
            neighbor.y + neighbor.height - height,
            neighbor.y - height,
            neighbor.y + neighbor.height,
            neighbor.y + (neighbor.height - height) / 2.0,
        ];
        for candidate in y_candidates {
            let distance = (candidate - y).abs();
            if distance < nearest_y {
                nearest_y = distance;
                snapped_y = candidate;
            }
        }
    }

    (snapped_x, snapped_y)
}

fn main_window_settings() -> window::Settings {
    let size = std::env::var_os("QUADRA_OVERLAY_SIZE")
        .and_then(|text| {
            let text = text.to_string_lossy();
            let mut parts = text
                .split(['x', ','])
                .filter_map(|part| part.trim().parse::<f32>().ok());
            match (parts.next(), parts.next()) {
                (Some(width), Some(height)) => Some(Size::new(width.max(640.0), height.max(360.0))),
                _ => None,
            }
        })
        .unwrap_or_else(|| Size::new(DESIGN_WIDTH, DESIGN_HEIGHT));
    window::Settings {
        size,
        position: window::Position::Specific(Point::ORIGIN),
        resizable: true,
        decorations: false,
        transparent: true,
        blur: true,
        level: window::Level::AlwaysOnTop,
        exit_on_close_request: false,
        platform_specific: window::settings::PlatformSpecific {
            application_id: kwin::APP_ID.to_owned(),
            ..Default::default()
        },
        ..window::Settings::default()
    }
}

fn ease(amount: f32, easing: Easing) -> f32 {
    let amount = amount.clamp(0.0, 1.0);
    let eased = match easing {
        Easing::Linear => amount,
        Easing::EaseOut => 1.0 - (1.0 - amount).powi(3),
        Easing::EaseInOut => {
            if amount < 0.5 {
                4.0 * amount * amount * amount
            } else {
                1.0 - (-2.0 * amount + 2.0).powi(3) / 2.0
            }
        }
        Easing::EaseOutBack => {
            let c1 = 1.70158;
            let c3 = c1 + 1.0;
            1.0 + c3 * (amount - 1.0).powi(3) + c1 * (amount - 1.0).powi(2)
        }
    };
    eased.clamp(0.0, 1.0)
}

fn panel_motion(style: AnimationStyle, reveal: f32) -> (f32, f32) {
    let missing = 1.0 - reveal.clamp(0.0, 1.0);
    match style {
        AnimationStyle::None | AnimationStyle::Fade => (0.0, 1.0),
        AnimationStyle::SlideUp => (missing * 24.0, 1.0),
        AnimationStyle::SlideDown => (-missing * 24.0, 1.0),
        AnimationStyle::Scale => (0.0, 0.96 + 0.04 * reveal),
        AnimationStyle::ScaleFade => (0.0, 0.96 + 0.04 * reveal),
        AnimationStyle::SlideFade => (missing * 24.0, 1.0),
        AnimationStyle::Fishstrap => (missing * 20.0, 0.965 + 0.035 * reveal),
    }
}

fn tick_stream() -> impl iced::futures::Stream<Item = ()> + use<> {
    let (sender, receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        loop {
            if sender.send_blocking(()).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    });
    receiver
}

fn poll_stream() -> impl iced::futures::Stream<Item = ()> + use<> {
    let (sender, receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(30));
            if sender.send_blocking(()).is_err() {
                break;
            }
        }
    });
    receiver
}

fn is_safe_job_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

fn launch_uri(target: &LaunchTarget) -> Option<String> {
    if target.place_id == 0 {
        return None;
    }
    let mut uri = format!("roblox://experiences/start?placeId={}", target.place_id);
    if let Some(access_code) = target
        .access_code
        .as_deref()
        .filter(|code| is_safe_job_id(code))
    {
        uri.push_str("&accessCode=");
        uri.push_str(access_code);
    } else if let Some(job_id) = target
        .job_id
        .as_deref()
        .filter(|job_id| is_safe_job_id(job_id))
    {
        uri.push_str("&gameInstanceId=");
        uri.push_str(job_id);
    }
    Some(uri)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_alignment_centers_mid_screen_placements() {
        assert_eq!(Overlay::notification_alignment(0.0), Alignment::Start);
        assert_eq!(Overlay::notification_alignment(0.5), Alignment::Center);
        assert_eq!(Overlay::notification_alignment(1.0), Alignment::End);
    }

    #[test]
    fn panel_dragging_stops_at_screen_edges_and_snaps() {
        let bounds = panel_drag_bounds(Size::new(1920.0, 1080.0), 1.2, 0.0, 0.0, 300.0, 200.0);
        assert!(bounds.0.abs() < 0.01);
        assert!((bounds.1 - 1300.0).abs() < 0.01);
        assert!(bounds.2.abs() < 0.01);
        assert!((bounds.3 - 700.0).abs() < 0.01);
        assert_eq!(snap_panel_axis(600.0, bounds.0, bounds.1), 600.0);
        assert_eq!(snap_panel_axis(-500.0, bounds.0, bounds.1), 0.0);
        assert!((snap_panel_axis(1300.0 - 4.0, bounds.0, bounds.1) - 1300.0).abs() < 0.01);
        assert!((snap_panel_axis(9999.0, bounds.0, bounds.1) - 1300.0).abs() < 0.01);
    }

    #[test]
    fn panel_resize_keeps_the_opposite_edge_fixed() {
        let bounds = (0.0, 1600.0, 0.0, 900.0);
        let origin = (100.0, 100.0, 300.0, 200.0);
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::East, 50.0, 0.0, bounds),
            (100.0, 100.0, 350.0, 200.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::West, 50.0, 0.0, bounds),
            (150.0, 100.0, 250.0, 200.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::South, 0.0, 20.0, bounds),
            (100.0, 100.0, 300.0, 220.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::North, 0.0, 20.0, bounds),
            (100.0, 120.0, 300.0, 180.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::NorthWest, 20.0, 10.0, bounds),
            (120.0, 110.0, 280.0, 190.0)
        );
    }

    #[test]
    fn panel_resize_respects_minimum_and_screen_bounds() {
        let bounds = (0.0, 1600.0, 0.0, 900.0);
        let origin = (100.0, 100.0, 300.0, 200.0);
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::East, -500.0, 0.0, bounds),
            (100.0, 100.0, PANEL_MIN_WIDTH, 200.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::West, 500.0, 0.0, bounds),
            (240.0, 100.0, PANEL_MIN_WIDTH, 200.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::South, 0.0, -500.0, bounds),
            (100.0, 100.0, 300.0, PANEL_MIN_HEIGHT)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::North, 0.0, 500.0, bounds),
            (100.0, 210.0, 300.0, PANEL_MIN_HEIGHT)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::East, 2000.0, 0.0, bounds),
            (100.0, 100.0, 1500.0, 200.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::West, -2000.0, 0.0, bounds),
            (0.0, 100.0, 400.0, 200.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::South, 0.0, 2000.0, bounds),
            (100.0, 100.0, 300.0, 800.0)
        );
        assert_eq!(
            resize_panel_rect(origin, ResizeEdge::North, 0.0, -2000.0, bounds),
            (100.0, 0.0, 300.0, 300.0)
        );
    }

    #[test]
    fn resize_edges_use_the_native_resize_cursors() {
        assert_eq!(
            ResizeEdge::North.cursor(),
            mouse::Interaction::ResizingVertically
        );
        assert_eq!(
            ResizeEdge::East.cursor(),
            mouse::Interaction::ResizingHorizontally
        );
        assert_eq!(
            ResizeEdge::NorthWest.cursor(),
            mouse::Interaction::ResizingDiagonallyDown
        );
        assert_eq!(
            ResizeEdge::NorthEast.cursor(),
            mouse::Interaction::ResizingDiagonallyUp
        );
        assert_eq!(
            ResizeEdge::SouthWest.cursor(),
            mouse::Interaction::ResizingDiagonallyUp
        );
        assert_eq!(
            ResizeEdge::SouthEast.cursor(),
            mouse::Interaction::ResizingDiagonallyDown
        );
    }

    #[test]
    fn panel_drag_bounds_follow_letterboxed_screen_edges() {
        let bounds = panel_drag_bounds(Size::new(2560.0, 1080.0), 1.2, 320.0, 0.0, 300.0, 200.0);
        assert!((bounds.0 + 266.666).abs() < 0.01);
        assert!((bounds.1 - 1566.666).abs() < 0.01);
        assert!(bounds.2.abs() < 0.01);
        assert!((bounds.3 - 700.0).abs() < 0.01);
    }

    #[test]
    fn panel_drags_snap_to_neighboring_panel_edges_and_rows() {
        let neighbor = PanelRect {
            x: 100.0,
            y: 100.0,
            width: 300.0,
            height: 200.0,
        };
        assert_eq!(
            snap_panel_to_neighbors(103.0, 104.0, 200.0, 100.0, &[neighbor]),
            (100.0, 100.0)
        );
        assert_eq!(
            snap_panel_to_neighbors(402.0, 104.0, 200.0, 100.0, &[neighbor]),
            (400.0, 100.0)
        );
        assert_eq!(
            snap_panel_to_neighbors(104.0, 303.0, 200.0, 100.0, &[neighbor]),
            (100.0, 300.0)
        );
        assert_eq!(
            snap_panel_to_neighbors(198.0, 152.0, 100.0, 100.0, &[neighbor]),
            (200.0, 150.0)
        );
        assert_eq!(
            snap_panel_to_neighbors(500.0, 500.0, 100.0, 100.0, &[neighbor]),
            (500.0, 500.0)
        );
    }

    #[test]
    fn private_launches_use_access_code_and_redact_debug_output() {
        let target = LaunchTarget {
            place_id: 42,
            job_id: None,
            access_code: Some("abc-123".to_owned()),
        };
        assert_eq!(
            launch_uri(&target).as_deref(),
            Some("roblox://experiences/start?placeId=42&accessCode=abc-123")
        );
        let debug = format!("{target:?}");
        assert!(!debug.contains("abc-123"));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    fn public_and_invalid_launch_targets_are_handled() {
        let target = LaunchTarget {
            place_id: 42,
            job_id: Some("job-1".to_owned()),
            access_code: None,
        };
        assert_eq!(
            launch_uri(&target).as_deref(),
            Some("roblox://experiences/start?placeId=42&gameInstanceId=job-1")
        );
        let unsafe_target = LaunchTarget {
            place_id: 42,
            job_id: Some("bad&code".to_owned()),
            access_code: None,
        };
        assert_eq!(
            launch_uri(&unsafe_target).as_deref(),
            Some("roblox://experiences/start?placeId=42")
        );
        assert!(
            launch_uri(&LaunchTarget {
                place_id: 0,
                job_id: None,
                access_code: None,
            })
            .is_none()
        );
    }
}

fn round_to(value: f32, steps: f32) -> f32 {
    (value * steps).round() / steps
}

#[cfg(test)]
mod animation_tests {
    use super::*;

    #[test]
    fn easing_stays_bounded_and_reaches_both_ends() {
        for easing in Easing::ALL {
            assert!((ease(0.0, easing) - 0.0).abs() < 0.001);
            assert!((ease(1.0, easing) - 1.0).abs() < 0.001);
            for step in 0..=20 {
                let value = ease(step as f32 / 20.0, easing);
                assert!((0.0..=1.0).contains(&value));
            }
        }
    }

    #[test]
    fn a_late_panel_open_is_rejected_after_close_or_reopen() {
        assert!(
            !accept_panel_window(false, None, &1),
            "a closed panel must reject its late window"
        );
        assert!(accept_panel_window(true, None, &1));
        assert!(
            accept_panel_window(true, Some(&1), &1),
            "the duplicate event for the current window is harmless"
        );
        assert!(
            !accept_panel_window(true, Some(&2), &1),
            "a stale window must not overwrite the newer one"
        );
    }

    #[test]
    fn closing_a_panel_forgets_its_window_before_a_quick_reopen() {
        let id = PanelId::Servers;
        let mut settings = OverlaySettings::default();
        settings.set_open(id, true);
        let mut windows: HashMap<PanelId, u64> = HashMap::new();
        windows.insert(id, 11);

        let closed = toggle_panel(&mut settings, &mut windows, id);
        assert!(!closed.opened);
        assert_eq!(closed.closed_window, Some(11));
        assert!(
            !windows.contains_key(&id),
            "a closing window must not block reopening"
        );

        let reopened = toggle_panel(&mut settings, &mut windows, id);
        assert!(reopened.opened);
        assert_eq!(reopened.closed_window, None);
        assert!(settings.open(id));
    }

    #[test]
    fn fishstrap_lifts_scales_and_fades_at_the_same_time() {
        let (offset, scale) = panel_motion(AnimationStyle::Fishstrap, 0.0);
        assert!(offset > 0.0);
        assert!(scale < 1.0);
        assert!(AnimationStyle::Fishstrap.fades());
        let (offset, scale) = panel_motion(AnimationStyle::Fishstrap, 1.0);
        assert!(offset.abs() < 0.001);
        assert!((scale - 1.0).abs() < 0.001);
    }

    #[test]
    fn stagger_extends_the_transition_without_changing_the_base_duration() {
        let mut settings = OverlaySettings::default();
        settings.animation.duration_ms = 240;
        settings.animation.stagger = false;
        assert!((transition_span(&settings) - 0.24).abs() < 0.001);
        settings.animation.stagger = true;
        settings.animation.stagger_ms = 40;
        assert!((transition_span(&settings) - 0.54).abs() < 0.001);
    }
}

pub(crate) fn panel_icon(id: PanelId) -> Icon {
    match id {
        PanelId::Servers => Icon::Servers,
        PanelId::Badges => Icon::Badges,
        PanelId::Games => Icon::Games,
        PanelId::Notes => Icon::Notes,
        PanelId::History => Icon::History,
        PanelId::Settings => Icon::Settings,
        PanelId::Browser => Icon::Browser,
        PanelId::Privacy => Icon::Eye,
    }
}
