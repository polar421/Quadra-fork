use crate::backend;
use adw::{HeaderBar, ViewStack, ViewSwitcher, ViewSwitcherPolicy, prelude::*};

pub fn bar(stack: &ViewStack) -> HeaderBar {
    let switcher = ViewSwitcher::builder()
        .stack(stack)
        .policy(ViewSwitcherPolicy::Wide)
        .build();

    let header = HeaderBar::new();
    header.add_css_class("app-header");

    header.set_title_widget(Some(&switcher));

    let overlay = gtk::Button::from_icon_name("video-display-symbolic");
    overlay.set_tooltip_text(Some("Show the Quadra overlay"));
    overlay.connect_clicked(move |_| backend::open_overlay());
    header.pack_end(&overlay);

    header
}
