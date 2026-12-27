use std::net::SocketAddr;

use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{ConnectInfo, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::ServerState;
use super::tablet;


const PAGE: &str = include_str!("../web/index.html");

// Largest message a tablet may send. Its messages are small JSON texts.
const MAX_MESSAGE: usize = 64 * 1024;


// The token of the link, in ?t=.
#[derive(Deserialize)]
pub(super) struct Access {
    #[serde(default)]
    t: String,
}


pub(super) async fn index(
    State(state): State<ServerState>,
    Query(access): Query<Access>
) -> Response {
    if !state.authorized(&access.t) {
        return forbidden();
    }

    let headers = [
        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
        (header::CACHE_CONTROL, "no-store"),
    ];
    (headers, PAGE).into_response()
}

pub(super) async fn socket(
    upgrade: WebSocketUpgrade,
    State(state): State<ServerState>,
    Query(access): Query<Access>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    headers: HeaderMap
) -> Response {
    if !state.authorized(&access.t) {
        return forbidden();
    }

    let agent = headers.get(header::USER_AGENT).and_then(|value| value.to_str().ok());
    let device = device_name(agent.unwrap_or_default());

    upgrade
        .max_message_size(MAX_MESSAGE)
        .on_upgrade(move |socket| tablet::run(socket, state, address, device))
}


fn forbidden() -> Response {
    let text = "Wrong or missing access token. Open the link shown on your computer.";
    (StatusCode::FORBIDDEN, text).into_response()
}

// A short name for the list of tablets. iPads say they are Macs.
fn device_name(agent: &str) -> String {
    let name = if agent.contains("iPad") || agent.contains("Macintosh") {
        "iPad"
    } else if agent.contains("Android") {
        "Android tablet"
    } else if agent.contains("iPhone") {
        "iPhone"
    } else if agent.contains("Windows") {
        "Windows device"
    } else if agent.contains("Linux") {
        "Linux device"
    } else {
        "Browser"
    };

    name.to_string()
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn devices_are_named_by_their_browser() {
        let android = "Mozilla/5.0 (Linux; Android 14; SM-X710) AppleWebKit/537.36";
        let ipad = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15";

        assert_eq!(device_name(android), "Android tablet");
        assert_eq!(device_name(ipad), "iPad");
        assert_eq!(device_name(""), "Browser");
    }
}
