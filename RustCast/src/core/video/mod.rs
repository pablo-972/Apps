//! The video: reads the display from PipeWire with GStreamer and turns it into
//! JPEG images.

mod output;
mod pipeline;


use gstreamer as gst;
use gstreamer::prelude::*;
use tokio::task::JoinHandle;

use self::output::{send_images, watch_errors};
use self::pipeline::{element, limit_rate, parse};
use crate::core::error::{Error, Result};

pub(crate) use self::output::Output;


// How often PipeWire sends the last image again while the screen is still,
// in milliseconds.
const KEEPALIVE_MS: i32 = 200;


// Size and encoding of the images.
pub(crate) struct Format {
    pub(crate) size: (u32, u32),
    pub(crate) fps: u32,
    pub(crate) quality: u32,
}

// A running pipeline. Dropping it stops the video.
pub(crate) struct Video {
    pipeline: gst::Pipeline,
    watcher: JoinHandle<()>,
}

impl Video {
    // The virtual display of PipeWire node `node_id`. The width and height
    // asked here become the size of the display in GNOME.
    pub(crate) fn pipewire(
        node_id: u32,
        format: &Format,
        output: Output,
        failed: impl Fn(String) + Send + 'static
    ) -> Result<Self> {
        let Format {size: (width, height), fps, quality} = *format;
        let pipeline = parse(&format!(
            "pipewiresrc name=src always-copy=true do-timestamp=true \
             ! capsfilter name=size caps=video/x-raw,width={width},height={height} \
             ! queue leaky=downstream max-size-buffers=1 \
             ! videoconvert ! jpegenc quality={quality} \
             ! appsink name=sink max-buffers=1 drop=true sync=false"
        ))?;

        let source = element(&pipeline, "src")?;
        // "path" takes the node ID that Mutter gives. "target-object" would
        // need its serial number instead.
        source.set_property("path", node_id.to_string());
        // Sends the last image again while the screen is still, so the last
        // change is never held back by the frame limit.
        if source.find_property("keepalive-time").is_some() {
            source.set_property("keepalive-time", KEEPALIVE_MS);
        }

        if let Some(pad) = element(&pipeline, "size")?.static_pad("src") {
            limit_rate(&pad, fps);
        }

        Self::start(pipeline, output, failed)
    }

    // A moving test image, to try the connection without GNOME.
    pub(crate) fn test_pattern(
        format: &Format,
        output: Output,
        failed: impl Fn(String) + Send + 'static
    ) -> Result<Self> {
        let Format {size: (width, height), fps, quality} = *format;
        let pipeline = parse(&format!(
            "videotestsrc is-live=true pattern=ball \
             ! video/x-raw,width={width},height={height},framerate={fps}/1 \
             ! timeoverlay font-desc=\"Sans 48\" \
             ! videoconvert ! jpegenc quality={quality} \
             ! appsink name=sink max-buffers=1 drop=true sync=false"
        ))?;

        Self::start(pipeline, output, failed)
    }

    fn start(
        pipeline: gst::Pipeline,
        output: Output,
        failed: impl Fn(String) + Send + 'static
    ) -> Result<Self> {
        send_images(&element(&pipeline, "sink")?, output)?;
        let watcher = watch_errors(&pipeline, failed)?;

        if let Err(error) = pipeline.set_state(gst::State::Playing) {
            watcher.abort();
            let _ = pipeline.set_state(gst::State::Null);
            return Err(Error::Video(error.to_string()));
        }

        Ok(Self {pipeline, watcher})
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        self.watcher.abort();
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}
