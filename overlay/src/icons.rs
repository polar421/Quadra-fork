use iced::widget::{svg, svg::Handle};
use iced::{Color, ContentFit, Element, Length};
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::app::Message;

/// Semantic control icons used by the overlay.
///
/// Every variant maps to an unmodified official Microsoft Fluent System Icons
/// 24 px SVG. The asset bytes are embedded at compile time, so icons are always
/// available offline and never fetched at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    Plus,
    Eye,
    People,
    Performance,
    Ping,
    Uptime,
    Delete,
    More,
    External,
    Lock,
    Sparkle,
    Star,
    Play,
    Back,
    Forward,
    Warning,
    Location,
    Notification,
    Check,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconVariant {
    Regular,
    Filled,
}

impl Icon {
    pub const ALL: [Icon; 30] = [
        Icon::Servers,
        Icon::Badges,
        Icon::Games,
        Icon::Notes,
        Icon::History,
        Icon::Settings,
        Icon::Browser,
        Icon::Pin,
        Icon::Close,
        Icon::Refresh,
        Icon::Search,
        Icon::Plus,
        Icon::Eye,
        Icon::People,
        Icon::Performance,
        Icon::Ping,
        Icon::Uptime,
        Icon::Delete,
        Icon::More,
        Icon::External,
        Icon::Lock,
        Icon::Sparkle,
        Icon::Star,
        Icon::Play,
        Icon::Back,
        Icon::Forward,
        Icon::Warning,
        Icon::Location,
        Icon::Notification,
        Icon::Check,
    ];

    pub fn svg(self, variant: IconVariant) -> &'static str {
        match variant {
            IconVariant::Regular => self.regular(),
            IconVariant::Filled => self.filled(),
        }
    }

    fn regular(self) -> &'static str {
        match self {
            Icon::Servers => {
                include_str!("../assets/icons/fluent/ic_fluent_server_24_regular.svg")
            }
            Icon::Badges => {
                include_str!("../assets/icons/fluent/ic_fluent_ribbon_24_regular.svg")
            }
            Icon::Games => {
                include_str!("../assets/icons/fluent/ic_fluent_games_24_regular.svg")
            }
            Icon::Notes => {
                include_str!("../assets/icons/fluent/ic_fluent_notebook_24_regular.svg")
            }
            Icon::History => {
                include_str!("../assets/icons/fluent/ic_fluent_history_24_regular.svg")
            }
            Icon::Settings => {
                include_str!("../assets/icons/fluent/ic_fluent_settings_24_regular.svg")
            }
            Icon::Browser => {
                include_str!("../assets/icons/fluent/ic_fluent_globe_24_regular.svg")
            }
            Icon::Pin => include_str!("../assets/icons/fluent/ic_fluent_pin_24_regular.svg"),
            Icon::Close => {
                include_str!("../assets/icons/fluent/ic_fluent_dismiss_24_regular.svg")
            }
            Icon::Refresh => include_str!(
                "../assets/icons/fluent/ic_fluent_arrow_rotate_clockwise_24_regular.svg"
            ),
            Icon::Search => {
                include_str!("../assets/icons/fluent/ic_fluent_search_24_regular.svg")
            }
            Icon::Plus => include_str!("../assets/icons/fluent/ic_fluent_add_24_regular.svg"),
            Icon::Eye => include_str!("../assets/icons/fluent/ic_fluent_eye_24_regular.svg"),
            Icon::People => {
                include_str!("../assets/icons/fluent/ic_fluent_people_24_regular.svg")
            }
            Icon::Performance => {
                include_str!("../assets/icons/fluent/ic_fluent_data_bar_vertical_24_regular.svg")
            }
            Icon::Ping => include_str!("../assets/icons/fluent/ic_fluent_gauge_24_regular.svg"),
            Icon::Uptime => include_str!("../assets/icons/fluent/ic_fluent_timer_24_regular.svg"),
            Icon::Delete => {
                include_str!("../assets/icons/fluent/ic_fluent_delete_24_regular.svg")
            }
            Icon::More => {
                include_str!("../assets/icons/fluent/ic_fluent_more_horizontal_24_regular.svg")
            }
            Icon::External => include_str!("../assets/icons/fluent/ic_fluent_open_24_regular.svg"),
            Icon::Lock => {
                include_str!("../assets/icons/fluent/ic_fluent_lock_closed_24_regular.svg")
            }
            Icon::Sparkle => {
                include_str!("../assets/icons/fluent/ic_fluent_sparkle_24_regular.svg")
            }
            Icon::Star => include_str!("../assets/icons/fluent/ic_fluent_star_24_regular.svg"),
            Icon::Play => include_str!("../assets/icons/fluent/ic_fluent_play_24_regular.svg"),
            Icon::Back => {
                include_str!("../assets/icons/fluent/ic_fluent_arrow_left_24_regular.svg")
            }
            Icon::Forward => {
                include_str!("../assets/icons/fluent/ic_fluent_arrow_right_24_regular.svg")
            }
            Icon::Warning => {
                include_str!("../assets/icons/fluent/ic_fluent_warning_24_regular.svg")
            }
            Icon::Location => {
                include_str!("../assets/icons/fluent/ic_fluent_location_24_regular.svg")
            }
            Icon::Notification => {
                include_str!("../assets/icons/fluent/ic_fluent_alert_24_regular.svg")
            }
            Icon::Check => {
                include_str!("../assets/icons/fluent/ic_fluent_checkmark_24_regular.svg")
            }
        }
    }

    fn filled(self) -> &'static str {
        match self {
            Icon::Servers => {
                include_str!("../assets/icons/fluent/ic_fluent_server_24_filled.svg")
            }
            Icon::Badges => {
                include_str!("../assets/icons/fluent/ic_fluent_ribbon_24_filled.svg")
            }
            Icon::Games => include_str!("../assets/icons/fluent/ic_fluent_games_24_filled.svg"),
            Icon::Notes => {
                include_str!("../assets/icons/fluent/ic_fluent_notebook_24_filled.svg")
            }
            Icon::History => {
                include_str!("../assets/icons/fluent/ic_fluent_history_24_filled.svg")
            }
            Icon::Settings => {
                include_str!("../assets/icons/fluent/ic_fluent_settings_24_filled.svg")
            }
            Icon::Browser => include_str!("../assets/icons/fluent/ic_fluent_globe_24_filled.svg"),
            Icon::Pin => include_str!("../assets/icons/fluent/ic_fluent_pin_24_filled.svg"),
            Icon::Close => {
                include_str!("../assets/icons/fluent/ic_fluent_dismiss_24_filled.svg")
            }
            Icon::Refresh => include_str!(
                "../assets/icons/fluent/ic_fluent_arrow_rotate_clockwise_24_filled.svg"
            ),
            Icon::Search => {
                include_str!("../assets/icons/fluent/ic_fluent_search_24_filled.svg")
            }
            Icon::Plus => include_str!("../assets/icons/fluent/ic_fluent_add_24_filled.svg"),
            Icon::Eye => include_str!("../assets/icons/fluent/ic_fluent_eye_24_filled.svg"),
            Icon::People => include_str!("../assets/icons/fluent/ic_fluent_people_24_filled.svg"),
            Icon::Performance => {
                include_str!("../assets/icons/fluent/ic_fluent_data_bar_vertical_24_filled.svg")
            }
            Icon::Ping => include_str!("../assets/icons/fluent/ic_fluent_gauge_24_filled.svg"),
            Icon::Uptime => include_str!("../assets/icons/fluent/ic_fluent_timer_24_filled.svg"),
            Icon::Delete => include_str!("../assets/icons/fluent/ic_fluent_delete_24_filled.svg"),
            Icon::More => {
                include_str!("../assets/icons/fluent/ic_fluent_more_horizontal_24_filled.svg")
            }
            Icon::External => include_str!("../assets/icons/fluent/ic_fluent_open_24_filled.svg"),
            Icon::Lock => {
                include_str!("../assets/icons/fluent/ic_fluent_lock_closed_24_filled.svg")
            }
            Icon::Sparkle => {
                include_str!("../assets/icons/fluent/ic_fluent_sparkle_24_filled.svg")
            }
            Icon::Star => include_str!("../assets/icons/fluent/ic_fluent_star_24_filled.svg"),
            Icon::Play => include_str!("../assets/icons/fluent/ic_fluent_play_24_filled.svg"),
            Icon::Back => include_str!("../assets/icons/fluent/ic_fluent_arrow_left_24_filled.svg"),
            Icon::Forward => {
                include_str!("../assets/icons/fluent/ic_fluent_arrow_right_24_filled.svg")
            }
            Icon::Warning => {
                include_str!("../assets/icons/fluent/ic_fluent_warning_24_filled.svg")
            }
            Icon::Location => {
                include_str!("../assets/icons/fluent/ic_fluent_location_24_filled.svg")
            }
            Icon::Notification => {
                include_str!("../assets/icons/fluent/ic_fluent_alert_24_filled.svg")
            }
            Icon::Check => {
                include_str!("../assets/icons/fluent/ic_fluent_checkmark_24_filled.svg")
            }
        }
    }
}

pub fn icon(kind: Icon, size: f32, color: Color) -> Element<'static, Message> {
    icon_variant(kind, IconVariant::Regular, size, color)
}

pub fn icon_filled(kind: Icon, size: f32, color: Color) -> Element<'static, Message> {
    icon_variant(kind, IconVariant::Filled, size, color)
}

pub fn icon_active(kind: Icon, active: bool, size: f32, color: Color) -> Element<'static, Message> {
    icon_variant(
        kind,
        if active {
            IconVariant::Filled
        } else {
            IconVariant::Regular
        },
        size,
        color,
    )
}

pub fn icon_variant(
    kind: Icon,
    variant: IconVariant,
    size: f32,
    color: Color,
) -> Element<'static, Message> {
    // Layout sizes are rounded by `sized()`; rounding here as well keeps every
    // rasterization on a whole logical pixel even when a caller passes a raw
    // dimension.
    let size = size.round().max(1.0);
    svg(handle(kind, variant))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}

/// Content-addressed handles only need to be constructed once. iced's SVG
/// cache then keys parsed and rasterized artwork by handle id, size and tint.
fn handle(kind: Icon, variant: IconVariant) -> Handle {
    static HANDLES: LazyLock<HashMap<(Icon, IconVariant), Handle>> = LazyLock::new(|| {
        Icon::ALL
            .iter()
            .flat_map(|&icon| {
                [IconVariant::Regular, IconVariant::Filled].map(|variant| {
                    (
                        (icon, variant),
                        Handle::from_memory(icon.svg(variant).as_bytes()),
                    )
                })
            })
            .collect()
    });
    HANDLES
        .get(&(kind, variant))
        .cloned()
        // A missing registry entry would be a programming error, but never
        // leave a blank hole in the interface: fall back to a known warning
        // glyph and let the asset tests fail the build instead.
        .unwrap_or_else(|| Handle::from_memory(Icon::Warning.svg(IconVariant::Regular).as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_registered_icon_has_official_regular_and_filled_svg_artwork() {
        let mut assets = HashSet::new();
        for icon in Icon::ALL {
            for variant in [IconVariant::Regular, IconVariant::Filled] {
                let source = icon.svg(variant);
                assert!(
                    source.contains("viewBox=\"0 0 24 24\""),
                    "{icon:?} {variant:?} is not a 24 px Fluent asset"
                );
                assert!(
                    source.contains("fill=\"#212121\""),
                    "{icon:?} {variant:?} is not an untouched Fluent asset"
                );
                assert!(
                    !source.contains("<text") && !source.contains("stroke="),
                    "{icon:?} {variant:?} contains non-vector or stroked artwork"
                );
                assert!(
                    assets.insert((icon, variant)),
                    "duplicate asset registration for {icon:?} {variant:?}"
                );
            }
        }
    }

    #[test]
    fn regular_and_filled_artwork_are_distinct() {
        for icon in Icon::ALL {
            assert_ne!(
                icon.regular(),
                icon.filled(),
                "{icon:?} uses the same artwork for both variants"
            );
        }
    }

    #[test]
    fn every_asset_parses_with_the_svg_renderer() {
        let options = usvg::Options::default();
        for icon in Icon::ALL {
            for variant in [IconVariant::Regular, IconVariant::Filled] {
                let result = usvg::Tree::from_str(icon.svg(variant), &options);
                assert!(
                    result.is_ok(),
                    "{icon:?} {variant:?} failed to parse: {result:?}"
                );
            }
        }
    }
}
