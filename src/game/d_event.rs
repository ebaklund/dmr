#![allow(non_upper_case_globals)]

use std::mem::MaybeUninit;
use std::ptr;

const EVENT_QUEUE_SLOTS: usize = 64;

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
#[derive(Copy, Clone)]
pub struct Event {
    event_type: i32,
    data1: MaybeUninit<i32>,
    data2: MaybeUninit<i32>,
    data3: MaybeUninit<i32>,
    data4: MaybeUninit<i32>,
    data5: MaybeUninit<i32>,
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

    fn key_up(key: i32) -> Event {
        Event {
            event_type: EventType::KeyUp as i32,
            data1: MaybeUninit::new(key),
            data2: MaybeUninit::uninit(),
            data3: MaybeUninit::uninit(),
            data4: MaybeUninit::uninit(),
            data5: MaybeUninit::uninit(),
        }
    }

    #[test]
    #[serial(event_queue)]
    fn posted_events_are_delivered_in_order() {
        let first_key = i32::from(b'a');
        let second_key = i32::from(b'b');
        let first_event = key_up(first_key);
        let second_event = key_up(second_key);

        D_PostEvent(&first_event);
        D_PostEvent(&second_event);

        let event = D_PopEvent();
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event).event_type }, EventType::KeyUp as i32);
        assert_eq!(unsafe { (*event).data1.assume_init() }, first_key);

        let event = D_PopEvent();
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event).event_type }, EventType::KeyUp as i32);
        assert_eq!(unsafe { (*event).data1.assume_init() }, second_key);

        assert!(D_PopEvent().is_null());
    }

    #[test]
    #[serial(event_queue)]
    fn event_queue_at_capacity_hides_pending_events() {
        let event = key_up(i32::from(b'a'));

        for _ in 0..super::EVENT_QUEUE_SLOTS {
            D_PostEvent(&event);
        }

        assert!(D_PopEvent().is_null());

        let next_key = i32::from(b'b');
        let next_event = key_up(next_key);
        D_PostEvent(&next_event);

        let event = D_PopEvent();
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event).event_type }, EventType::KeyUp as i32);
        assert_eq!(unsafe { (*event).data1.assume_init() }, next_key);
        assert!(D_PopEvent().is_null());
    }

    #[test]
    #[serial(event_queue)]
    fn quit_event_without_payload_is_delivered() {
        let event = Event {
            event_type: EventType::Quit as i32,
            data1: MaybeUninit::uninit(),
            data2: MaybeUninit::uninit(),
            data3: MaybeUninit::uninit(),
            data4: MaybeUninit::uninit(),
            data5: MaybeUninit::uninit(),
        };

        D_PostEvent(&event);

        let queued_event = D_PopEvent();
        assert!(!queued_event.is_null());
        assert_eq!(
            unsafe { (*queued_event).event_type },
            EventType::Quit as i32
        );
        assert!(D_PopEvent().is_null());
    }
}
