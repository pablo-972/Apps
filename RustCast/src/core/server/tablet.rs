use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::SplitSink;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use super::ServerState;
use super::acks::Acks;
use crate::core::engine::Command;
use crate::core::protocol::{Display, Frame, FromTablet, ToTablet};
use crate::core::types::Client;


// How long a disconnected tablet has to receive the notice.
const KICK_TIMEOUT: Duration = Duration::from_secs(2);


type Sink = SplitSink<WebSocket, Message>;


// One tablet, from connecting to leaving. Its messages are read here, and
// the images are sent by another task.
pub(super) async fn run(
    socket: WebSocket,
    state: ServerState,
    address: SocketAddr,
    device: String
) {
    let id = state.next_id.fetch_add(1, Ordering::Relaxed);
    let kick = CancellationToken::new();
    let client = Client {id, address: address.ip(), device};
    let _ = state.commands.send(Command::Join {client, kick: kick.clone()});

    let (sink, mut stream) = socket.split();
    let acks = Arc::new(Acks::default());
    let mut sender = tokio::spawn(send(
        sink,
        state.frames.subscribe(),
        state.display.subscribe(),
        acks.clone(),
        kick.clone(),
    ));
    let mut sender_done = false;

    loop {
        tokio::select! {
            _ = kick.cancelled() => break,
            _ = &mut sender => {
                sender_done = true;
                break;
            }
            message = stream.next() => match message {
                Some(Ok(Message::Text(text))) => receive(text.as_str(), &state, &acks),
                Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
        }
    }

    // A disconnected tablet is told so before the socket closes, so it does
    // not connect again by itself.
    if kick.is_cancelled() && !sender_done {
        let _ = tokio::time::timeout(KICK_TIMEOUT, &mut sender).await;
    }
    sender.abort();
    let _ = state.commands.send(Command::Leave(id));
}


// A message of the tablet: "a" when an image was drawn, or JSON.
fn receive(text: &str, state: &ServerState, acks: &Acks) {
    if text == "a" {
        acks.drawn();
        return;
    }

    let command = match serde_json::from_str::<FromTablet>(text) {
        Ok(FromTablet::Hello {w, h}) => Command::Hello {width: w, height: h},
        Ok(event) => Command::Input(event),
        Err(_) => return,
    };
    let _ = state.commands.send(command);
}

// Sends the newest image whenever the tablet can take it, and the state of
// the display whenever it changes.
async fn send(
    mut sink: Sink,
    mut frames: watch::Receiver<Frame>,
    mut display: watch::Receiver<Display>,
    acks: Arc<Acks>,
    kick: CancellationToken
) {
    let mut last_seq = 0;

    if notify(&mut sink, &mut display).await.is_err() {
        return;
    }

    loop {
        let frame = frames.borrow_and_update().clone();
        let is_new = frame.seq != last_seq && !frame.data.is_empty();

        if is_new && acks.can_send() {
            last_seq = frame.seq;
            acks.sent();
            if sink.send(Message::Binary(frame.data)).await.is_err() {
                return;
            }
        }

        tokio::select! {
            _ = kick.cancelled() => {
                let _ = sink.send(text(&ToTablet::Kicked)).await;
                let _ = sink.send(Message::Close(None)).await;
                return;
            }
            changed = display.changed() => {
                if changed.is_err() || notify(&mut sink, &mut display).await.is_err() {
                    return;
                }
            }
            changed = frames.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            _ = acks.wait() => {}
        }
    }
}

// Tells the tablet the current state of the display, if there is anything
// to tell.
async fn notify(
    sink: &mut Sink,
    display: &mut watch::Receiver<Display>
) -> Result<(), axum::Error> {
    let notice = display.borrow_and_update().notice();

    match notice {
        Some(notice) => sink.send(text(&notice)).await,
        None => Ok(()),
    }
}

fn text(notice: &ToTablet) -> Message {
    Message::Text(serde_json::to_string(notice).unwrap_or_default().into())
}
