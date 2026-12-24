use dmr::game::d_event::{process_queued_events, with_event_queue};
use dmr::game::event::Event;
use dmr::game::mouse::I_PostMouseWheelEvents;
use std::ffi::c_int;

extern "C" {
    static mut mousebfire: c_int;
    static mut mousebnextweapon: c_int;
    static mut mousebprevweapon: c_int;
}

#[test]
fn wheel_posts_a_press_then_release_for_the_selected_direction() {
    // The test process starts with the C control defaults.
    let (held, up, down) = unsafe {
        (
            1_u32 << mousebfire,
            1_u32 << mousebnextweapon,
            1_u32 << mousebprevweapon,
        )
    };
    assert_ne!(held, up);
    assert_ne!(held, down);
    assert_ne!(up, down);

    let cases = [
        (held, 1, held | up, held),
        (held, -1, held | down, held),
        (held, 0, held | down, held),
        (held | up, 1, held | up, held),
    ];

    with_event_queue(|| {
        for (initial, wheel_y, pressed, released) in cases {
            let result = I_PostMouseWheelEvents(initial, wheel_y, up, down);
            let mut events = Vec::new();
            process_queued_events(|event| events.push(event));

            let mouse_event = |buttons| Event::Mouse {
                buttons: buttons as i32,
                x: 0,
                y: 0,
            };
            assert_eq!(result, released);
            assert_eq!(events, [mouse_event(pressed), mouse_event(released)]);
        }
    })
    .unwrap();
}
