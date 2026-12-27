use super::client::{Client, ClientId};
use super::usb::UsbStatus;


// Everything the window needs to know, in the order it happens.
#[derive(Debug, Clone)]
pub enum Event {
    // The server is ready: this is the link for the tablets.
    Listening {url: String},

    Connected(Client),
    Disconnected(ClientId),

    DisplayOn {width: u32, height: u32},

    // The display was removed. If it failed, an Error came first.
    DisplayOff,

    // Images sent per second, once a second while the display is on.
    Stats {fps: u32},

    // State of the USB connection, in USB only mode.
    Usb(UsbStatus),

    Error(String),

    // The engine ended: no more events will come.
    Stopped,
}
