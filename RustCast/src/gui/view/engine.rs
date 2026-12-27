//! How the window starts and stops the engine, and what it does with each of
//! its events.

use std::rc::Rc;

use gtk::glib;
use crate::core::{Client, Engine, Event};

use super::window::Window;
use crate::gui::types::{Running, Status};


impl Window {
    pub(super) fn start(self: &Rc<Self>) {
        let settings = self.settings.borrow().clone();
        let (engine, events) = Engine::spawn(&self.runtime, settings.clone());

        let run_id = self.run_id.get() + 1;
        self.run_id.set(run_id);
        self.usb.reset(settings.local_only);
        *self.running.borrow_mut() = Some(Running {engine, settings});
        self.banner.set_revealed(false);
        self.set_status(Status::Waiting);

        let this = Rc::clone(self);
        glib::spawn_future_local(async move {
            while let Ok(event) = events.recv().await {
                if this.run_id.get() != run_id {
                    break;
                }
                this.on_event(event);
            }
        });
    }

    pub(super) fn stop(&self) {
        if let Some(running) = self.running.borrow_mut().take() {
            running.engine.shutdown();
        }

        self.run_id.set(self.run_id.get() + 1);
        self.banner.set_revealed(false);
        self.usb.reset(false);
        self.clear_tablets();
        self.set_status(Status::Off);
    }

    fn on_event(self: &Rc<Self>, event: Event) {
        match event {
            Event::Listening {url} => self.hero.set_link(&url),
            Event::Connected(client) => self.add_tablet(&client),
            Event::Disconnected(id) => self.tablets.remove(id),
            Event::DisplayOn {width, height} => {
                self.size.set(Some((width, height)));
                self.set_status(Status::Live {width, height, fps: 0});
            }
            Event::DisplayOff => {
                self.size.set(None);
                self.set_status(Status::Waiting);
            }
            Event::Stats {fps} => {
                if let Some((width, height)) = self.size.get() {
                    self.set_status(Status::Live {width, height, fps});
                }
            }
            Event::Usb(status) => self.usb.show(&status),
            Event::Error(error) => {
                self.toast(&error);
                if self.size.get().is_none() {
                    self.set_status(Status::Error);
                    self.hero.show_error(&error);
                }
            }
            Event::Stopped => self.on_stopped(),
        }
    }

    // The engine stopped by itself, such as when the port is taken.
    fn on_stopped(&self) {
        if self.running.borrow_mut().take().is_none() {
            return;
        }

        self.clear_tablets();
        if self.status.get() == Status::Error {
            self.hero.show_retry();
        } else {
            self.set_status(Status::Off);
        }
    }

    fn add_tablet(self: &Rc<Self>, client: &Client) {
        let this = Rc::clone(self);
        let id = client.id;

        self.tablets.add(client, move || {
            if let Some(running) = this.running.borrow().as_ref() {
                running.engine.disconnect(id);
            }
        });
        self.toast(&format!("{} connected", client.device));
    }

    fn clear_tablets(&self) {
        self.tablets.clear();
        self.size.set(None);
    }
}
