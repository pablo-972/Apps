use std::sync::Mutex;
use std::time::{Duration, Instant};

use gstreamer as gst;
use gstreamer::prelude::*;

use crate::core::error::{Error, Result};


pub(super) fn parse(description: &str) -> Result<gst::Pipeline> {
    gst::parse::launch(description)
        .map_err(|error| Error::Video(error.to_string()))?
        .downcast::<gst::Pipeline>()
        .map_err(|_| Error::Video("not a pipeline".into()))
}

pub(super) fn element(pipeline: &gst::Pipeline, name: &str) -> Result<gst::Element> {
    pipeline
        .by_name(name)
        .ok_or_else(|| Error::Video(format!("missing element {name}")))
}

// Lets at most `fps` images per second through `pad`. GNOME sends one per
// change of the screen, up to the refresh rate of the display.
pub(super) fn limit_rate(pad: &gst::Pad, fps: u32) {
    let interval = Duration::from_secs_f64(1.0 / f64::from(fps.max(1)));
    let last = Mutex::new(None::<Instant>);

    let _ = pad.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        let now = Instant::now();
        let mut last = last.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

        if last.is_some_and(|time| now.duration_since(time) < interval) {
            return gst::PadProbeReturn::Drop;
        }
        *last = Some(now);

        gst::PadProbeReturn::Ok
    });
}
