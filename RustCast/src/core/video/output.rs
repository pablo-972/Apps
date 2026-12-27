use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use bytes::Bytes;
use futures_util::StreamExt;
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::core::error::{Error, Result};
use crate::core::protocol::Frame;


// Where the images go: the latest one, and a count for the frame rate.
pub(crate) struct Output {
    pub(crate) frames: Arc<watch::Sender<Frame>>,
    pub(crate) counter: Arc<AtomicU32>,
}


// Publishes every new image of `sink` in `output`. A still screen gives the
// same image again and again: those are not sent to the tablets.
pub(super) fn send_images(sink: &gst::Element, output: Output) -> Result<()> {
    let sink = sink
        .clone()
        .downcast::<gst_app::AppSink>()
        .map_err(|_| Error::Video("the sink is not an appsink".into()))?;

    let mut last = Bytes::new();
    let callbacks = gst_app::AppSinkCallbacks::builder()
        .new_sample(move |sink| {
            let sample = sink.pull_sample().map_err(|_| gst::FlowError::Eos)?;
            let Some(buffer) = sample.buffer() else { return Ok(gst::FlowSuccess::Ok) };
            let Ok(map) = buffer.map_readable() else { return Ok(gst::FlowSuccess::Ok) };

            if map.as_slice() != &last[..] {
                last = Bytes::copy_from_slice(map.as_slice());
                output.publish(last.clone());
            }

            Ok(gst::FlowSuccess::Ok)
        })
        .build();
    sink.set_callbacks(callbacks);

    Ok(())
}

// Calls `failed` with the first error of the pipeline.
pub(super) fn watch_errors(
    pipeline: &gst::Pipeline,
    failed: impl Fn(String) + Send + 'static
) -> Result<JoinHandle<()>> {
    let bus = pipeline
        .bus()
        .ok_or_else(|| Error::Video("the pipeline has no bus".into()))?;

    let watcher = tokio::spawn(async move {
        let mut messages = bus.stream();

        while let Some(message) = messages.next().await {
            if let gst::MessageView::Error(error) = message.view() {
                let detail = error.debug().map(|text| text.to_string()).unwrap_or_default();
                failed(format!("{} ({detail})", error.error()));
                break;
            }
        }
    });

    Ok(watcher)
}


impl Output {
    fn publish(&self, data: Bytes) {
        self.frames.send_modify(|frame| {
            frame.seq += 1;
            frame.data = data;
        });
        self.counter.fetch_add(1, Ordering::Relaxed);
    }
}
