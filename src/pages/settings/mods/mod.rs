mod cursors;
mod manager;
mod sounds;
mod typography;

use super::Settings;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::AppState;
use cursors::cursors_group;
use iced::Element;
use sounds::sounds_group;
use typography::typography_group;

pub use manager::ModsMessage as ModsPageMessage;
pub use manager::ModsPage;

pub fn mods_section<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let mut sections = settings.mods.groups(state, look);
    sections.extend([
        sounds_group(state, look),
        cursors_group(state, look),
        typography_group(state, look),
    ]);
    sections
}
