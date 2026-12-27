use std::cell::RefCell;
use std::collections::HashMap;

use adw::prelude::*;
use crate::core::{Client, ClientId};


// The connected tablets, each one with a Disconnect button.
pub(super) struct TabletList {
    pub(super) group: adw::PreferencesGroup,
    placeholder: adw::ActionRow,
    rows: RefCell<HashMap<ClientId, adw::ActionRow>>,
}

impl TabletList {
    pub(super) fn new() -> Self {
        let group = adw::PreferencesGroup::builder()
            .title("Connected Tablets")
            .description("All of them show the same extended display.")
            .build();
        let placeholder = adw::ActionRow::builder()
            .title("No tablets connected")
            .subtitle("Scan the code or open the link in the tablet's browser")
            .build();
        placeholder.add_prefix(&gtk::Image::from_icon_name("input-tablet-symbolic"));
        group.add(&placeholder);

        Self {group, placeholder, rows: RefCell::new(HashMap::new())}
    }

    pub(super) fn add(&self, client: &Client, disconnect: impl Fn() + 'static) {
        let row = adw::ActionRow::builder()
            .title(client.device.as_str())
            .subtitle(client.address.to_string())
            .build();
        row.add_prefix(&gtk::Image::from_icon_name("input-tablet-symbolic"));

        let button = gtk::Button::builder()
            .label("Disconnect")
            .valign(gtk::Align::Center)
            .css_classes(["destructive-action"])
            .build();
        button.connect_clicked(move |button| {
            button.set_sensitive(false);
            disconnect();
        });
        row.add_suffix(&button);

        self.group.add(&row);
        self.rows.borrow_mut().insert(client.id, row);
        self.placeholder.set_visible(false);
    }

    pub(super) fn remove(&self, id: ClientId) {
        if let Some(row) = self.rows.borrow_mut().remove(&id) {
            self.group.remove(&row);
        }

        self.placeholder.set_visible(self.rows.borrow().is_empty());
    }

    pub(super) fn clear(&self) {
        for (_, row) in self.rows.borrow_mut().drain() {
            self.group.remove(&row);
        }

        self.placeholder.set_visible(true);
    }
}
