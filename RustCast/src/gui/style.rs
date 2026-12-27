//! The look of the window, on top of the libadwaita style. Uses its named
//! colors, so it follows the light and dark themes and the accent color.

use gtk::gdk;


const CSS: &str = include_str!("style.css");


pub(crate) fn load() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);

    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
