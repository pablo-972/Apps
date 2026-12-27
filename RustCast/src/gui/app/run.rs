use std::time::Duration;

use adw::prelude::*;

use super::actions;
use crate::gui::{style, view};


pub(crate) const APP_ID: &str = "io.github.pablo972.Rustcast";

// Name of the icon in the theme, installed by setup/install.sh from
// src/gui/icons/rustcast.svg.
pub(crate) const ICON: &str = "rustcast";

// Time the engine has to remove the display when the window closes.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);


pub fn run() -> anyhow::Result<()> {
    // The engine runs on Tokio, beside the GTK main loop.
    let runtime = tokio::runtime::Runtime::new()?;
    let handle = runtime.handle().clone();

    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|app| {
        style::load();
        gtk::Window::set_default_icon_name(ICON);
        actions::add(app);
    });

    app.connect_activate(move |app| {
        // A second launch shows the open window instead of a new one.
        match app.active_window() {
            Some(window) => window.present(),
            None => view::build(app, handle.clone()),
        }
    });

    // GTK must not read the arguments: Rustcast takes none.
    app.run_with_args::<&str>(&[]);

    runtime.shutdown_timeout(SHUTDOWN_TIMEOUT);

    Ok(())
}
