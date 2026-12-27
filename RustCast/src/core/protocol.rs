//! What the engine, the web server and the tablet page tell each other.

use bytes::Bytes;
use serde::{Deserialize, Serialize};


// The latest JPEG image of the display. The number changes with every new
// image, so each tablet knows whether it has already sent it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Frame {
    pub(crate) seq: u64,
    pub(crate) data: Bytes,
}

// Whether the virtual display exists, as the tablets see it.
#[derive(Debug, Clone)]
pub(crate) enum Display {
    On {width: u32, height: u32},

    // An empty reason means nothing worth showing to the tablet.
    Off {reason: String},
}

// Messages from the tablet page. Coordinates go from 0 to 1, so they do not
// depend on the size of the page. Short names: they are sent many times a
// second.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "t")]
pub(crate) enum FromTablet {
    // Size of the page, in device pixels.
    #[serde(rename = "hello")]
    Hello {w: u32, h: u32},

    #[serde(rename = "pm")]
    PointerMove {x: f64, y: f64},

    // Button `b` (Linux code), pressed or released.
    #[serde(rename = "pb")]
    PointerButton {b: i32, p: bool},

    // Finger `s` down, moved and up.
    #[serde(rename = "td")]
    TouchDown {s: u32, x: f64, y: f64},

    #[serde(rename = "tm")]
    TouchMove {s: u32, x: f64, y: f64},

    #[serde(rename = "tu")]
    TouchUp {s: u32},

    // `n` steps on axis `a`: 0 vertical, 1 horizontal.
    #[serde(rename = "wh")]
    Wheel {a: u32, n: i32},
}

// Messages to the tablet page. Images go as binary messages instead.
#[derive(Debug, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub(crate) enum ToTablet {
    Mode {w: u32, h: u32},
    Stopped {reason: String},
    Kicked,
}

impl Display {
    // What a tablet is told about the display. None when there is nothing to
    // show.
    pub(crate) fn notice(&self) -> Option<ToTablet> {
        match self {
            Display::On {width, height} => Some(ToTablet::Mode {w: *width, h: *height}),
            Display::Off {reason} if reason.is_empty() => None,
            Display::Off {reason} => Some(ToTablet::Stopped {reason: reason.clone()}),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn messages_of_the_page_are_read() {
        let read = |json| serde_json::from_str::<FromTablet>(json).unwrap();

        let touch = read(r#"{"t":"td","s":1,"x":0.5,"y":0.25}"#);
        let hello = read(r#"{"t":"hello","w":2560,"h":1600}"#);

        assert_eq!(touch, FromTablet::TouchDown {s: 1, x: 0.5, y: 0.25});
        assert_eq!(hello, FromTablet::Hello {w: 2560, h: 1600});
    }

    #[test]
    fn unknown_messages_are_an_error() {
        assert!(serde_json::from_str::<FromTablet>(r#"{"t":"zz"}"#).is_err());
    }

    #[test]
    fn messages_to_the_page_use_short_tags() {
        let mode = serde_json::to_string(&ToTablet::Mode {w: 10, h: 20}).unwrap();
        let kicked = serde_json::to_string(&ToTablet::Kicked).unwrap();

        assert_eq!(mode, r#"{"t":"mode","w":10,"h":20}"#);
        assert_eq!(kicked, r#"{"t":"kicked"}"#);
    }

    #[test]
    fn a_display_removed_on_purpose_tells_nothing() {
        assert!(Display::Off {reason: String::new()}.notice().is_none());
        assert!(Display::Off {reason: "gone".to_string()}.notice().is_some());
    }
}
