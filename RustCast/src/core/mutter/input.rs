use super::monitor::Monitor;
use crate::core::protocol::FromTablet;


// Linux button codes, from input-event-codes.h: left, right and middle.
const BUTTONS: [i32; 3] = [0x110, 0x111, 0x112];

// Touch slots the page may use.
const MAX_SLOT: u32 = 9;

// Wheel steps taken from one message, so a broken page cannot flood GNOME.
const MAX_STEPS: i32 = 10;


impl Monitor {
    // Sends an event of the tablet to the display of `size` pixels.
    pub(crate) async fn input(&self, event: &FromTablet, size: (u32, u32)) {
        let to_x = |x: f64| to_pixels(x, size.0);
        let to_y = |y: f64| to_pixels(y, size.1);
        let stream = self.stream.as_str();
        let session = &self.session;

        // Lost events do no harm: the next one corrects the position.
        let _ = match *event {
            FromTablet::PointerMove {x, y} => {
                session.notify_pointer_motion_absolute(stream, to_x(x), to_y(y)).await
            }
            FromTablet::PointerButton {b, p} if BUTTONS.contains(&b) => {
                session.notify_pointer_button(b, p).await
            }
            FromTablet::TouchDown {s, x, y} => {
                session.notify_touch_down(stream, s.min(MAX_SLOT), to_x(x), to_y(y)).await
            }
            FromTablet::TouchMove {s, x, y} => {
                session.notify_touch_motion(stream, s.min(MAX_SLOT), to_x(x), to_y(y)).await
            }
            FromTablet::TouchUp {s} => session.notify_touch_up(s.min(MAX_SLOT)).await,
            FromTablet::Wheel {a, n} => {
                session.notify_pointer_axis_discrete(a.min(1), n.clamp(-MAX_STEPS, MAX_STEPS)).await
            }
            _ => Ok(()),
        };
    }
}


// A coordinate from 0 to 1 as a pixel of a side of `length` pixels.
fn to_pixels(position: f64, length: u32) -> f64 {
    position.clamp(0.0, 1.0) * f64::from(length.saturating_sub(1))
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn positions_go_from_the_first_to_the_last_pixel() {
        assert_eq!(to_pixels(0.0, 1920), 0.0);
        assert_eq!(to_pixels(1.0, 1920), 1919.0);
        assert_eq!(to_pixels(0.5, 101), 50.0);
    }

    #[test]
    fn positions_outside_the_page_stay_on_the_display() {
        assert_eq!(to_pixels(-3.0, 1920), 0.0);
        assert_eq!(to_pixels(7.0, 1920), 1919.0);
        assert_eq!(to_pixels(0.5, 0), 0.0);
    }
}
