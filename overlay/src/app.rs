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
    DESIGN_HEIGHT, DESIGN_WIDTH, OverlaySettings, PanelId, Shortcut, ToastAnimation, ToastStyle,
};
use crate::toast::{self, Toast, ToastKind};
use crate::widgets::{panel_frame, sized, title_bar};

pub const WINDOW_TITLE: &str = "Quadra Overlay";
const MIN_SHOW: Duration = Duration::from_millis(420);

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
    Resized(window::Id, Size),
    ScreenshotReady,
    BeginDrag(PanelId),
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
    SliderHover(SliderId, f32),
    SliderCommit(SliderId),
    ShortcutChanged(String),
    InstallKWinShortcut,
    KWinInstalled(Result<PathBuf, String>),
    ResetLayout,
    OpenPrivacySettings,
    BrowserAddress(String),
    OpenBrowser,
    HideHistory(u64),
    ClearHistory,
    RestoreHistory,
    Poll,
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
    pub servers: ServersState,
    pub games: GamesState,
    pub browser: BrowserState,
    pub drag: Option<Drag>,
    pub order: Vec<PanelId>,
    pub focused: Option<PanelId>,
    pub opened_at: HashMap<PanelId, Instant>,
    pub slider_hover: Option<(SliderId, f32)>,
    pub notes_generation: u64,
    pub next_toast: u64,
    pub started: Instant,
    pub animating_until: Instant,
    pub screenshot: Option<PathBuf>,
    pub window: Option<window::Id>,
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
            servers: ServersState::default(),
            games,
            browser: BrowserState::default(),
            drag: None,
            order,
            focused: None,
            opened_at: HashMap::new(),
            slider_hover: None,
            notes_generation: 0,
            next_toast: 1,
            started: Instant::now(),
            animating_until: Instant::now() + MIN_SHOW,
            screenshot,
            window: None,
            data_loaded_once: false,
        };

        let mut tasks = Vec::new();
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

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.toasts.retain(|toast| !toast.is_done());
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
            Message::Escape => return self.hide(),
            Message::Resized(id, size) => {
                self.window = Some(id);
                self.window_size = size;
                self.scale = (size.width / DESIGN_WIDTH)
                    .min(size.height / DESIGN_HEIGHT)
                    .clamp(0.5, 4.0);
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
                self.drag = Some(Drag {
                    id,
                    anchor: None,
                    origin,
                });
                self.animating_until = Instant::now() + MIN_SHOW;
            }
            Message::ClosePanel(id) => {
                self.settings.set_open(id, false);
                self.save();
            }
            Message::PinPanel(id) => {
                if let Some(panel) = self.settings.panel_mut(id) {
                    panel.pinned = !panel.pinned;
                    let pinned = panel.pinned;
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
                }
                self.save();
            }
            Message::TogglePanel(id) => {
                self.settings.toggle(id);
                let opened = self.settings.open(id);
                if opened {
                    self.opened_at.insert(id, Instant::now());
                    self.order.retain(|panel| *panel != id);
                    self.order.push(id);
                    self.animating_until = Instant::now() + MIN_SHOW;
                }
                self.save();
                if opened
                    && !self.preview
                    && matches!(
                        id,
                        PanelId::Servers | PanelId::Badges | PanelId::Games | PanelId::History
                    )
                    && self.last_data_refresh.elapsed() > Duration::from_secs(30)
                {
                    return self.refresh();
                }
            }
            Message::CursorMoved(position) => {
                if let Some(drag) = &mut self.drag {
                    match drag.anchor {
                        None => drag.anchor = Some(position),
                        Some(anchor) => {
                            let delta = position - anchor;
                            let scale = self.scale.max(0.1);
                            let id = drag.id;
                            let (origin_x, origin_y) = drag.origin;
                            if let Some(panel) = self.settings.panel_mut(id) {
                                panel.x = (origin_x + delta.x / scale)
                                    .clamp(-panel.width / 2.0, DESIGN_WIDTH - 40.0);
                                panel.y =
                                    (origin_y + delta.y / scale).clamp(-10.0, DESIGN_HEIGHT - 40.0);
                            }
                        }
                    }
                }
            }
            Message::DragReleased => {
                if self.drag.take().is_some() {
                    self.save();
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
            Message::ToastClose(id) => self.toasts.retain(|toast| toast.id != id),
            Message::SetToastStyle(style) => {
                self.settings.toast.style = style;
                self.save();
            }
            Message::SetToastAnimation(animation) => {
                self.settings.toast.animation = animation;
                self.save();
            }
            Message::SliderHover(id, fraction) => {
                self.slider_hover = Some((id, fraction.clamp(0.0, 1.0)));
            }
            Message::SliderCommit(id) => {
                let Some((hovered, fraction)) = self.slider_hover else {
                    return Task::none();
                };
                if hovered != id {
                    return Task::none();
                }
                let fraction = fraction.clamp(0.0, 1.0);
                match id {
                    SliderId::PanelOpacity => {
                        self.settings.appearance.opacity = round_to(0.5 + fraction * 0.5, 100.0)
                    }
                    SliderId::ToastX => self.settings.toast.x = round_to(fraction, 100.0),
                    SliderId::ToastY => self.settings.toast.y = round_to(fraction, 100.0),
                    SliderId::CornerRadius => {
                        self.settings.toast.corner_radius = (fraction * 20.0).round()
                    }
                    SliderId::ToastScale => {
                        self.settings.toast.scale = round_to(0.8 + fraction * 0.6, 100.0)
                    }
                    SliderId::ToastOpacity => {
                        self.settings.toast.opacity = round_to(0.5 + fraction * 0.5, 100.0)
                    }
                    SliderId::Duration => {
                        self.settings.toast.duration_seconds =
                            (3.0 + fraction * 12.0).round() as u32
                    }
                }
                self.save();
            }
            Message::ShortcutChanged(text) => {
                self.settings.shortcut = text;
                self.save();
            }
            Message::InstallKWinShortcut => {
                let result = Shortcut::parse(&self.settings.shortcut)
                    .filter(Shortcut::is_safe)
                    .map(|shortcut| kwin::install_script(&shortcut.to_string()))
                    .unwrap_or_else(|| {
                        Err("Pick a shortcut with Ctrl or Alt and a letter".to_owned())
                    });
                return Task::done(Message::KWinInstalled(result));
            }
            Message::KWinInstalled(Ok(path)) => self.notify(
                "KWin script installed",
                &format!(
                    "Enable it in System Settings → KWin Scripts. {}",
                    path.display()
                ),
                ToastKind::General,
            ),
            Message::KWinInstalled(Err(error)) => {
                self.notify("KWin script", &error, ToastKind::General)
            }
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
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let (scale, offset_x, offset_y) = self.geometry();
        let mut layers: Vec<Element<'_, Message>> = Vec::new();

        for id in &self.order {
            if self.settings.open(*id) {
                layers.push(self.panel_layer(*id, scale, offset_x, offset_y));
            }
        }

        if self.settings.dock_visible {
            let slide = if self.settings.appearance.animations {
                let progress = (self.started.elapsed().as_secs_f32() / 0.38).clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - progress).powi(3);
                (1.0 - eased) * 90.0
            } else {
                0.0
            };
            layers.push(
                container(dock::view(self))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(Padding {
                        top: 0.0,
                        right: 0.0,
                        bottom: 14.0 + slide,
                        left: 0.0,
                    })
                    .into(),
            );
        }

        if !self.toasts.is_empty() {
            layers.push(self.toasts_layer(scale));
        }

        stack(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            window::resize_events().map(|(id, size)| Message::Resized(id, size)),
            Subscription::run(|| kwin::stream()).map(Message::Compositor),
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::Escape),
                _ => None,
            }),
        ];

        if self.shown && !self.preview {
            subscriptions.push(Subscription::run(poll_stream).map(|()| Message::Poll));
        }

        if self.drag.is_some() {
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
        if !self.shown {
            return false;
        }
        !self.toasts.is_empty()
            || Instant::now() < self.animating_until
            || self.opened_at.values().any(|at| at.elapsed() < MIN_SHOW)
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

        let reveal = if self.settings.appearance.animations {
            let elapsed = self.opened_at.get(&id).map_or(MIN_SHOW, |at| at.elapsed());
            let progress: f32 = (elapsed.as_secs_f32() / 0.30).clamp(0.0, 1.0);
            1.0 - (1.0 - progress).powi(3)
        } else {
            1.0
        };

        let animation = (1.0 - reveal) * 12.0;

        let x = offset_x + panel.x * scale;
        let y = offset_y + panel.y * scale + (12.0 - animation);
        let width = panel.width * scale;
        let height = panel.height * scale;

        let active = self.focused == Some(id);

        let inner: Element<'_, Message> = if id.has_chrome() {
            column![
                title_bar(id, panel_icon(id), id.title(), panel.pinned, scale),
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

        let frame = panel_frame(&self.settings.appearance, active, reveal, inner);

        container(
            container(frame)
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

    fn toasts_layer(&self, scale: f32) -> Element<'_, Message> {
        let settings = &self.settings.toast;
        let mut column = column![].spacing(8.0);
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
            .align_x(if settings.x >= 0.5 {
                Alignment::End
            } else {
                Alignment::Start
            })
            .align_y(if settings.y >= 0.5 {
                Alignment::End
            } else {
                Alignment::Start
            })
            .padding(16.0)
            .into()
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
        self.shown = true;
        self.started = Instant::now();
        self.animating_until = Instant::now() + MIN_SHOW;
        let mut tasks = Vec::new();
        if let Some(id) = self.window {
            tasks.push(window::minimize(id, false));
            tasks.push(window::gain_focus(id));
        }
        if !self.preview && self.last_data_refresh.elapsed() > Duration::from_secs(20) {
            tasks.push(self.refresh());
        }
        Task::batch(tasks)
    }

    fn hide(&mut self) -> Task<Message> {
        self.shown = false;
        match self.window {
            Some(id) => window::minimize(id, true),
            None => Task::none(),
        }
    }

    fn save(&self) {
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

fn panel_icon(id: PanelId) -> Icon {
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
