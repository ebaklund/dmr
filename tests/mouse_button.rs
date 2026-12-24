use dmr::game::d_event::{process_queued_events, with_event_queue};
use dmr::game::event::Event;
use dmr::game::mouse::{update_mouse_button_state, I_PostMouseButtonEvent};
use std::ffi::c_int;

extern "C" {
    static mut mousebfire: c_int;
    static mut mousebstrafe: c_int;
}

#[test]
fn button_events_preserve_other_buttons_on_press_and_release() {
    // This test process starts with the C control defaults.
    let (button, held_button) = unsafe { (mousebfire as u32, mousebstrafe as u32) };
    assert_ne!(button, held_button);

    let held = 1_u32 << held_button;
    let pressed = held | (1_u32 << button);

    with_event_queue(|| {
        let first = I_PostMouseButtonEvent(held, button, c_int::MIN);
        let repeated = I_PostMouseButtonEvent(first, button, c_int::from(true));
        let released = I_PostMouseButtonEvent(repeated, button, c_int::from(false));

        let mut events = Vec::new();
        process_queued_events(|event| events.push(event));

        let mouse_event = |buttons| Event::Mouse {
            buttons: buttons as i32,
            x: 0,
            y: 0,
        };
        assert_eq!(released, held);
        assert_eq!(
            events,
            [
                mouse_event(pressed),
                mouse_event(pressed),
                mouse_event(held)
            ]
        );
    })
    .unwrap();
}

#[test]
fn out_of_range_button_has_no_updated_state() {
    assert_eq!(update_mouse_button_state(u32::MAX, u32::BITS, true), None);
}
