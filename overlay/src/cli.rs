use std::path::PathBuf;

pub fn screenshot() -> Option<PathBuf> {
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--screenshot" {
            return arguments.next().map(PathBuf::from);
        }
        if let Some(path) = argument.strip_prefix("--screenshot=") {
            return Some(PathBuf::from(path));
        }
    }
    None
}

pub fn toggle_only() -> bool {
    std::env::args()
        .skip(1)
        .any(|argument| argument == "--toggle")
}

pub fn install_kwin_script() -> bool {
    std::env::args()
        .skip(1)
        .any(|argument| argument == "--install-kwin-script")
}

pub fn preview() -> bool {
    std::env::args()
        .skip(1)
        .any(|argument| argument == "--preview")
}

pub fn windowed() -> bool {
    screenshot().is_some() || std::env::var_os("QUADRA_OVERLAY_WINDOWED").is_some()
}
