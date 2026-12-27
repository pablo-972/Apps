use tokio_util::sync::CancellationToken;

use crate::core::protocol::FromTablet;
use crate::core::types::{Client, ClientId};


// What the engine is asked to do, by the web server, by the interface or by
// its own timers.
#[derive(Debug)]
pub(crate) enum Command {
    // A tablet connected. Cancelling `kick` disconnects it.
    Join {client: Client, kick: CancellationToken},

    // A tablet told the size of its screen.
    Hello {width: u32, height: u32},

    Input(FromTablet),
    Leave(ClientId),
    Kick(ClientId),

    // The wait after the last tablet left is over.
    Linger(u64),

    // The video or GNOME stopped the display of that generation.
    DisplayFailed {generation: u64, reason: String},

    Shutdown,
}
