use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

/// The shell Quadra draws around the shared Home, Servers and Settings pages.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraLayout")]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// The original Quadra shell: a top view switcher over the animated backdrop.
    #[default]
    Quadra,
    /// A compact launch-focused shell with a classic title bar and bottom navigation.
    Bootstrapper,
    /// A desktop-style shell with a permanent sidebar.
    Modern,
}

impl Choice for Layout {
    const ALL: &'static [Self] = &[Self::Quadra, Self::Bootstrapper, Self::Modern];

    fn label(self) -> &'static str {
        match self {
            Self::Quadra => "Quadra",
            Self::Bootstrapper => "Bootstrapper",
            Self::Modern => "Modern",
        }
    }
}

impl Layout {
    pub fn description(self) -> &'static str {
        match self {
            Self::Quadra => "Top navigation over the themed backdrop. This is the default.",
            Self::Bootstrapper => "A focused launcher with a title bar and bottom navigation.",
            Self::Modern => "A permanent sidebar for Home, Servers and Settings.",
        }
    }
}
