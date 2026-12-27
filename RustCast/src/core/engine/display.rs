use bytes::Bytes;

use super::command::Command;
use super::state::State;
use crate::core::error::Result;
use crate::core::mutter::Monitor;
use crate::core::protocol::Display;
use crate::core::types::Event;
use crate::core::video::{Format, Output, Video};


// The display while it exists.
pub(super) struct Active {
    pub(super) size: (u32, u32),
    video: Video,

    // None in demo mode.
    pub(super) monitor: Option<Monitor>,
}

impl State {
    pub(super) async fn start_display(&mut self, size: (u32, u32)) {
        self.display_generation += 1;

        match self.open_display(size).await {
            Ok(active) => {
                let (width, height) = size;
                self.active = Some(active);
                self.display.send_replace(Display::On {width, height});
                self.emit(Event::DisplayOn {width, height});
            }
            Err(error) => {
                let reason = error.to_string();
                self.display.send_replace(Display::Off {reason: reason.clone()});
                self.emit(Event::Error(reason));
            }
        }
    }

    pub(super) async fn stop_display(&mut self, reason: &str) {
        let Some(Active {video, monitor, ..}) = self.active.take() else {
            return;
        };

        // The video first, so it does not report the end of the stream as an
        // error.
        drop(video);
        if let Some(monitor) = monitor {
            monitor.stop().await;
        }

        // An empty image tells the tablets there is nothing to draw.
        self.frames.send_modify(|frame| {
            frame.seq += 1;
            frame.data = Bytes::new();
        });
        self.display.send_replace(Display::Off {reason: reason.to_string()});
        self.emit(Event::DisplayOff);
    }

    async fn open_display(&self, size: (u32, u32)) -> Result<Active> {
        let format = Format {size, fps: self.settings.fps, quality: self.settings.quality};
        let output = Output {frames: self.frames.clone(), counter: self.counter.clone()};
        let failed = self.on_failure();

        let Some(gnome) = &self.gnome else {
            let video = Video::test_pattern(&format, output, failed)?;
            return Ok(Active {size, video, monitor: None});
        };

        let closed = failed.clone();
        let on_close = move || closed("GNOME closed the display".into());
        let monitor = Monitor::create(gnome, on_close).await?;

        match Video::pipewire(monitor.node_id, &format, output, failed) {
            Ok(video) => Ok(Active {size, video, monitor: Some(monitor)}),
            Err(error) => {
                monitor.stop().await;
                Err(error)
            }
        }
    }

    // What the video and GNOME call when the display stops by itself. The
    // generation tells a late call from an old display apart.
    fn on_failure(&self) -> impl Fn(String) + Clone + Send + 'static {
        let generation = self.display_generation;
        let commands = self.commands.clone();

        move |reason: String| {
            let _ = commands.send(Command::DisplayFailed {generation, reason});
        }
    }
}
