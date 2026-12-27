use crate::core::{EngineHandle, Settings};


// What the badge above the QR code says.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq
)]
pub(crate) enum Status {
    Off,
    Waiting,
    Live {width: u32, height: u32, fps: u32},
    Error,
}

// A running engine.
pub(crate) struct Running {
    pub engine: EngineHandle,

    // The settings it was started with, to know when a restart is needed.
    pub settings: Settings,
}
