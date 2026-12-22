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

pub struct EventQueue<T> {
    slots: [Option<T>; EVENT_QUEUE_SLOTS],
    head: usize,
    tail: usize,
}

impl<T> EventQueue<T> {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            head: 0,
            tail: 0,
        }
    }

    pub fn push(&mut self, event: T) {
        self.slots[self.head] = Some(event);
        self.head = (self.head + 1) % EVENT_QUEUE_SLOTS;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let event = self.slots[self.tail].take();
        self.tail = (self.tail + 1) % EVENT_QUEUE_SLOTS;
        event
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }
}

#[cfg(test)]
mod tests {
    use super::{EventQueue, EVENT_QUEUE_SLOTS};

    #[test]
    fn new_event_queue_is_empty() {
        let event_queue: EventQueue<i32> = EventQueue::new();

        assert!(event_queue.is_empty());
    }
    #[test]
    fn event_queue_with_one_event_is_not_empty() {
        let mut event_queue: EventQueue<i32> = EventQueue::new();

        event_queue.push(1);

        assert!(!event_queue.is_empty());
    }

    #[test]
    fn empty_queue_has_no_event_to_deliver() {
        let mut event_queue: EventQueue<i32> = EventQueue::new();

        assert_eq!(event_queue.pop(), None);
    }

    #[test]
    fn posted_events_are_delivered_in_order() {
        let mut event_queue: EventQueue<i32> = EventQueue::new();
        event_queue.push(1);
        event_queue.push(2);

        assert_eq!(event_queue.pop(), Some(1));
        assert_eq!(event_queue.pop(), Some(2));
        assert_eq!(event_queue.pop(), None);
    }

    #[test]
    fn legacy_overflow_hides_pending_events() {
        let mut event_queue: EventQueue<i32> = EventQueue::new();
        for event in 0..EVENT_QUEUE_SLOTS {
            event_queue.push(1);
        }

        assert_eq!(event_queue.pop(), None);

        event_queue.push(2);
        assert_eq!(event_queue.pop(), Some(2));
        assert_eq!(event_queue.pop(), None);
    }

    #[test]
    fn event_queue_with_65_unconsumed_events_is_not_empty() {
        let mut event_queue: EventQueue<i32> = EventQueue::new();

        for event in 0..65 {
            event_queue.push(event);
        }

        assert!(!event_queue.is_empty());
    }
}
