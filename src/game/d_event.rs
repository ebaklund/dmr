#![allow(non_upper_case_globals)]
use crate::game::event::Event;
use std::ffi::c_int;
use std::mem::MaybeUninit;

use std::ptr;
extern "C" {
    #[link_name = "D_InitKeyDownEvent"]
    fn init_key_down_event(event: *mut CEvent, key: c_int, localized_key: c_int, typed_char: c_int);

    #[link_name = "D_InitKeyUpEvent"]
    fn init_key_up_event(event: *mut CEvent, key: c_int);

    #[link_name = "D_InitMouseEvent"]
    fn init_mouse_event(event: *mut CEvent, buttons: c_int, x: c_int, y: c_int);

    #[link_name = "D_InitJoystickEvent"]
    fn init_joystick_event(
        event: *mut CEvent,
        buttons: c_int,
        x: c_int,
        y: c_int,
        strafe: c_int,
        look: c_int,
    );

    #[link_name = "D_InitQuitEvent"]
    fn init_quit_event(event: *mut CEvent);
}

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
pub struct CEvent {
    event_type: c_int,
    data1: MaybeUninit<c_int>,
    data2: MaybeUninit<c_int>,
    data3: MaybeUninit<c_int>,
    data4: MaybeUninit<c_int>,
    data5: MaybeUninit<c_int>,
}

impl CEvent {
    pub fn event_type(&self) -> Result<EventType, i32> {
        EventType::try_from(self.event_type)
    }

    /// Converts the C-facing representation to an idiomatic Rust event.
    ///
    /// # Safety
    ///
    /// For a key-down or mouse event, `data1` through `data3` must be
    /// initialized. For a key-up event, `data1` must be initialized. For a
    /// joystick event, all five payload fields must be initialized.
    pub unsafe fn try_to_rust(&self) -> Result<Event, i32> {
        let event_type = self.event_type()?;

        // The caller guarantees initialization of the fields used here.
        let event = unsafe {
            match event_type {
                EventType::KeyDown => Event::KeyDown {
                    key: self.data1.assume_init(),
                    localized_key: self.data2.assume_init(),
                    typed_char: self.data3.assume_init(),
                },
                EventType::KeyUp => Event::KeyUp {
                    key: self.data1.assume_init(),
                },
                EventType::Mouse => Event::Mouse {
                    buttons: self.data1.assume_init(),
                    x: self.data2.assume_init(),
                    y: self.data3.assume_init(),
                },
                EventType::Joystick => Event::Joystick {
                    buttons: self.data1.assume_init(),
                    x: self.data2.assume_init(),
                    y: self.data3.assume_init(),
                    strafe: self.data4.assume_init(),
                    look: self.data5.assume_init(),
                },
                EventType::Quit => Event::Quit,
            }
        };

        Ok(event)
    }
}

impl From<Event> for CEvent {
    fn from(event: Event) -> CEvent {
        let mut data1 = MaybeUninit::uninit();
        let mut data2 = MaybeUninit::uninit();
        let mut data3 = MaybeUninit::uninit();
        let mut data4 = MaybeUninit::uninit();
        let mut data5 = MaybeUninit::uninit();

        let event_type = match event {
            Event::KeyDown {
                key,
                localized_key,
                typed_char,
            } => {
                data1.write(key);
                data2.write(localized_key);
                data3.write(typed_char);
                EventType::KeyDown
            }
            Event::KeyUp { key } => {
                data1.write(key);
                EventType::KeyUp
            }
            Event::Mouse { buttons, x, y } => {
                data1.write(buttons);
                data2.write(x);
                data3.write(y);
                EventType::Mouse
            }
            Event::Joystick {
                buttons,
                x,
                y,
                strafe,
                look,
            } => {
                data1.write(buttons);
                data2.write(x);
                data3.write(y);
                data4.write(strafe);
                data5.write(look);
                EventType::Joystick
            }
            Event::Quit => EventType::Quit,
        };

        CEvent {
            event_type: event_type as i32,
            data1,
            data2,
            data3,
            data4,
            data5,
        }
    }
}

/// Writes a Rust event using the C event initializers.
///
/// # Safety
///
/// `output` must point to writable, properly aligned storage for a `CEvent`.
pub unsafe fn write_c_event(event: Event, output: *mut CEvent) {
    match event {
        Event::KeyDown {
            key,
            localized_key,
            typed_char,
        } => init_key_down_event(output, key, localized_key, typed_char),
        Event::KeyUp { key } => init_key_up_event(output, key),
        Event::Mouse { buttons, x, y } => init_mouse_event(output, buttons, x, y),
        Event::Joystick {
            buttons,
            x,
            y,
            strafe,
            look,
        } => init_joystick_event(output, buttons, x, y, strafe, look),
        Event::Quit => init_quit_event(output),
    }
}

static mut eventhead: usize = 0;
static mut eventtail: usize = 0;
static mut events: [MaybeUninit<CEvent>; EVENT_QUEUE_SLOTS] =
    [MaybeUninit::uninit(); EVENT_QUEUE_SLOTS];

#[no_mangle]
pub extern "C" fn D_PostEvent(ev: *const CEvent) {
    unsafe {
        let destination = ptr::addr_of_mut!(events).cast::<CEvent>().add(eventhead);
        ptr::copy(ev, destination, 1);
        eventhead = (eventhead + 1) % EVENT_QUEUE_SLOTS;
    }
}

/// Posts a key-down event.
///
/// # Safety
///
/// Access to the event queue must not overlap with another queue operation.
#[no_mangle]
pub unsafe extern "C" fn D_PostKeyDownEvent(key: c_int, localized_key: c_int, typed_char: c_int) {
    let event = Event::KeyDown {
        key,
        localized_key,
        typed_char,
    };
    let mut c_event = MaybeUninit::<CEvent>::uninit();

    unsafe {
        write_c_event(event, c_event.as_mut_ptr());
        D_PostEvent(c_event.as_ptr());
    }
}

/// Posts a key-up event.
///
/// # Safety
///
/// Access to the event queue must not overlap with another queue operation.
#[no_mangle]
pub unsafe extern "C" fn D_PostKeyUpEvent(key: c_int) {
    let event = Event::KeyUp { key };
    let mut c_event = MaybeUninit::<CEvent>::uninit();

    unsafe {
        write_c_event(event, c_event.as_mut_ptr());
        D_PostEvent(c_event.as_ptr());
    }
}

/// Posts a mouse event.
///
/// # Safety
///
/// Access to the event queue must not overlap with another queue operation.
#[no_mangle]
pub unsafe extern "C" fn D_PostMouseEvent(buttons: c_int, x: c_int, y: c_int) {
    let event = Event::Mouse { buttons, x, y };
    let mut c_event = MaybeUninit::<CEvent>::uninit();

    unsafe {
        write_c_event(event, c_event.as_mut_ptr());
        D_PostEvent(c_event.as_ptr());
    }
}

/// Posts a quit event.
///
/// # Safety
///
/// Access to the event queue must not overlap with another queue operation.
#[no_mangle]
pub unsafe extern "C" fn D_PostQuitEvent() {
    let event = Event::Quit;
    let mut c_event = CEvent::from(event);

    unsafe {
        write_c_event(event, &mut c_event);
        D_PostEvent(&c_event);
    }
}

/// Posts a joystick event.
///
/// # Safety
///
/// Access to the event queue must not overlap with another queue operation.
#[no_mangle]
pub unsafe extern "C" fn D_PostJoystickEvent(
    buttons: c_int,
    x: c_int,
    y: c_int,
    strafe: c_int,
    look: c_int,
) {
    let event = Event::Joystick {
        buttons,
        x,
        y,
        strafe,
        look,
    };
    let mut c_event = CEvent::from(event);

    unsafe {
        write_c_event(event, &mut c_event);
        D_PostEvent(&c_event);
    }
}

/// Copies the next event into caller-provided storage.
///
/// # Safety
///
/// `event` must point to writable, properly aligned storage for a `CEvent`.
/// Access to the event queue must not overlap with another queue operation.
#[no_mangle]
pub unsafe extern "C" fn D_PopEvent(event: *mut CEvent) -> *mut CEvent {
    unsafe {
        if eventtail == eventhead {
            return ptr::null_mut();
        }

        let source = ptr::addr_of_mut!(events).cast::<CEvent>().add(eventtail);
        ptr::copy(source, event, 1);
        eventtail = (eventtail + 1) % EVENT_QUEUE_SLOTS;
        event
    }
}

#[cfg(test)]
mod tests {
    use super::{CEvent, D_PopEvent, D_PostEvent, Event, EventType};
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

    fn key_up(key: i32) -> CEvent {
        CEvent {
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
        let mut output = MaybeUninit::<CEvent>::uninit();

        D_PostEvent(&first_event);
        D_PostEvent(&second_event);

        let event = unsafe { D_PopEvent(output.as_mut_ptr()) };
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event).event_type }, EventType::KeyUp as i32);
        assert_eq!(unsafe { (*event).data1.assume_init() }, first_key);

        let event = unsafe { D_PopEvent(output.as_mut_ptr()) };
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event).event_type }, EventType::KeyUp as i32);
        assert_eq!(unsafe { (*event).data1.assume_init() }, second_key);

        assert!(unsafe { D_PopEvent(output.as_mut_ptr()) }.is_null());
    }

    #[test]
    #[serial(event_queue)]
    fn event_queue_at_capacity_hides_pending_events() {
        let event = key_up(i32::from(b'a'));
        let mut output = MaybeUninit::<CEvent>::uninit();

        for _ in 0..super::EVENT_QUEUE_SLOTS {
            D_PostEvent(&event);
        }

        assert!(unsafe { D_PopEvent(output.as_mut_ptr()) }.is_null());

        let next_key = i32::from(b'b');
        let next_event = key_up(next_key);
        D_PostEvent(&next_event);

        let event = unsafe { D_PopEvent(output.as_mut_ptr()) };
        assert!(!event.is_null());
        assert_eq!(unsafe { (*event).event_type }, EventType::KeyUp as i32);
        assert_eq!(unsafe { (*event).data1.assume_init() }, next_key);
        assert!(unsafe { D_PopEvent(output.as_mut_ptr()) }.is_null());
    }

    #[test]
    #[serial(event_queue)]
    fn delivered_event_remains_available_after_subsequent_posts() {
        let key = i32::from(b'a');
        let event = key_up(key);
        let next_event = key_up(i32::from(b'b'));
        let mut output = MaybeUninit::<CEvent>::uninit();

        D_PostEvent(&event);
        let delivered = unsafe { D_PopEvent(output.as_mut_ptr()) };
        assert_eq!(delivered, output.as_mut_ptr());

        for _ in 0..super::EVENT_QUEUE_SLOTS {
            D_PostEvent(&next_event);
        }

        assert!(unsafe { D_PopEvent(output.as_mut_ptr()) }.is_null());
        assert_eq!(unsafe { (*delivered).data1.assume_init() }, key);
    }

    fn event_with_type(event_type: i32) -> CEvent {
        CEvent {
            event_type,
            data1: MaybeUninit::uninit(),
            data2: MaybeUninit::uninit(),
            data3: MaybeUninit::uninit(),
            data4: MaybeUninit::uninit(),
            data5: MaybeUninit::uninit(),
        }
    }

    #[test]
    fn key_press_preserves_key_and_characters() {
        let key = i32::from(b'a');
        let localized_key = i32::from(b'q');
        let typed_char = i32::from(b'Q');
        let event = CEvent {
            data1: MaybeUninit::new(key),
            data2: MaybeUninit::new(localized_key),
            data3: MaybeUninit::new(typed_char),
            ..event_with_type(EventType::KeyDown as i32)
        };

        assert_eq!(
            unsafe { event.try_to_rust() },
            Ok(Event::KeyDown {
                key,
                localized_key,
                typed_char,
            })
        );
    }

    #[test]
    fn key_release_preserves_key() {
        let key = i32::from(b'a');
        let event = key_up(key);

        assert_eq!(unsafe { event.try_to_rust() }, Ok(Event::KeyUp { key }));
    }

    #[test]
    fn mouse_input_preserves_buttons_and_movement() {
        let buttons = i32::MAX;
        let x = 12;
        let y = -4;
        let event = CEvent {
            data1: MaybeUninit::new(buttons),
            data2: MaybeUninit::new(x),
            data3: MaybeUninit::new(y),
            ..event_with_type(EventType::Mouse as i32)
        };

        assert_eq!(
            unsafe { event.try_to_rust() },
            Ok(Event::Mouse { buttons, x, y })
        );
    }

    #[test]
    fn joystick_input_preserves_buttons_and_axes() {
        let buttons = i32::MAX;
        let x = 12;
        let y = -4;
        let strafe = 7;
        let look = -3;
        let event = CEvent {
            data1: MaybeUninit::new(buttons),
            data2: MaybeUninit::new(x),
            data3: MaybeUninit::new(y),
            data4: MaybeUninit::new(strafe),
            data5: MaybeUninit::new(look),
            ..event_with_type(EventType::Joystick as i32)
        };

        assert_eq!(
            unsafe { event.try_to_rust() },
            Ok(Event::Joystick {
                buttons,
                x,
                y,
                strafe,
                look,
            })
        );
    }

    #[test]
    fn quit_input_requires_no_payload() {
        let event = event_with_type(EventType::Quit as i32);

        assert_eq!(unsafe { event.try_to_rust() }, Ok(Event::Quit));
    }

    #[test]
    fn unknown_event_type_is_rejected_without_reading_payload() {
        let event = event_with_type(i32::MIN);

        assert_eq!(unsafe { event.try_to_rust() }, Err(i32::MIN));
    }

    #[test]
    fn c_events_preserve_input_and_quit_requests() {
        let events = [
            (
                Event::KeyDown {
                    key: i32::from(b'a'),
                    localized_key: i32::from(b'q'),
                    typed_char: i32::from(b'Q'),
                },
                EventType::KeyDown,
            ),
            (
                Event::KeyUp {
                    key: i32::from(b'a'),
                },
                EventType::KeyUp,
            ),
            (
                Event::Mouse {
                    buttons: i32::MAX,
                    x: 12,
                    y: -4,
                },
                EventType::Mouse,
            ),
            (
                Event::Joystick {
                    buttons: i32::MAX,
                    x: 12,
                    y: -4,
                    strafe: 7,
                    look: -3,
                },
                EventType::Joystick,
            ),
            (Event::Quit, EventType::Quit),
        ];

        for (event, event_type) in events {
            let c_event = CEvent::from(event);

            assert_eq!(c_event.event_type, event_type as i32);
            // The conversion initializes every field required by try_to_rust.
            assert_eq!(unsafe { c_event.try_to_rust() }, Ok(event));
        }
    }
}
