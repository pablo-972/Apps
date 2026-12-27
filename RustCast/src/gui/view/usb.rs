use adw::prelude::*;
use crate::core::UsbStatus;


// The state of the USB cable, shown in USB only mode.
pub(super) struct UsbSection {
    pub(super) group: adw::PreferencesGroup,
    row: adw::ActionRow,
    icon: gtk::Image,
}

impl UsbSection {
    pub(super) fn new() -> Self {
        let group = adw::PreferencesGroup::builder()
            .title("USB Connection")
            .description("Android only. Keep the cable plugged in while you use the tablet.")
            .visible(false)
            .build();
        let icon = gtk::Image::from_icon_name("media-removable-symbolic");
        let row = adw::ActionRow::builder().title("Checking USB…").build();
        row.add_prefix(&icon);
        group.add(&row);

        Self {group, row, icon}
    }

    // Shown, and waiting for the first check, or hidden.
    pub(super) fn reset(&self, visible: bool) {
        self.group.set_visible(visible);
        self.row.set_title("Checking USB…");
        self.row.set_subtitle("");
    }

    pub(super) fn show(&self, status: &UsbStatus) {
        let (icon, title, subtitle) = texts(status);

        self.icon.set_icon_name(Some(icon));
        self.row.set_title(&title);
        self.row.set_subtitle(&subtitle);
    }
}


// Icon, title and subtitle of the row.
fn texts(status: &UsbStatus) -> (&'static str, String, String) {
    match status {
        UsbStatus::NotInstalled => (
            "dialog-warning-symbolic",
            "adb is not installed".to_string(),
            "Install it with: sudo apt install adb".to_string(),
        ),
        UsbStatus::NoDevice => (
            "media-removable-symbolic",
            "No tablet plugged in".to_string(),
            "Connect it with a cable and turn on USB debugging in Developer options".to_string(),
        ),
        UsbStatus::Unauthorized => (
            "dialog-warning-symbolic",
            "Allow USB debugging on the tablet".to_string(),
            "Accept the prompt on the tablet's screen".to_string(),
        ),
        UsbStatus::Ready {model} => (
            "emblem-ok-symbolic",
            format!("{model} connected by USB"),
            "Ready. Scan the code or open the localhost link on the tablet".to_string(),
        ),
        UsbStatus::Failed(error) => (
            "dialog-error-symbolic",
            "USB error".to_string(),
            error.clone(),
        ),
    }
}
