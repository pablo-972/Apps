use std::collections::HashMap;
use std::time::Duration;

use futures_util::StreamExt;
use tokio::task::JoinHandle;
use zbus::Connection;
use zbus::zvariant::{OwnedObjectPath, Value};

use super::proxies::{
    RemoteDesktopProxy,
    RemoteDesktopSessionProxy,
    ScreenCastProxy,
    ScreenCastSessionProxy,
    ScreenCastStreamProxy,
};
use crate::core::error::{Error, Result};


// How long GNOME has to send the PipeWire stream of a new display.
const STREAM_TIMEOUT: Duration = Duration::from_secs(10);

// Cursor mode of the stream: the pointer is drawn inside the image.
const CURSOR_EMBEDDED: u32 = 1;


// A virtual display of GNOME. It exists until stop() is called or GNOME
// closes the session.
pub(crate) struct Monitor {
    pub(super) session: RemoteDesktopSessionProxy<'static>,
    pub(super) stream: String,

    // PipeWire node of the stream, for the video.
    pub(crate) node_id: u32,

    watcher: JoinHandle<()>,
}

impl Monitor {
    // Creates the display. The size comes later, from the video pipeline:
    // Mutter gives the display the size the stream is read at.
    //
    // `closed` runs if GNOME ends the session by itself.
    pub(crate) async fn create(
        gnome: &Connection,
        closed: impl FnOnce() + Send + 'static
    ) -> Result<Self> {
        let session = remote_desktop(gnome).await?;
        let stream_path = virtual_stream(gnome, &session).await?;
        let stream = ScreenCastStreamProxy::builder(gnome)
            .path(stream_path.clone())?
            .build()
            .await?;

        // Listen before starting, or the signals could come first.
        let mut added = stream.receive_pipe_wire_stream_added().await?;
        let mut closed_signal = session.receive_closed().await?;
        session.start().await?;

        let node_id = match tokio::time::timeout(STREAM_TIMEOUT, added.next()).await {
            Ok(Some(signal)) => signal.args()?.node_id,
            _ => {
                let _ = session.stop().await;
                return Err(Error::Timeout);
            }
        };

        let watcher = tokio::spawn(async move {
            if closed_signal.next().await.is_some() {
                closed();
            }
        });

        Ok(Self {session, stream: stream_path.to_string(), node_id, watcher})
    }

    // Removes the display.
    pub(crate) async fn stop(&self) {
        self.watcher.abort();
        let _ = self.session.stop().await;
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.watcher.abort();
    }
}


// The session that takes the input.
async fn remote_desktop(gnome: &Connection) -> Result<RemoteDesktopSessionProxy<'static>> {
    let path = RemoteDesktopProxy::new(gnome).await?.create_session().await?;
    let session = RemoteDesktopSessionProxy::builder(gnome).path(path)?.build().await?;

    Ok(session)
}

// The screen cast linked to the remote desktop session, and its virtual
// stream: the new display.
async fn virtual_stream(
    gnome: &Connection,
    session: &RemoteDesktopSessionProxy<'_>
) -> Result<OwnedObjectPath> {
    let session_id = session.session_id().await?;

    let cast_properties = HashMap::from([
        ("remote-desktop-session-id", Value::from(session_id.as_str())),
    ]);
    let cast_path = ScreenCastProxy::new(gnome).await?.create_session(cast_properties).await?;
    let cast = ScreenCastSessionProxy::builder(gnome).path(cast_path)?.build().await?;

    let stream_properties = HashMap::from([("cursor-mode", Value::from(CURSOR_EMBEDDED))]);
    let stream_path = cast.record_virtual(stream_properties).await?;

    Ok(stream_path)
}
