//! The web server: the tablet page, and a WebSocket per tablet for the images
//! and the touches.

mod acks;
mod routes;
mod tablet;


use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};

use crate::core::engine::Command;
use crate::core::protocol::{Display, Frame};


// What every request can reach: the token, the engine and the latest image.
#[derive(Clone)]
pub(crate) struct ServerState {
    pub(crate) token: Arc<str>,
    pub(crate) commands: mpsc::UnboundedSender<Command>,
    pub(crate) frames: Arc<watch::Sender<Frame>>,
    pub(crate) display: Arc<watch::Sender<Display>>,
    pub(crate) next_id: Arc<AtomicU64>,
}


pub(crate) async fn serve(listener: TcpListener, state: ServerState) {
    let app = Router::new()
        .route("/", get(routes::index))
        .route("/ws", get(routes::socket))
        .with_state(state);

    let service = app.into_make_service_with_connect_info::<SocketAddr>();
    let _ = axum::serve(listener, service).await;
}


impl ServerState {
    // Compares the whole token every time, so the time taken tells nothing.
    fn authorized(&self, token: &str) -> bool {
        let expected = self.token.as_bytes();
        let given = token.as_bytes();

        expected.len() == given.len()
            && expected.iter().zip(given).fold(0u8, |diff, (a, b)| diff | (a ^ b)) == 0
    }
}


#[cfg(test)]
mod tests {
    use super::*;


    fn state(token: &str) -> ServerState {
        ServerState {
            token: token.into(),
            commands: mpsc::unbounded_channel().0,
            frames: Arc::new(watch::channel(Frame::default()).0),
            display: Arc::new(watch::channel(Display::Off {reason: String::new()}).0),
            next_id: Arc::new(AtomicU64::new(1)),
        }
    }

    #[test]
    fn only_the_same_token_is_authorized() {
        let state = state("0123456789ab");

        assert!(state.authorized("0123456789ab"));
        assert!(!state.authorized("0123456789ac"));
        assert!(!state.authorized("0123456789"));
        assert!(!state.authorized(""));
    }
}
