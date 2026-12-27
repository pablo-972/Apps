//! The engine: the tablets, the virtual display and the video, together.
//!
//! It runs as one task on a Tokio runtime and takes its commands one at a
//! time, from the web server and from the interface, so its state needs no
//! locks. What happens is sent back as events.

mod command;
mod display;
mod handle;
mod run;
mod state;


pub(crate) use command::Command;
pub use handle::{Engine, EngineHandle};
