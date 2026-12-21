#![allow(non_upper_case_globals)]

use std::default::Default;
use std::ptr;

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
mod tests {
    use super::{D_PopEvent, D_PostEvent, Event};

    #[test]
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
}
