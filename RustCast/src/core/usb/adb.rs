//! The adb commands used, each one with a time limit.

use std::io;
use std::time::Duration;

use tokio::process::Command;


const ADB_TIMEOUT: Duration = Duration::from_secs(5);


// Serial number and state of every device adb sees.
pub(super) async fn devices() -> io::Result<Vec<(String, String)>> {
    let output = adb(&["devices"]).await?;

    Ok(parse_devices(&output))
}

// Sets the rule, unless the device has it already.
pub(super) async fn forward(serial: &str, rule: &str) -> io::Result<()> {
    let rules = adb(&["-s", serial, "reverse", "--list"]).await.unwrap_or_default();
    if rules.contains(&format!("{rule} {rule}")) {
        return Ok(());
    }

    adb(&["-s", serial, "reverse", rule, rule]).await.map(|_| ())
}

pub(super) async fn remove(serial: &str, rule: &str) -> io::Result<()> {
    adb(&["-s", serial, "reverse", "--remove", rule]).await.map(|_| ())
}

// The model name of the device, such as "SM-X710".
pub(super) async fn model(serial: &str) -> Option<String> {
    let output = adb(&["-s", serial, "shell", "getprop", "ro.product.model"]).await.ok()?;
    let model = output.trim();

    (!model.is_empty()).then(|| model.to_string())
}


async fn adb(arguments: &[&str]) -> io::Result<String> {
    let run = Command::new("adb").args(arguments).kill_on_drop(true).output();
    let output = tokio::time::timeout(ADB_TIMEOUT, run)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "adb did not answer"))??;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(io::Error::other(error));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

// The output of `adb devices`: a header, then one "SERIAL<tab>STATE" line
// per device.
fn parse_devices(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn devices_are_read_with_their_state() {
        let output = "List of devices attached\nR52T\tdevice\nZY22\tunauthorized\n\n";

        assert_eq!(parse_devices(output), [
            ("R52T".to_string(), "device".to_string()),
            ("ZY22".to_string(), "unauthorized".to_string()),
        ]);
    }

    #[test]
    fn no_devices_is_an_empty_list() {
        assert!(parse_devices("List of devices attached\n\n").is_empty());
    }
}
