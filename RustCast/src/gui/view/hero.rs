use std::process;

use adw::prelude::*;
use gtk::pango;

use super::beacon::Beacon;
use super::qr::QrView;
use crate::gui::types::Status;


// The top of the window: the beacon, status, QR code, link and the main
// buttons.
pub(super) struct Hero {
    pub(super) group: adw::PreferencesGroup,
    beacon: Beacon,
    badge: gtk::Label,
    title: gtk::Label,
    detail: gtk::Label,
    qr: QrView,
    link: gtk::Label,
    pub(super) toggle: gtk::Button,
    arrange: gtk::Button,
}

// What the top says for a status.
struct Texts {
    badge: String,
    class: &'static str,
    title: &'static str,
    detail: &'static str,
}

impl Hero {
    pub(super) fn new(toasts: &adw::ToastOverlay) -> Self {
        let beacon = Beacon::new();
        let badge = gtk::Label::builder()
            .label("Starting…")
            .halign(gtk::Align::Center)
            .css_classes(["badge", "off"])
            .build();
        let qr = QrView::new();
        let title = gtk::Label::builder()
            .label("Scan with your tablet")
            .css_classes(["title-1"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build();
        let detail = gtk::Label::builder()
            .css_classes(["dim-label"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .max_width_chars(46)
            .build();
        let link = gtk::Label::builder()
            .selectable(true)
            .ellipsize(pango::EllipsizeMode::Middle)
            .hexpand(true)
            .xalign(0.0)
            .css_classes(["link-text"])
            .build();
        let toggle = gtk::Button::builder().css_classes(["pill", "suggested-action"]).build();
        let arrange = gtk::Button::builder()
            .label("Arrange Displays")
            .css_classes(["pill"])
            .visible(false)
            .build();

        let link_box = link_box(&link, toasts);
        let buttons = buttons(&toggle, &arrange);

        // Parts that say the same thing sit close, and blocks are further
        // apart: beacon and badge, the QR code, the texts, the link and the
        // buttons.
        let hero = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["hero"])
            .build();
        for (part, gap) in [
            (beacon.area.upcast_ref::<gtk::Widget>(), 0),
            (badge.upcast_ref(), 8),
            (qr.card.upcast_ref(), 40),
            (title.upcast_ref(), 24),
            (detail.upcast_ref(), 6),
            (link_box.upcast_ref(), 20),
            (buttons.upcast_ref(), 16),
        ] {
            part.set_margin_top(gap);
            hero.append(part);
        }

        let group = adw::PreferencesGroup::new();
        group.add(&hero);

        // Opens the display settings of GNOME.
        arrange.connect_clicked(|_| {
            let _ = process::Command::new("gnome-control-center").arg("display").spawn();
        });

        Self {group, beacon, badge, title, detail, qr, link, toggle, arrange}
    }

    pub(super) fn set_link(&self, url: &str) {
        self.qr.set(url);
        self.link.set_text(url);
        self.link.set_tooltip_text(Some(url));
    }

    pub(super) fn show(&self, status: Status) {
        let texts = texts(status);
        let running = status != Status::Off;

        self.beacon.show(status);
        self.badge.set_text(&texts.badge);
        self.badge.set_css_classes(&["badge", texts.class]);
        self.title.set_text(texts.title);
        self.detail.set_text(texts.detail);
        self.qr.set_dimmed(!running);

        if running {
            self.toggle.set_label("Stop Sharing");
            self.toggle.set_css_classes(&["pill", "destructive-action"]);
        } else {
            self.toggle.set_label("Start Sharing");
            self.toggle.set_css_classes(&["pill", "suggested-action"]);
        }

        self.arrange.set_visible(matches!(status, Status::Live {..}));
    }

    pub(super) fn show_error(&self, error: &str) {
        self.detail.set_text(error);
    }

    // After an error that stopped the engine: the error stays in view, with
    // a way to retry.
    pub(super) fn show_retry(&self) {
        self.toggle.set_label("Try Again");
        self.toggle.set_css_classes(&["pill", "suggested-action"]);
        self.qr.set_dimmed(true);
    }
}


fn texts(status: Status) -> Texts {
    match status {
        Status::Off => Texts {
            badge: "Stopped".to_string(),
            class: "off",
            title: "Sharing is off",
            detail: "Start sharing to use a tablet as a second display.",
        },
        Status::Waiting => Texts {
            badge: "Waiting for a tablet".to_string(),
            class: "waiting",
            title: "Scan with your tablet",
            detail: "Connect the tablet to the same Wi-Fi network, then scan the code or open \
                     the link in its browser.",
        },
        Status::Live {width, height, fps} => Texts {
            badge: format!("Live · {width}×{height} · {fps} fps"),
            class: "live",
            title: "Extended display active",
            detail: "Drag windows to the tablet. Use Arrange Displays to place it next to your \
                     screen or change its scale.",
        },
        Status::Error => Texts {
            badge: "Error".to_string(),
            class: "error",
            title: "Something went wrong",
            detail: "",
        },
    }
}

// The link, with a button to copy it.
fn link_box(link: &gtk::Label, toasts: &adw::ToastOverlay) -> gtk::Box {
    let copy = gtk::Button::builder()
        .icon_name("edit-copy-symbolic")
        .tooltip_text("Copy Link")
        .css_classes(["flat", "circular"])
        .build();

    let link_box = gtk::Box::builder()
        .spacing(6)
        .width_request(320)
        .halign(gtk::Align::Center)
        .css_classes(["link-box"])
        .build();
    link_box.append(link);
    link_box.append(&copy);

    let link = link.clone();
    let toasts = toasts.clone();
    copy.connect_clicked(move |button| {
        button.clipboard().set_text(&link.text());
        toasts.add_toast(adw::Toast::new("Link copied"));
    });

    link_box
}

fn buttons(toggle: &gtk::Button, arrange: &gtk::Button) -> gtk::Box {
    let buttons = gtk::Box::builder()
        .spacing(12)
        .halign(gtk::Align::Center)
        .build();
    buttons.append(toggle);
    buttons.append(arrange);

    buttons
}
