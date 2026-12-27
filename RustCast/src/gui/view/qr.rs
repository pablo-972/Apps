use std::cell::RefCell;
use std::rc::Rc;

use gtk::cairo;
use gtk::prelude::*;
use crate::core::Qr;


const SIZE: i32 = 200;

// Color of the dark modules, drawn on the white card.
const DARK: (f64, f64, f64) = (0.1, 0.1, 0.12);


// The QR code of the link, on a white card.
pub(super) struct QrView {
    pub(super) card: gtk::Box,
    area: gtk::DrawingArea,
    code: Rc<RefCell<Option<Qr>>>,
}

impl QrView {
    pub(super) fn new() -> Self {
        let code = Rc::new(RefCell::new(None::<Qr>));
        let area = gtk::DrawingArea::builder().content_width(SIZE).content_height(SIZE).build();
        let card = gtk::Box::builder()
            .halign(gtk::Align::Center)
            .css_classes(["qr-card"])
            .build();
        card.append(&area);

        let shown = code.clone();
        area.set_draw_func(move |_, cr, width, height| {
            if let Some(code) = shown.borrow().as_ref() {
                draw(code, cr, width, height);
            }
        });

        Self {card, area, code}
    }

    pub(super) fn set(&self, text: &str) {
        *self.code.borrow_mut() = Qr::new(text);
        self.area.queue_draw();
    }

    // Faded while sharing is off: the code does not work then.
    pub(super) fn set_dimmed(&self, dimmed: bool) {
        if dimmed {
            self.card.add_css_class("dimmed");
        } else {
            self.card.remove_css_class("dimmed");
        }
    }
}


// Dark modules on white, centered, each one a whole number of pixels so the
// edges stay sharp.
fn draw(code: &Qr, cr: &cairo::Context, width: i32, height: i32) {
    let modules = code.size() as f64;
    let cell = (f64::from(width.min(height)) / modules).floor().max(1.0);
    let left = ((f64::from(width) - cell * modules) / 2.0).floor();
    let top = ((f64::from(height) - cell * modules) / 2.0).floor();

    let (red, green, blue) = DARK;
    cr.set_source_rgb(red, green, blue);

    for y in 0..code.size() {
        for x in 0..code.size() {
            if code.is_dark(x, y) {
                cr.rectangle(left + x as f64 * cell, top + y as f64 * cell, cell, cell);
            }
        }
    }

    let _ = cr.fill();
}
