//! The virtual display, asked to Mutter (the compositor of GNOME) over D-Bus.
//!
//! A remote desktop session is linked to a screen cast session, so the touches
//! of the tablet can be sent to the same display it shows. RecordVirtual makes
//! Mutter create a display that only exists in the stream: GNOME treats it as
//! a real monitor, and it disappears when the session stops.

mod input;
mod monitor;
mod proxies;


pub(crate) use monitor::Monitor;
