use tokio::runtime::Handle;
use tokio::sync::mpsc;

use super::command::Command;
use super::run::run;
use crate::core::settings::Settings;
use crate::core::types::{ClientId, Event};


pub struct Engine;

impl Engine {
    // Starts the server on `runtime`. The events can be read from any async
    // runtime, the one of GTK included.
    pub fn spawn(
        runtime: &Handle,
        settings: Settings
    ) -> (EngineHandle, async_channel::Receiver<Event>) {
        let (commands, receiver) = mpsc::unbounded_channel();
        let (events, events_receiver) = async_channel::unbounded();

        runtime.spawn(run(settings, commands.clone(), receiver, events));

        (EngineHandle {commands}, events_receiver)
    }
}


// To control a running engine. Cheap to clone.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    commands: mpsc::UnboundedSender<Command>,
}

impl EngineHandle {
    // Disconnects a tablet. It is told so and does not reconnect by itself.
    pub fn disconnect(&self, id: ClientId) {
        let _ = self.commands.send(Command::Kick(id));
    }

    // Removes the display and stops the server. Event::Stopped follows.
    pub fn shutdown(&self) {
        let _ = self.commands.send(Command::Shutdown);
    }
}
