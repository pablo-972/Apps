//! Core.
//!
//! Asks GNOME for a virtual display, streams it to the tablets and sends their
//! touches back. The window only starts it and shows what it reports, and this
//! module knows nothing about GTK.

mod engine;
mod error;
mod mutter;
mod network;
mod protocol;
mod qr;
mod server;
mod settings;
mod types;
mod usb;
mod video;


pub use engine::{Engine, EngineHandle};
pub use network::new_token;
pub use qr::Qr;
pub use settings::Settings;
pub use types::{
    Client,
    ClientId,
    Event,
    UsbStatus,
};
