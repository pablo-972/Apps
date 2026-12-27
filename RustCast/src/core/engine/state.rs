use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use zbus::Connection;

use super::command::Command;
use super::display::Active;
use crate::core::error::{Error, Result};
use crate::core::protocol::{Display, Frame};
use crate::core::server::{self, ServerState};
use crate::core::settings::Settings;
use crate::core::types::{ClientId, Event};
use crate::core::usb;


// Everything the engine keeps while it runs.
pub(super) struct State {
    pub(super) settings: Settings,

    // None in demo mode.
    pub(super) gnome: Option<Connection>,

    pub(super) commands: mpsc::UnboundedSender<Command>,
    pub(super) events: async_channel::Sender<Event>,

    server: JoinHandle<()>,

    // Keeps `adb reverse` set, in USB only mode.
    usb: Option<JoinHandle<()>>,

    // Shared with the web server: the latest image and the display state.
    pub(super) frames: Arc<watch::Sender<Frame>>,
    pub(super) display: Arc<watch::Sender<Display>>,

    // Images sent since the last report of the frame rate.
    pub(super) counter: Arc<AtomicU32>,

    clients: HashMap<ClientId, CancellationToken>,
    pub(super) active: Option<Active>,

    // Raised with every new display and every wait, so the old ones can be
    // told apart when their commands arrive late.
    pub(super) display_generation: u64,
    linger_generation: u64,
}

impl State {
    pub(super) async fn start(
        settings: Settings,
        commands: mpsc::UnboundedSender<Command>,
        events: async_channel::Sender<Event>
    ) -> Result<Self> {
        gstreamer::init().map_err(|error| Error::Video(error.to_string()))?;

        let listener = bind(&settings).await?;
        let gnome = if settings.demo { None } else { Some(Connection::session().await?) };

        let frames = Arc::new(watch::channel(Frame::default()).0);
        let display = Arc::new(watch::channel(Display::Off {reason: String::new()}).0);
        let server = tokio::spawn(server::serve(listener, ServerState {
            token: settings.token.as_str().into(),
            commands: commands.clone(),
            frames: frames.clone(),
            display: display.clone(),
            next_id: Arc::new(AtomicU64::new(1)),
        }));

        let _ = events.try_send(Event::Listening {url: settings.url()});

        let usb = settings
            .local_only
            .then(|| tokio::spawn(usb::watch(settings.port, events.clone())));

        Ok(Self {
            settings,
            gnome,
            commands,
            events,
            server,
            usb,
            frames,
            display,
            counter: Arc::new(AtomicU32::new(0)),
            clients: HashMap::new(),
            active: None,
            display_generation: 0,
            linger_generation: 0,
        })
    }

    pub(super) async fn handle(&mut self, command: Command) {
        match command {
            Command::Join {client, kick} => {
                self.clients.insert(client.id, kick);
                self.emit(Event::Connected(client));
            }
            Command::Hello {width, height} => self.resize(width, height).await,
            Command::Input(event) => {
                if let Some(Active {size, monitor: Some(monitor), ..}) = &self.active {
                    monitor.input(&event, *size).await;
                }
            }
            Command::Leave(id) => self.leave(id),
            Command::Kick(id) => {
                if let Some(kick) = self.clients.get(&id) {
                    kick.cancel();
                }
            }
            Command::Linger(generation) => {
                if generation == self.linger_generation && self.clients.is_empty() {
                    self.stop_display("no tablets connected").await;
                }
            }
            Command::DisplayFailed {generation, reason} => {
                if generation == self.display_generation && self.active.is_some() {
                    self.emit(Event::Error(reason.clone()));
                    self.stop_display(&reason).await;
                }
            }
            Command::Shutdown => {}
        }
    }

    pub(super) fn report_stats(&self) {
        let fps = self.counter.swap(0, Ordering::Relaxed);

        if self.active.is_some() {
            self.emit(Event::Stats {fps});
        }
    }

    // Removes the display, stops the server and the USB watcher.
    pub(super) async fn shutdown(mut self) {
        self.stop_display("").await;
        self.server.abort();

        if let Some(watcher) = self.usb.take() {
            watcher.abort();
            usb::cleanup(self.settings.port).await;
        }
    }

    pub(super) fn emit(&self, event: Event) {
        let _ = self.events.try_send(event);
    }

    // A tablet told its size. A new size, such as from a turned tablet,
    // makes the display again.
    async fn resize(&mut self, width: u32, height: u32) {
        self.linger_generation += 1;

        let size = self.settings.display_size(width, height);
        if self.active.as_ref().is_some_and(|active| active.size == size) {
            return;
        }

        self.stop_display("resolution changed").await;
        self.start_display(size).await;
    }

    // When the last tablet leaves, the display stays for a while, so
    // reloading the page does not move the windows around.
    fn leave(&mut self, id: ClientId) {
        if self.clients.remove(&id).is_some() {
            self.emit(Event::Disconnected(id));
        }

        if !self.clients.is_empty() || self.active.is_none() {
            return;
        }

        self.linger_generation += 1;
        let generation = self.linger_generation;
        let commands = self.commands.clone();
        let delay = Duration::from_secs(self.settings.linger);

        tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            let _ = commands.send(Command::Linger(generation));
        });
    }
}


// Localhost only for the USB cable: the tablet comes in through adb.
async fn bind(settings: &Settings) -> Result<TcpListener> {
    let host = if settings.local_only { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };

    TcpListener::bind((host, settings.port))
        .await
        .map_err(|source| Error::Bind {port: settings.port, source})
}
