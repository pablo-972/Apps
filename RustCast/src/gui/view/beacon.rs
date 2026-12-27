use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;

use gtk::cairo;
use gtk::prelude::*;

use crate::gui::types::Status;


const SIZE: i32 = 76;

// The logo is drawn in the units of rustcast.svg, inside this square of it.
const VIEW: (f64, f64) = (20.0, 88.0);

// The waves are arcs around the dot, open to the right.
const CENTER: (f64, f64) = (70.0, 64.0);
const WAVES: [f64; 2] = [22.0, 38.0];
const DOT: f64 = 7.0;
const LINE: f64 = 10.0;

// The blue to pink gradient of the logo, #5fa8ff to #ff6fb1, from its top
// left to its bottom right.
const GRADIENT_LINE: [(f64, f64); 2] = [(28.0, 22.0), (104.0, 106.0)];
const GRADIENT_COLORS: [(f64, f64, f64); 2] = [(0.37, 0.66, 1.0), (1.0, 0.44, 0.69)];

// Red of libadwaita's error color.
const ERROR: (f64, f64, f64) = (0.88, 0.11, 0.14);

// One pulse of the waves while waiting, in seconds, and how much later the
// outer wave follows the inner one.
const PERIOD: f64 = 1.6;
const DELAY: f64 = 0.25;


// How the logo looks.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq
)]
enum Look {
    // Grey and still: sharing is off.
    Off,

    // The waves pulse outwards, like a beacon.
    Waiting,

    // The whole logo, still.
    Live,

    // Red and still.
    Error,
}

// The logo of Rustcast at the top of the window, showing the status.
pub(super) struct Beacon {
    pub(super) area: gtk::DrawingArea,
    look: Rc<Cell<Look>>,
    tick: RefCell<Option<gtk::TickCallbackId>>,
}

impl Beacon {
    pub(super) fn new() -> Self {
        let look = Rc::new(Cell::new(Look::Off));
        let area = gtk::DrawingArea::builder()
            .content_width(SIZE)
            .content_height(SIZE)
            .halign(gtk::Align::Center)
            .build();

        let shown = look.clone();
        area.set_draw_func(move |area, cr, width, height| {
            let seconds = area.frame_clock().map_or(0.0, |clock| clock.frame_time() as f64 / 1e6);
            draw(cr, width, height, shown.get(), seconds, area.color());
        });

        Self {area, look, tick: RefCell::new(None)}
    }

    pub(super) fn show(&self, status: Status) {
        let look = match status {
            Status::Off => Look::Off,
            Status::Waiting => Look::Waiting,
            Status::Live {..} => Look::Live,
            Status::Error => Look::Error,
        };
        self.look.set(look);

        // The pulse needs a new frame all the time, so it only runs while
        // waiting and when the desktop allows animations.
        let pulse = look == Look::Waiting && animations();
        let mut tick = self.tick.borrow_mut();
        match (pulse, tick.is_some()) {
            (true, false) => {
                *tick = Some(self.area.add_tick_callback(|area, _| {
                    area.queue_draw();
                    gtk::glib::ControlFlow::Continue
                }));
            }
            (false, true) => {
                if let Some(id) = tick.take() {
                    id.remove();
                }
            }
            _ => {}
        }

        self.area.queue_draw();
    }
}


fn animations() -> bool {
    gtk::Settings::default().is_none_or(|settings| settings.is_gtk_enable_animations())
}

fn draw(
    cr: &cairo::Context,
    width: i32,
    height: i32,
    look: Look,
    seconds: f64,
    text: gtk::gdk::RGBA
) {
    let (left, side) = VIEW;
    let scale = f64::from(width.min(height)) / side;
    cr.translate(
        (f64::from(width) - side * scale) / 2.0,
        (f64::from(height) - side * scale) / 2.0,
    );
    cr.scale(scale, scale);
    cr.translate(-left, -left);

    cr.set_line_width(LINE);
    cr.set_line_cap(cairo::LineCap::Round);

    let (x, y) = CENTER;
    for (index, radius) in WAVES.into_iter().enumerate() {
        cr.new_sub_path();
        cr.arc(x, y, radius, PI / 4.0, 7.0 * PI / 4.0);
        paint(cr, look, text, wave_alpha(look, seconds, index));
        let _ = cr.stroke();
    }

    cr.new_sub_path();
    cr.arc(x, y, DOT, 0.0, 2.0 * PI);
    paint(cr, look, text, 1.0);
    let _ = cr.fill();
}

// How visible a wave is: the inner one is index 0. While waiting each wave
// fades in and out, the outer one a little later.
fn wave_alpha(look: Look, seconds: f64, index: usize) -> f64 {
    if look != Look::Waiting {
        return 1.0;
    }

    if !animations() {
        return 0.7;
    }

    let phase = (seconds - DELAY * index as f64) / PERIOD;
    let pulse = 0.5 - 0.5 * (2.0 * PI * phase).cos();

    0.25 + 0.75 * pulse
}

// Sets the source for the next shape. The gradient is used while sharing,
// the text color when off, and red on errors.
fn paint(cr: &cairo::Context, look: Look, text: gtk::gdk::RGBA, alpha: f64) {
    match look {
        Look::Off => {
            let alpha = f64::from(text.alpha()) * 0.3 * alpha;
            cr.set_source_rgba(
                f64::from(text.red()),
                f64::from(text.green()),
                f64::from(text.blue()),
                alpha,
            );
        }
        Look::Error => {
            let (red, green, blue) = ERROR;
            cr.set_source_rgba(red, green, blue, alpha);
        }
        Look::Waiting | Look::Live => {
            let [(x0, y0), (x1, y1)] = GRADIENT_LINE;
            let gradient = cairo::LinearGradient::new(x0, y0, x1, y1);
            for (offset, (red, green, blue)) in [0.0, 1.0].into_iter().zip(GRADIENT_COLORS) {
                gradient.add_color_stop_rgba(offset, red, green, blue, alpha);
            }
            let _ = cr.set_source(&gradient);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn still_looks_show_the_waves_fully() {
        for look in [Look::Off, Look::Live, Look::Error] {
            assert_eq!(wave_alpha(look, 0.3, 0), 1.0);
            assert_eq!(wave_alpha(look, 0.3, 1), 1.0);
        }
    }
}
