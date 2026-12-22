#![allow(non_upper_case_globals)]

use crate::game::event::EVENT_QUEUE_SLOTS;
use std::default::Default;
use std::mem::MaybeUninit;
use std::ptr;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, num_derive::FromPrimitive)]
pub enum EventType {
    KeyDown,
    KeyUp,
    Mouse,
    Joystick,
    Quit,
}

impl TryFrom<i32> for EventType {
    type Error = i32;

    fn try_from(raw_event_type: i32) -> Result<EventType, i32> {
        <EventType as num_traits::FromPrimitive>::from_i32(raw_event_type).ok_or(raw_event_type)
    }
}

#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct Event {
    _data: [i32; 6],
}

static mut eventhead: usize = 0;
static mut eventtail: usize = 0;
static mut events: [MaybeUninit<Event>; EVENT_QUEUE_SLOTS] =
    [MaybeUninit::uninit(); EVENT_QUEUE_SLOTS];

#[no_mangle]
pub extern "C" fn D_PostEvent(ev: *const Event) {
    unsafe {
        let destination = ptr::addr_of_mut!(events).cast::<Event>().add(eventhead);
        ptr::copy(ev, destination, 1);
        eventhead = (eventhead + 1) % EVENT_QUEUE_SLOTS;
    }
}

#[no_mangle]
pub extern "C" fn D_PopEvent() -> *const Event {
    unsafe {
        if eventtail == eventhead {
            return ptr::null();
        }

        let ev = ptr::addr_of_mut!(events).cast::<Event>().add(eventtail);
        eventtail = (eventtail + 1) % EVENT_QUEUE_SLOTS;

        ev
    }
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::{D_PopEvent, D_PostEvent, Event, EventType};
    use serial_test::serial;
    use std::mem::MaybeUninit;
    use std::ptr;

    #[test]
    fn event_types_are_identified() {
        for event_type in [
            EventType::KeyDown,
            EventType::KeyUp,
            EventType::Mouse,
            EventType::Joystick,
            EventType::Quit,
        ] {
            assert_eq!(EventType::try_from(event_type as i32), Ok(event_type));
        }
    }

    #[test]
    fn unknown_event_types_are_rejected() {
        for raw_event_type in [i32::MIN, i32::MAX] {
            assert_eq!(EventType::try_from(raw_event_type), Err(raw_event_type));
        }
    }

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

        for _ in 0..super::EVENT_QUEUE_SLOTS {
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

    #[test]
    #[serial(event_queue)]
    fn quit_event_without_payload_is_delivered() {
        let mut event = MaybeUninit::<Event>::uninit();
        let event_type = EventType::Quit as i32;

        unsafe {
            ptr::addr_of_mut!((*event.as_mut_ptr())._data)
                .cast::<i32>()
                .write(event_type);
        }

        D_PostEvent(event.as_ptr());

        let queued_event = D_PopEvent();
        assert!(!queued_event.is_null());
        assert_eq!(unsafe { queued_event.cast::<i32>().read() }, event_type);
        assert!(D_PopEvent().is_null());
    }
}
