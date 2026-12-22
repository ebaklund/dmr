pub(super) const EVENT_QUEUE_SLOTS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    KeyDown {
        key: i32,
        localized_key: i32,
        typed_char: i32,
    },
    KeyUp {
        key: i32,
    },
    Mouse {
        buttons: i32,
        x: i32,
        y: i32,
    },
    Joystick {
        buttons: i32,
        x: i32,
        y: i32,
        strafe: i32,
        look: i32,
    },
    Quit,
}

pub type EventQueue = std::collections::VecDeque<Event>;

#[cfg(test)]
mod tests {
    use super::{Event, EventQueue};

    #[test]
    fn new_event_queue_is_empty() {
        let event_queue = EventQueue::new();

        assert!(event_queue.is_empty());
    }

    #[test]
    fn posted_events_are_delivered_in_order() {
        let mut event_queue = EventQueue::new();
        let first_event = Event::KeyUp {
            key: i32::from(b'a'),
        };
        let second_event = Event::Quit;

        event_queue.push_back(first_event);
        event_queue.push_back(second_event);

        assert_eq!(event_queue.pop_front(), Some(first_event));
        assert_eq!(event_queue.pop_front(), Some(second_event));
        assert_eq!(event_queue.pop_front(), None);
    }
}
