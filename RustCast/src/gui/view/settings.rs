use adw::prelude::*;
use crate::core::Settings;


// The settings dialog, opened with the gear button, with every row the window
// connects. It is built once and kept, so it always shows the saved settings.
pub(super) struct SettingsDialog {
    pub(super) dialog: adw::PreferencesDialog,

    pub(super) max_size: adw::SpinRow,
    pub(super) fps: adw::SpinRow,
    pub(super) quality: adw::SpinRow,
    pub(super) linger: adw::SpinRow,
    pub(super) port: adw::SpinRow,
    pub(super) usb: adw::SwitchRow,
    pub(super) new_link: gtk::Button,
    pub(super) demo: adw::SwitchRow,
}

impl SettingsDialog {
    // The dialog, showing `settings`.
    pub(super) fn new(settings: &Settings) -> Self {
        let max_size = spin_row(
            "Maximum Resolution",
            "Longest side in pixels. The tablet's own resolution is used up to this",
            (640.0, 3840.0, 16.0),
            f64::from(settings.max_size),
        );
        let fps = spin_row(
            "Frame Rate",
            "Images per second",
            (5.0, 60.0, 5.0),
            f64::from(settings.fps),
        );
        let quality = spin_row(
            "Image Quality",
            "Higher is sharper but uses more Wi-Fi",
            (10.0, 100.0, 5.0),
            f64::from(settings.quality),
        );
        let linger = spin_row(
            "Keep Display After Disconnecting",
            "Seconds, so reloading the page does not move your windows",
            (0.0, 120.0, 1.0),
            settings.linger as f64,
        );
        let port = spin_row(
            "Port",
            "Port of the web server",
            (1024.0, 65535.0, 1.0),
            f64::from(settings.port),
        );
        let usb = switch_row(
            "USB Only",
            "Android over a USB cable. Sets up adb reverse for you",
            settings.local_only,
        );
        let demo = switch_row(
            "Test Pattern",
            "Send a moving test image instead of creating a display",
            settings.demo,
        );
        let new_link = gtk::Button::builder()
            .label("New Link")
            .valign(gtk::Align::Center)
            .build();

        let display = adw::PreferencesGroup::builder()
            .title("Display")
            .description("Applied the next time sharing starts.")
            .build();
        display.add(&max_size);
        display.add(&fps);
        display.add(&quality);
        display.add(&linger);

        let access = adw::ActionRow::builder()
            .title("Access Link")
            .subtitle("Anyone with the link can control your pointer")
            .build();
        access.add_suffix(&new_link);

        let connection = adw::PreferencesGroup::builder().title("Connection").build();
        connection.add(&port);
        connection.add(&usb);
        connection.add(&access);

        let advanced = adw::PreferencesGroup::builder().title("Advanced").build();
        advanced.add(&demo);

        let page = adw::PreferencesPage::new();
        page.add(&display);
        page.add(&connection);
        page.add(&advanced);

        let dialog = adw::PreferencesDialog::builder()
            .title("Settings")
            .search_enabled(false)
            .build();
        dialog.add(&page);

        Self {
            dialog,
            max_size,
            fps,
            quality,
            linger,
            port,
            usb,
            new_link,
            demo,
        }
    }
}


fn spin_row(
    title: &str,
    subtitle: &str,
    (min, max, step): (f64, f64, f64),
    value: f64
) -> adw::SpinRow {
    let row = adw::SpinRow::with_range(min, max, step);
    row.set_title(title);
    row.set_subtitle(subtitle);
    row.set_value(value);

    row
}

fn switch_row(title: &str, subtitle: &str, active: bool) -> adw::SwitchRow {
    adw::SwitchRow::builder()
        .title(title)
        .subtitle(subtitle)
        .active(active)
        .build()
}
