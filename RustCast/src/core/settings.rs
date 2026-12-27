//! Settings of the window, saved as JSON in
//! ~/.config/rustcast/settings.json.

use std::env;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::core::error::{Error, Result};
use crate::core::network::{lan_ip, new_token};


// Size used when the tablet reports a size too small to be real.
const FALLBACK_SIZE: (u32, u32) = (1280, 800);


#[derive(
    Debug,
    Clone,
    PartialEq,
    Serialize,
    Deserialize
)]
#[serde(default)]
pub struct Settings {
    // Port of the web server.
    pub port: u16,

    // Longest side of the display, in pixels. The tablet's own resolution is
    // used up to this.
    pub max_size: u32,

    pub fps: u32,

    // JPEG quality, from 10 to 100.
    pub quality: u32,

    // Seconds the display stays after the last tablet leaves, so reloading
    // the page does not move the windows around.
    pub linger: u64,

    // Part of the link that gives access to the computer.
    pub token: String,

    // Listen on localhost only: for a USB cable with `adb reverse`.
    pub local_only: bool,

    // Send a test image instead of creating a display.
    pub demo: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port: 8765,
            max_size: 1920,
            fps: 30,
            quality: 70,
            linger: 8,
            token: new_token(),
            local_only: false,
            demo: false,
        }
    }
}

impl Settings {
    // The saved settings, or the defaults. A new token is saved at once, so
    // the link stays the same between runs.
    pub fn load() -> Self {
        let saved = fs::read_to_string(path()).ok();
        let mut settings: Self = saved
            .as_deref()
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();

        settings.clamp();
        if saved.is_none() {
            let _ = settings.save();
        }

        settings
    }

    pub fn save(&self) -> Result<()> {
        let path = path();
        let text = serde_json::to_string_pretty(self).unwrap_or_default();

        let write = || {
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            fs::write(&path, text)
        };

        write().map_err(|source| Error::Settings {path: path.clone(), source})
    }

    // Keeps every value in a range that works.
    pub fn clamp(&mut self) {
        self.port = self.port.max(1024);
        self.max_size = self.max_size.clamp(640, 3840);
        self.fps = self.fps.clamp(5, 60);
        self.quality = self.quality.clamp(10, 100);
        self.linger = self.linger.min(600);

        if !is_valid_token(&self.token) {
            self.token = new_token();
        }
    }

    // The link to open on the tablet.
    pub fn url(&self) -> String {
        let host = if self.local_only { "localhost".to_string() } else { lan_ip().to_string() };

        format!("http://{host}:{}/?t={}", self.port, self.token)
    }

    // Size of the display for a tablet of `width` x `height` pixels: the same
    // shape, no larger than max_size, and even sides for the video encoder.
    pub fn display_size(&self, width: u32, height: u32) -> (u32, u32) {
        let too_small = width < 320 || height < 240;
        let (width, height) = if too_small { FALLBACK_SIZE } else { (width, height) };
        let scale = (f64::from(self.max_size) / f64::from(width.max(height))).min(1.0);
        let even = |side: u32| {
            let side = (f64::from(side) * scale) as u32;
            side - side % 2
        };

        (even(width), even(height))
    }
}


// ~/.config/rustcast/settings.json, or the same under $XDG_CONFIG_HOME.
fn path() -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config"));

    config.join("rustcast").join("settings.json")
}

// The token goes in the link as it is, so it must not need escaping.
fn is_valid_token(token: &str) -> bool {
    let valid = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';

    !token.is_empty() && token.chars().all(valid)
}


#[cfg(test)]
mod tests {
    use super::*;


    fn settings(max_size: u32) -> Settings {
        Settings {max_size, ..Settings::default()}
    }

    #[test]
    fn a_small_tablet_keeps_its_resolution() {
        assert_eq!(settings(1920).display_size(1280, 800), (1280, 800));
    }

    #[test]
    fn a_large_tablet_is_scaled_down_with_its_shape() {
        assert_eq!(settings(1920).display_size(2560, 1600), (1920, 1200));
        assert_eq!(settings(1920).display_size(1600, 2560), (1200, 1920));
    }

    #[test]
    fn sides_are_always_even() {
        let (width, height) = settings(1001).display_size(2000, 1333);

        assert_eq!(width % 2, 0);
        assert_eq!(height % 2, 0);
    }

    #[test]
    fn a_size_too_small_to_be_real_is_replaced() {
        assert_eq!(settings(1920).display_size(0, 0), FALLBACK_SIZE);
    }

    #[test]
    fn clamp_fixes_values_out_of_range() {
        let mut settings = Settings {
            port: 80,
            max_size: 99_999,
            fps: 0,
            quality: 0,
            linger: 99_999,
            token: "a b".to_string(),
            ..Settings::default()
        };
        settings.clamp();

        assert_eq!(settings.port, 1024);
        assert_eq!(settings.max_size, 3840);
        assert_eq!(settings.fps, 5);
        assert_eq!(settings.quality, 10);
        assert_eq!(settings.linger, 600);
        assert!(is_valid_token(&settings.token));
    }

    #[test]
    fn the_usb_link_points_to_localhost() {
        let settings = Settings {local_only: true, token: "abc".to_string(), ..Settings::default()};

        assert_eq!(settings.url(), "http://localhost:8765/?t=abc");
    }

    #[test]
    fn missing_fields_take_their_default() {
        let settings: Settings = serde_json::from_str(r#"{"port": 9000}"#).unwrap();

        assert_eq!(settings.port, 9000);
        assert_eq!(settings.fps, Settings::default().fps);
    }
}
