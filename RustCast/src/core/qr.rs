//! QR code of the link, for the window.

use qrcode::{Color, QrCode};


pub struct Qr {
    size: usize,
    dark: Vec<bool>,
}

impl Qr {
    pub fn new(text: &str) -> Option<Self> {
        let code = QrCode::new(text.as_bytes()).ok()?;
        let dark = code.to_colors().into_iter().map(|color| color == Color::Dark).collect();

        Some(Self {size: code.width(), dark})
    }

    // Modules per side, without the quiet zone.
    pub fn size(&self) -> usize {
        self.size
    }

    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.size && y < self.size && self.dark[y * self.size + x]
    }
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn the_code_is_square_and_has_dark_modules() {
        let qr = Qr::new("http://192.168.1.2:8765/?t=0123456789ab").unwrap();
        let dark = (0..qr.size()).flat_map(|y| (0..qr.size()).map(move |x| (x, y)));

        assert!(qr.size() >= 21);
        assert!(dark.filter(|&(x, y)| qr.is_dark(x, y)).count() > 0);
    }

    #[test]
    fn outside_the_code_is_light() {
        let qr = Qr::new("link").unwrap();

        assert!(!qr.is_dark(qr.size(), 0));
        assert!(!qr.is_dark(0, qr.size()));
    }
}
