use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};
use crate::core::{Settings, new_token};
use tokio::runtime::Handle;

use super::hero::Hero;
use super::settings::SettingsDialog;
use super::tablets::TabletList;
use super::usb::UsbSection;
use crate::gui::types::{Running, Status};


pub(crate) struct Window {
    pub(super) window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    pub(super) banner: adw::Banner,

    pub(super) hero: Hero,
    pub(super) usb: UsbSection,
    pub(super) tablets: TabletList,
    settings_dialog: SettingsDialog,

    pub(super) runtime: Handle,
    pub(super) settings: RefCell<Settings>,
    pub(super) running: RefCell<Option<Running>>,

    // Raised at every start, so events of an engine already stopped are
    // ignored.
    pub(super) run_id: Cell<u64>,

    pub(super) status: Cell<Status>,
    pub(super) size: Cell<Option<(u32, u32)>>,
}


// Opens the window and starts sharing.
pub(crate) fn build(app: &adw::Application, runtime: Handle) {
    let this = Rc::new(Window::new(app, runtime));
    this.connect();
    this.start();
    this.window.present();
}


impl Window {
    fn new(app: &adw::Application, runtime: Handle) -> Self {
        let settings = Settings::load();

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Rustcast")
            .default_width(600)
            .default_height(872)
            .width_request(360)
            .height_request(480)
            .build();

        let banner = adw::Banner::builder()
            .title("Settings changed. Restart sharing to apply them.")
            .button_label("Restart")
            .revealed(false)
            .build();

        let toasts = adw::ToastOverlay::new();
        let hero = Hero::new(&toasts);
        let usb = UsbSection::new();
        let tablets = TabletList::new();
        let settings_dialog = SettingsDialog::new(&settings);

        let page = adw::PreferencesPage::new();
        page.add(&hero.group);
        page.add(&usb.group);
        page.add(&tablets.group);

        let view = adw::ToolbarView::new();
        view.add_top_bar(&header());
        view.add_top_bar(&banner);
        view.set_content(Some(&page));

        toasts.set_child(Some(&view));
        window.set_content(Some(&toasts));

        Self {
            window,
            toasts,
            banner,
            hero,
            usb,
            tablets,
            settings_dialog,
            runtime,
            settings: RefCell::new(settings),
            running: RefCell::new(None),
            run_id: Cell::new(0),
            status: Cell::new(Status::Off),
            size: Cell::new(None),
        }
    }

    // Connects the buttons, the settings action and the settings rows.
    fn connect(self: &Rc<Self>) {
        let this = Rc::clone(self);
        let settings = gio::ActionEntry::builder("settings")
            .activate(move |_: &adw::ApplicationWindow, _, _| {
                this.settings_dialog.dialog.present(Some(&this.window));
            })
            .build();
        self.window.add_action_entries([settings]);

        let this = Rc::clone(self);
        self.hero.toggle.connect_clicked(move |_| {
            if this.running.borrow().is_some() {
                this.stop();
            } else {
                this.start();
            }
        });

        let this = Rc::clone(self);
        self.banner.connect_button_clicked(move |_| {
            this.stop();
            this.start();
        });

        let this = Rc::clone(self);
        self.window.connect_close_request(move |_| {
            this.stop();
            glib::Propagation::Proceed
        });

        self.connect_settings();
    }

    fn connect_settings(self: &Rc<Self>) {
        let rows = &self.settings_dialog;

        self.on_spin(&rows.max_size, |settings, value| settings.max_size = value as u32);
        self.on_spin(&rows.fps, |settings, value| settings.fps = value as u32);
        self.on_spin(&rows.quality, |settings, value| settings.quality = value as u32);
        self.on_spin(&rows.linger, |settings, value| settings.linger = value as u64);
        self.on_spin(&rows.port, |settings, value| settings.port = value as u16);
        self.on_switch(&rows.usb, |settings, active| settings.local_only = active);
        self.on_switch(&rows.demo, |settings, active| settings.demo = active);

        let this = Rc::clone(self);
        rows.new_link.connect_clicked(move |_| {
            this.change(|settings| settings.token = new_token());
            this.settings_toast("New link created. The old one no longer works after a restart.");
        });
    }

    fn on_spin(self: &Rc<Self>, row: &adw::SpinRow, apply: fn(&mut Settings, f64)) {
        let this = Rc::clone(self);
        row.connect_notify_local(Some("value"), move |row, _| {
            this.change(|settings| apply(settings, row.value()));
        });
    }

    fn on_switch(self: &Rc<Self>, row: &adw::SwitchRow, apply: fn(&mut Settings, bool)) {
        let this = Rc::clone(self);
        row.connect_notify_local(Some("active"), move |row, _| {
            this.change(|settings| apply(settings, row.is_active()));
        });
    }

    // Changes and saves a setting. A running server keeps its old settings
    // until it is restarted, so the banner offers it.
    fn change(&self, apply: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings.borrow_mut();
        apply(&mut settings);
        settings.clamp();

        if let Err(error) = settings.save() {
            self.settings_toast(&error.to_string());
        }

        let outdated = self
            .running
            .borrow()
            .as_ref()
            .is_some_and(|running| running.settings != *settings);
        self.banner.set_revealed(outdated);
    }

    pub(super) fn set_status(&self, status: Status) {
        self.status.set(status);
        self.hero.show(status);
    }

    pub(super) fn toast(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::new(text));
    }

    // Settings only change from the dialog, so their toasts show there.
    fn settings_toast(&self, text: &str) {
        self.settings_dialog.dialog.add_toast(adw::Toast::new(text));
    }
}


// Header bar with the settings button and the main menu.
fn header() -> adw::HeaderBar {
    let settings_button = gtk::Button::builder()
        .icon_name("emblem-system-symbolic")
        .action_name("win.settings")
        .tooltip_text("Settings")
        .build();

    let menu = gio::Menu::new();
    menu.append(Some("About Rustcast"), Some("app.about"));

    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .primary(true)
        .tooltip_text("Main Menu")
        .build();

    let header = adw::HeaderBar::new();
    header.pack_end(&menu_button);
    header.pack_end(&settings_button);

    header
}
