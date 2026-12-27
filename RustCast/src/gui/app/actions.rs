use adw::prelude::*;
use gtk::gio;

use super::run::ICON;


// Rustcast lives in a folder of the Apps repository, which holds the issues.
const WEBSITE: &str = "https://github.com/pablo-972/Apps/tree/main/RustCast";
const ISSUES: &str = "https://github.com/pablo-972/Apps/issues";


// The actions of the app, about and quit, and the shortcuts of the window.
pub(super) fn add(app: &adw::Application) {
    let about = gio::ActionEntry::builder("about")
        .activate(|app: &adw::Application, _, _| show_about(app))
        .build();

    let quit = gio::ActionEntry::builder("quit")
        .activate(|app: &adw::Application, _, _| {
            for window in app.windows() {
                window.close();
            }
        })
        .build();

    app.add_action_entries([about, quit]);
    app.set_accels_for_action("app.quit", &["<Ctrl>q"]);
    app.set_accels_for_action("win.settings", &["<Ctrl>comma"]);
}


fn show_about(app: &adw::Application) {
    let about = adw::AboutDialog::builder()
        .application_name("Rustcast")
        .application_icon(ICON)
        .version(env!("CARGO_PKG_VERSION"))
        .developer_name("pablo-972")
        .comments("Use a tablet as an extended display for GNOME on Wayland.")
        .website(WEBSITE)
        .issue_url(ISSUES)
        .license_type(gtk::License::Agpl30)
        .build();

    about.present(app.active_window().as_ref());
}
