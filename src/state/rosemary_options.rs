use super::Choice;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Renderer {
    #[default]
    #[serde(rename = "automatic")]
    Automatic,
    #[serde(rename = "metal", alias = "vulkan")]
    Metal,
    #[serde(rename = "opengl")]
    OpenGl,
    #[serde(rename = "zink")]
    Zink,
}

impl Choice for Renderer {
    const ALL: &'static [Self] = &[Self::Automatic, Self::Metal, Self::OpenGl, Self::Zink];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Metal => "Vulkan (native)",
            Self::OpenGl => "OpenGL",
            Self::Zink => "OpenGL via Zink",
        }
    }
}

impl Renderer {
    pub fn explanation(self) -> &'static str {
        match self {
            Self::Automatic => {
                "Picks Vulkan for normal gameplay and OpenGL through Zink for VR when supported. \
                 Falls back to native OpenGL when Vulkan is unavailable."
            }
            Self::Metal => "Roblox's Metal renderer through Rosemary's Vulkan backend.",
            Self::OpenGl => "The system's native OpenGL driver, without Zink.",
            Self::Zink => {
                "Roblox's OpenGL renderer through Mesa's Vulkan-backed Zink driver. \
                 Roblox Player only; Studio uses native OpenGL."
            }
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationMode {
    #[default]
    Default,
    Immediate,
    Fifo,
    FifoRelaxed,
    Mailbox,
}

impl Choice for PresentationMode {
    const ALL: &'static [Self] = &[
        Self::Default,
        Self::Immediate,
        Self::Fifo,
        Self::FifoRelaxed,
        Self::Mailbox,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Immediate => "Immediate (no V-Sync)",
            Self::Fifo => "FIFO (V-Sync)",
            Self::FifoRelaxed => "FIFO relaxed (adaptive V-Sync)",
            Self::Mailbox => "Mailbox",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwapInterval {
    #[default]
    Default,
    Immediate,
    VSync,
    AdaptiveVSync,
}

impl Choice for SwapInterval {
    const ALL: &'static [Self] = &[
        Self::Default,
        Self::Immediate,
        Self::VSync,
        Self::AdaptiveVSync,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Immediate => "Immediate (no V-Sync)",
            Self::VSync => "V-Sync",
            Self::AdaptiveVSync => "Adaptive V-Sync",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleBar {
    #[default]
    MacStyle,
    System,
}

impl Choice for TitleBar {
    const ALL: &'static [Self] = &[Self::MacStyle, Self::System];

    fn label(self) -> &'static str {
        match self {
            Self::MacStyle => "Mac-style",
            Self::System => "System",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandKey {
    #[default]
    Super,
    Ctrl,
    Alt,
}

impl Choice for CommandKey {
    const ALL: &'static [Self] = &[Self::Super, Self::Ctrl, Self::Alt];

    fn label(self) -> &'static str {
        match self {
            Self::Super => "Super",
            Self::Ctrl => "Ctrl",
            Self::Alt => "Alt",
        }
    }
}
