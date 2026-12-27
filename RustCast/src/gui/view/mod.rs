//! The window
//!
//! The link and its QR code, the USB connection and the connected tablets.
//! The settings are in a dialog behind the gear button. Each part is its own
//! widget group, and the window joins them to the engine.

mod beacon;
mod engine;
mod hero;
mod qr;
mod settings;
mod tablets;
mod usb;
mod window;


pub(crate) use window::build;
