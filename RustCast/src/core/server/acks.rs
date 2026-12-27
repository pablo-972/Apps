use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::Notify;


// Images sent to a tablet and not yet drawn by it. More would only queue up
// on the network and add delay.
const MAX_IN_FLIGHT: usize = 2;


// Counts the images a tablet has not drawn yet. The tablet answers "a" for
// each image it draws.
#[derive(Default)]
pub(super) struct Acks {
    in_flight: AtomicUsize,
    drawn: Notify,
}

impl Acks {
    pub(super) fn can_send(&self) -> bool {
        self.in_flight.load(Ordering::Acquire) < MAX_IN_FLIGHT
    }

    pub(super) fn sent(&self) {
        self.in_flight.fetch_add(1, Ordering::AcqRel);
    }

    // Only the task that reads the tablet calls this, so the count cannot go
    // below zero between the check and the subtraction.
    pub(super) fn drawn(&self) {
        if self.in_flight.load(Ordering::Acquire) > 0 {
            self.in_flight.fetch_sub(1, Ordering::AcqRel);
        }
        self.drawn.notify_one();
    }

    // Waits until the tablet draws an image.
    pub(super) async fn wait(&self) {
        self.drawn.notified().await;
    }
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn sending_stops_until_an_image_is_drawn() {
        let acks = Acks::default();

        for _ in 0..MAX_IN_FLIGHT {
            assert!(acks.can_send());
            acks.sent();
        }
        assert!(!acks.can_send());

        acks.drawn();
        assert!(acks.can_send());
    }

    #[test]
    fn extra_answers_do_not_go_below_zero() {
        let acks = Acks::default();
        acks.drawn();
        acks.drawn();

        acks.sent();
        acks.sent();
        assert!(!acks.can_send());
    }
}
