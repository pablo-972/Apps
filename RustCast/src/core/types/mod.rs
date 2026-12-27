//! Types shared with the window.
//!
//! The tablets, what the engine reports and the state of the USB connection.

mod client;
mod event;
mod usb;


pub use client::{Client, ClientId};
pub use event::Event;
pub use usb::UsbStatus;
