//! USB connection for Android tablets, with adb.
//!
//! `adb reverse` makes the tablet's localhost:PORT reach this computer's
//! localhost:PORT through the cable. The rule is lost when the cable is
//! unplugged, so the watcher checks every two seconds and sets it again.

mod adb;


use std::collections::HashMap;
use std::io;
use std::time::Duration;

use crate::core::types::{Event, UsbStatus};


const CHECK_EVERY: Duration = Duration::from_secs(2);


// Keeps the port forwarded while the engine runs. Reports every change.
pub(crate) async fn watch(port: u16, events: async_channel::Sender<Event>) {
    let mut last = None;
    let mut models = HashMap::new();
    let mut ticker = tokio::time::interval(CHECK_EVERY);

    loop {
        ticker.tick().await;

        let status = check(port, &mut models).await;
        if last.as_ref() != Some(&status) {
            let _ = events.try_send(Event::Usb(status.clone()));
            last = Some(status);
        }
    }
}

// Removes the forwarding of `port` from every device, leaving other rules.
pub(crate) async fn cleanup(port: u16) {
    let rule = rule(port);

    for (serial, _) in adb::devices().await.unwrap_or_default() {
        let _ = adb::remove(&serial, &rule).await;
    }
}


// Forwards the port to every authorized device. `models` keeps the name of
// each device, so it is asked only once.
async fn check(port: u16, models: &mut HashMap<String, String>) -> UsbStatus {
    let devices = match adb::devices().await {
        Ok(devices) => devices,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return UsbStatus::NotInstalled,
        Err(error) => return UsbStatus::Failed(error.to_string()),
    };

    let rule = rule(port);
    let mut ready = Vec::new();
    let mut unauthorized = false;

    for (serial, state) in devices {
        match state.as_str() {
            "device" => {
                if let Err(error) = adb::forward(&serial, &rule).await {
                    return UsbStatus::Failed(format!("adb reverse: {error}"));
                }
                if !models.contains_key(&serial) {
                    let model = adb::model(&serial).await;
                    models.insert(serial.clone(), model.unwrap_or_else(|| "Android device".into()));
                }
                ready.push(models[&serial].clone());
            }
            "unauthorized" => unauthorized = true,
            _ => {}
        }
    }

    if !ready.is_empty() {
        UsbStatus::Ready {model: ready.join(", ")}
    } else if unauthorized {
        UsbStatus::Unauthorized
    } else {
        UsbStatus::NoDevice
    }
}

// The same port on both ends.
fn rule(port: u16) -> String {
    format!("tcp:{port}")
}
