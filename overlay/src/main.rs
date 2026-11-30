mod app;
mod cli;
mod data;
mod dock;
mod focus;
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

const INTER: &[u8] = include_bytes!("../assets/Inter.ttf");
const JETBRAINS: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono.ttf");

fn main() -> iced::Result {
    if cli::install_kwin_script() {
        let settings = settings::OverlaySettings::load();
        let Some(shortcut) =
            settings::Shortcut::parse(&settings.shortcut).filter(settings::Shortcut::is_safe)
        else {
            eprintln!("Pick a shortcut with Ctrl or Alt and a letter");
            std::process::exit(1);
        };
        match kwin::install_script(&shortcut.to_string(), &settings.display) {
            Ok(path) => println!("{}", path.display()),
            Err(error) => {
                eprintln!("Couldn't install the KWin script: {error}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    if cli::toggle_only() {
        match kwin::send(kwin::Command::Toggle) {
            Ok(()) => return Ok(()),
            Err(error) => {
                eprintln!("Quadra's overlay isn't running: {error}");
                std::process::exit(1);
            }
        }
    }

    if cli::screenshot().is_none() && kwin::send(kwin::Command::Show).is_ok() {
        let display = settings::OverlaySettings::load().display;
        kwin::invoke_show(&display);
        return Ok(());
    }

    if let Err(error) = kwin::start() {
        eprintln!("Couldn't start the overlay's DBus service: {error}");
    }

    iced::daemon(Overlay::boot, Overlay::update, Overlay::view)
        .title(Overlay::title)
        .subscription(Overlay::subscription)
        .theme(|_: &Overlay, _| style::iced_theme())
        .style(|_: &Overlay, theme| style::app_style(theme))
        .default_font(style::FONT)
        .font(INTER)
        .font(JETBRAINS)
        .antialiasing(true)
        .run()
}
