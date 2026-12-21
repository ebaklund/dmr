#![allow(non_upper_case_globals)]

use std::default::Default;
use std::ptr;

#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct Event {
    _data: [i32; 6],
}

static FRESH_EVENT: Event = Event { _data: [0; 6] };

static mut eventhead: usize = 0;
static mut eventtail: usize = 0;
static mut events: [Event; 64] = [FRESH_EVENT; 64];

#[no_mangle]
pub extern "C" fn D_PostEvent(ev: *const Event) {
    unsafe {
        events[eventhead] = *ev;
        eventhead = (eventhead + 1) % events.len();
    }
}

#[no_mangle]
pub extern "C" fn D_PopEvent() -> *const Event {
    unsafe {
        if eventtail == eventhead {
            return ptr::null();
        }

        let ev = &events[eventtail];
        eventtail = (eventtail + 1) % events.len();

        return ev;
    }
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::{D_PopEvent, D_PostEvent, Event};
    use serial_test::serial;

    #[test]
    #[serial(event_queue)]
    fn posted_events_are_delivered_in_order() {
        let first_event = Event::default();
        let mut second_event = Event::default();
        second_event._data[1] = 1;

        D_PostEvent(&first_event);
        D_PostEvent(&second_event);

        let event = D_PopEvent();
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event)._data }, first_event._data);

        let event = D_PopEvent();
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event)._data }, second_event._data);

        assert!(D_PopEvent().is_null());
    }

    #[test]
    #[serial(event_queue)]
    fn event_queue_at_capacity_hides_pending_events() {
        let event = Event::default();

        for _ in 0..64 {
            D_PostEvent(&event);
        }

        assert!(D_PopEvent().is_null());

        let mut next_event = Event::default();
        next_event._data[1] = 1;
        D_PostEvent(&next_event);

        let event = D_PopEvent();
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event)._data }, next_event._data);
        assert!(D_PopEvent().is_null());
    }
}
