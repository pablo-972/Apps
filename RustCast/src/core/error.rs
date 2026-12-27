use std::io;
use std::path::PathBuf;


// Errors that stop the engine or the display. The window shows them as they
// are, so each one says what to check.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot talk to GNOME: {0}. Is this a GNOME session on Wayland?")]
    Gnome(#[from] zbus::Error),

    #[error("GNOME did not send the display stream in time")]
    Timeout,

    #[error("video: {0}")]
    Video(String),

    #[error("cannot open port {port}: {source}")]
    Bind {port: u16, #[source] source: io::Error},

    #[error("cannot write {}: {source}", path.display())]
    Settings {path: PathBuf, #[source] source: io::Error},
}


pub type Result<T> = std::result::Result<T, Error>;
