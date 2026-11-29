mod app;
mod cli;
mod data;
mod dock;
mod icons;
mod kwin;
mod mock;
mod notes;
mod panels;
mod settings;
mod style;
mod toast;
mod widgets;

use app::Overlay;
use iced::window;
use iced::{Point, Size};

const INTER: &[u8] = include_bytes!("../assets/Inter.ttf");
const JETBRAINS: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono.ttf");

fn main() -> iced::Result {
    if cli::toggle_only() {
        match kwin::send(kwin::Command::Toggle) {
            Ok(()) => return Ok(()),
            Err(error) => {
                eprintln!("Quadra's overlay isn't running: {error}");
                std::process::exit(1);
            }
        }
    }

    if let Err(error) = kwin::start() {
        eprintln!("Couldn't start the overlay's DBus service: {error}");
    }

    let screenshot = cli::screenshot();
    let size = if screenshot.is_some() {
        Size::new(settings::DESIGN_WIDTH, settings::DESIGN_HEIGHT)
    } else {
        environment_size()
    };

    let window = window::Settings {
        size,
        position: window::Position::Specific(Point::ORIGIN),
        resizable: cli::windowed(),
        decorations: false,
        transparent: true,
        blur: true,
        level: window::Level::AlwaysOnTop,
        exit_on_close_request: false,
        platform_specific: window::settings::PlatformSpecific {
            application_id: "org.quadrahq.QuadraOverlay".to_owned(),
            ..Default::default()
        },
        ..window::Settings::default()
    };

    iced::application(Overlay::boot, Overlay::update, Overlay::view)
        .title(app::WINDOW_TITLE)
        .subscription(Overlay::subscription)
        .theme(overlay_theme)
        .style(overlay_style)
        .default_font(style::FONT)
        .font(INTER)
        .font(JETBRAINS)
        .window(window)
        .antialiasing(true)
        .run()
}

fn overlay_theme(_state: &Overlay) -> iced::Theme {
    style::iced_theme()
}

fn overlay_style(_state: &Overlay, theme: &iced::Theme) -> iced::theme::Style {
    style::app_style(theme)
}

fn environment_size() -> Size {
    if let Some(size) = std::env::var_os("QUADRA_OVERLAY_SIZE") {
        let text = size.to_string_lossy();
        let mut parts = text
            .split(['x', ','])
            .filter_map(|part| part.trim().parse::<f32>().ok());
        if let (Some(width), Some(height)) = (parts.next(), parts.next()) {
            return Size::new(width.max(640.0), height.max(360.0));
        }
    }
    Size::new(settings::DESIGN_WIDTH, settings::DESIGN_HEIGHT)
}
