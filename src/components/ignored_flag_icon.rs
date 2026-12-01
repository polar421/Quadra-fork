use super::icon::{self, Symbol};
use super::preferences::with_tooltip;
use super::style::Look;
use crate::backend::{self, fast_flag_catalog::Support};
use crate::quadra::Message;
use iced::widget::{container, space};
use iced::{Element, Length};

const ICON_SIZE: f32 = 16.0;

pub fn ignored_flag_icon<'a>(name: &str, look: Look) -> Element<'a, Message> {
    let name = name.trim();
    let support = backend::flag_support(name);
    let icon: Element<'a, Message> = match support {
        Support::Allowed | Support::Unchecked => space().into(),
        Support::Ignored => with_tooltip(
            look,
            icon::tinted(Symbol::Warning, look.warning),
            support.reason(),
        ),
        Support::Deprecated(_) => with_tooltip(
            look,
            icon::tinted(Symbol::Warning, look.destructive),
            support.reason(),
        ),
    };
    container(icon)
        .width(Length::Fixed(ICON_SIZE))
        .height(Length::Fixed(ICON_SIZE))
        .into()
}
