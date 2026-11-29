use iced::widget::{svg, svg::Handle};
use iced::{Color, ContentFit, Element, Length};

use crate::app::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Servers,
    Badges,
    Games,
    Notes,
    History,
    Settings,
    Browser,
    Pin,
    Close,
    Refresh,
    Search,
    ChevronDown,
    Plus,
    Eye,
    Users,
    Signal,
    Trash,
    Dots,
    Check,
    External,
    #[allow(dead_code)]
    Lock,
    Spark,
    #[allow(dead_code)]
    Play,
}

impl Icon {
    fn body(self) -> &'static str {
        match self {
            Icon::Servers => {
                r#"<rect x="3.2" y="4.2" width="17.6" height="5.6" rx="1.6"/><rect x="3.2" y="12.4" width="17.6" height="5.6" rx="1.6"/><circle cx="6.6" cy="7" r=".9" fill="currentColor" stroke="none"/><circle cx="6.6" cy="15.2" r=".9" fill="currentColor" stroke="none"/><path d="M10 7h7.6M10 15.2h7.6"/>"#
            }
            Icon::Badges => {
                r#"<circle cx="12" cy="8.4" r="5.4"/><path d="M8.6 13.3 6.2 21l5.8-2.6L17.8 21l-2.4-7.7"/><path d="M9.8 8.4l1.6 1.6 2.9-3"/>"#
            }
            Icon::Games => {
                r#"<rect x="3" y="4.4" width="8" height="6.6" rx="1.4"/><rect x="13" y="4.4" width="8" height="6.6" rx="1.4"/><rect x="3" y="13" width="8" height="6.6" rx="1.4"/><rect x="13" y="13" width="8" height="6.6" rx="1.4"/>"#
            }
            Icon::Notes => {
                r#"<path d="M6.2 3.4h7.4l4.2 4.2v13H6.2z"/><path d="M13.6 3.4v4.6h4.2"/><path d="M8.8 12h6.4M8.8 15.4h6.4"/>"#
            }
            Icon::History => r#"<circle cx="12" cy="12" r="7.8"/><path d="M12 7.8V12l3 2"/>"#,
            Icon::Settings => {
                r#"<circle cx="12" cy="12" r="3.1"/><path d="M12 3.2v2.1M12 18.7v2.1M3.2 12h2.1M18.7 12h2.1M5.8 5.8l1.5 1.5M16.7 16.7l1.5 1.5M18.2 5.8l-1.5 1.5M7.3 16.7l-1.5 1.5"/>"#
            }
            Icon::Browser => {
                r#"<circle cx="12" cy="12" r="8.2"/><path d="M3.8 12h16.4"/><path d="M12 3.8c2.2 2.3 3.4 5.1 3.4 8.2s-1.2 5.9-3.4 8.2c-2.2-2.3-3.4-5.1-3.4-8.2S9.8 6.1 12 3.8z"/>"#
            }
            Icon::Pin => {
                r#"<path d="M8.6 3.6h6.8l-.9 5.5 3.6 3.6-1.1 1.1-4.1-.8-.9 7.4-.9-7.4-4.1.8-1.1-1.1L8.6 9.1z"/>"#
            }
            Icon::Close => r#"<path d="M6.2 6.2l11.6 11.6M17.8 6.2L6.2 17.8"/>"#,
            Icon::Refresh => {
                r#"<path d="M19.4 12a7.4 7.4 0 1 1-2.1-5.2"/><path d="M19.6 4.2v5h-5"/>"#
            }
            Icon::Search => r#"<circle cx="11" cy="11" r="6.1"/><path d="M15.5 15.5l4.3 4.3"/>"#,
            Icon::ChevronDown => r#"<path d="M6.8 9.8l5.2 5.2 5.2-5.2"/>"#,
            Icon::Plus => r#"<path d="M12 5.2v13.6M5.2 12h13.6"/>"#,
            Icon::Eye => {
                r#"<path d="M2.4 12S6 6 12 6s9.6 6 9.6 6-3.6 6-9.6 6-9.6-6-9.6-6z"/><circle cx="12" cy="12" r="2.6"/>"#
            }
            Icon::Users => {
                r#"<circle cx="9.2" cy="9" r="3.1"/><path d="M3.4 19.6c.3-3 3-5 5.8-5s5.5 2 5.8 5"/><circle cx="17.1" cy="10.2" r="2.3"/><path d="M16.2 14.8c2.6.2 4.3 2.1 4.5 4.6"/>"#
            }
            Icon::Signal => r#"<path d="M5 18.4v-3.2M9.7 18.4v-6.2M14.3 18.4v-9.2M19 18.4V6"/>"#,
            Icon::Trash => r#"<path d="M4.2 6.8h15.6M9.4 6.8V4.6h5.2v2.2M6.4 6.8l1 13h9.2l1-13"/>"#,
            Icon::Dots => {
                r#"<circle cx="6" cy="12" r="1.5" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none"/><circle cx="18" cy="12" r="1.5" fill="currentColor" stroke="none"/>"#
            }
            Icon::Check => r#"<path d="M4.4 12.4l4.9 4.9L19.6 6.9"/>"#,
            Icon::External => {
                r#"<path d="M14 4.2h5.8v5.8M19.8 4.2 10.6 13.4"/><path d="M17.8 13.2v6.6H4.2V6.2h6.6"/>"#
            }
            Icon::Play => {
                r#"<path d="M8.4 5.4 18.8 12 8.4 18.6z" fill="currentColor" stroke="none"/>"#
            }
            Icon::Lock => {
                r#"<rect x="5.2" y="10.4" width="13.6" height="9.8" rx="2"/><path d="M8.2 10.4V7.6a3.8 3.8 0 0 1 7.6 0v2.8"/>"#
            }
            Icon::Spark => {
                r#"<path d="M12 3.4l1.9 5.1 5.1 1.9-5.1 1.9L12 17.4l-1.9-5.1L5 10.4l5.1-1.9z"/>"#
            }
        }
    }

    #[allow(dead_code)]
    pub fn is_filled(self) -> bool {
        matches!(self, Icon::Play | Icon::Dots)
    }
}

pub fn icon(kind: Icon, size: f32, color: Color) -> Element<'static, Message> {
    svg(handle(kind, color))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
        .into()
}

pub fn handle(kind: Icon, color: Color) -> Handle {
    let hex = format!(
        "#{:02X}{:02X}{:02X}",
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8
    );
    let opacity = color.a;
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" opacity="{opacity}" color="{hex}">{}</svg>"#,
        kind.body()
    );
    Handle::from_memory(source.into_bytes())
}
