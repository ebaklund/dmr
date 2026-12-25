use dmr::game::d_event::{process_queued_events, with_event_queue};
use dmr::game::event::Event;
use dmr::game::mouse::I_PostMouseMotionEvent;
use serial_test::serial;
use std::ffi::c_int;

extern "C" {
    static mut mousebfire: c_int;
}

fn fire_button_mask() -> u32 {
    let button = unsafe { mousebfire };
    1_u32 << button
}

fn events_after(post: impl FnOnce()) -> Vec<Event> {
    let mut events = Vec::new();
    with_event_queue(|| {
        post();
        process_queued_events(|event| events.push(event));
    })
    .unwrap();
    events
}

#[test]
#[serial(event_queue)]
fn zero_raw_motion_posts_no_event() {
    let buttons = fire_button_mask();

    let events = events_after(|| {
        I_PostMouseMotionEvent(buttons, 0, 0, -2, 1.0, -2, 1.0);
    });

    assert!(events.is_empty());
}

#[test]
#[serial(event_queue)]
fn motion_event_preserves_buttons_and_uses_each_axis_setting() {
    let buttons = fire_button_mask();

    let events = events_after(|| {
        I_PostMouseMotionEvent(buttons, 9, -3, 6, 1.5, 1, 2.0);
    });

    assert_eq!(
        events,
        [Event::Mouse {
            buttons: buttons as i32,
            x: 10,
            y: 5,
        }]
    );
}

#[test]
#[serial(event_queue)]
fn nonzero_raw_motion_posts_even_when_acceleration_produces_zero() {
    let buttons = fire_button_mask();

    let events = events_after(|| {
        I_PostMouseMotionEvent(buttons, 1, 0, 0, 0.0, 0, 1.0);
    });

    assert_eq!(
        events,
        [Event::Mouse {
            buttons: buttons as i32,
            x: 0,
            y: 0,
        }]
    );
}

#[test]
#[serial(event_queue)]
fn reversing_minimum_y_motion_saturates() {
    let buttons = fire_button_mask();

    let events = events_after(|| {
        I_PostMouseMotionEvent(buttons, 0, 1, 0, 1.0, 0, f32::NEG_INFINITY);
    });

    assert_eq!(
        events,
        [Event::Mouse {
            buttons: buttons as i32,
            x: 0,
            y: i32::MAX,
        }]
    );
}
