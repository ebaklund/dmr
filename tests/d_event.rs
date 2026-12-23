use dmr::game::d_event::{
    process_queued_events, with_event_queue, write_c_event, CEvent, D_PostJoystickEvent,
    D_PostKeyUpEvent, D_PostQuitEvent, EventType,
};

use dmr::game::event::Event;
use serial_test::serial;
use std::ffi::c_int;

extern "C" {
    #[link_name = "D_InitQuitEvent"]
    fn init_quit_event(event: *mut CEvent);

    #[link_name = "D_InitKeyDownEvent"]
    fn init_key_down_event(event: *mut CEvent, key: c_int, localized_key: c_int, typed_char: c_int);

    #[link_name = "D_PostKeyDownEvent"]
    fn post_key_down_event(key: c_int, localized_key: c_int, typed_char: c_int);

    #[link_name = "D_InitKeyUpEvent"]
    fn init_key_up_event(event: *mut CEvent, key: c_int);

    #[link_name = "D_PostKeyUpEvent"]
    fn post_key_up_event(key: c_int);

    #[link_name = "D_PostMouseEvent"]
    fn post_mouse_event(buttons: c_int, x: c_int, y: c_int);

    static mut mousebfire: c_int;
    static mut mousebstrafe: c_int;

    static mut joybfire: c_int;
    static mut joybstrafe: c_int;

    #[link_name = "D_InitJoystickEvent"]
    fn init_joystick_event(
        event: *mut CEvent,
        buttons: c_int,
        x: c_int,
        y: c_int,
        strafe: c_int,
        look: c_int,
    );

}

#[test]
#[serial(event_queue)]
fn key_presses_are_delivered_with_key_and_characters() {
    let key = i32::from(b'y');
    let localized_key = i32::from(b'z');
    let typed_char = i32::from(b'Z');
    let expected = Event::KeyDown {
        key,
        localized_key,
        typed_char,
    };
    let mut output = CEvent::from(Event::KeyDown {
        key: i32::from(b'a'),
        localized_key: i32::from(b'b'),
        typed_char: i32::from(b'C'),
    });
    let mut delivered = Vec::new();

    let run = || unsafe {
        post_key_down_event(key, localized_key, typed_char);
        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
        });
    };
    with_event_queue(run).unwrap();

    assert_eq!(delivered, [expected]);
    assert_eq!(output.event_type(), Ok(EventType::KeyDown));

    let decoded = unsafe { output.try_to_rust() };
    assert_eq!(decoded, Ok(expected));
}

#[test]
#[serial(event_queue)]
fn key_releases_are_delivered_with_key() {
    let key = i32::from(b'z');
    let expected = Event::KeyUp { key };
    let mut output = CEvent::from(Event::KeyDown {
        key: i32::from(b'a'),
        localized_key: i32::from(b'b'),
        typed_char: i32::from(b'C'),
    });
    let mut delivered = Vec::new();

    let run = || unsafe {
        post_key_up_event(key);
        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
        });
    };
    with_event_queue(run).unwrap();

    assert_eq!(delivered, [expected]);
    assert_eq!(output.event_type(), Ok(EventType::KeyUp));

    let decoded = unsafe { output.try_to_rust() };
    assert_eq!(decoded, Ok(expected));
}

#[test]
fn quit_events_have_the_quit_type() {
    let mut event = CEvent::from(Event::KeyUp {
        key: i32::from(b'a'),
    });

    unsafe { init_quit_event(&mut event) };

    assert_eq!(event.event_type(), Ok(EventType::Quit));
}
#[test]
fn key_press_is_identified_as_key_down() {
    let mut event = CEvent::from(Event::Quit);

    unsafe {
        init_key_down_event(
            &mut event,
            i32::from(b'y'),
            i32::from(b'z'),
            i32::from(b'Z'),
        );
    }

    assert_eq!(event.event_type(), Ok(EventType::KeyDown));
}

#[test]
fn key_press_preserves_key_and_characters() {
    let key = i32::from(b'y');
    let localized_key = i32::from(b'z');
    let typed_char = i32::from(b'Z');
    let mut event = CEvent::from(Event::KeyDown {
        key: i32::from(b'a'),
        localized_key: i32::from(b'b'),
        typed_char: i32::from(b'C'),
    });

    let event = unsafe {
        init_key_down_event(&mut event, key, localized_key, typed_char);
        assert_eq!(event.event_type(), Ok(EventType::KeyDown));
        event.try_to_rust()
    };

    assert_eq!(
        event,
        Ok(Event::KeyDown {
            key,
            localized_key,
            typed_char,
        })
    );
}

#[test]
fn key_release_preserves_key() {
    let key = i32::from(b'y');
    let mut event = CEvent::from(Event::KeyDown {
        key: i32::from(b'a'),
        localized_key: i32::from(b'b'),
        typed_char: i32::from(b'C'),
    });

    let event = unsafe {
        init_key_up_event(&mut event, key);
        assert_eq!(event.event_type(), Ok(EventType::KeyUp));
        event.try_to_rust()
    };

    assert_eq!(event, Ok(Event::KeyUp { key }));
}

#[test]
fn joystick_event_preserves_buttons_and_axes() {
    unsafe {
        let buttons = 1_i32 << joybfire;
        let initial_buttons = 1_i32 << joybstrafe;
        assert_ne!(buttons, initial_buttons);

        let x = 12000;
        let y = -14000;
        let strafe = 16000;
        let look = -18000;
        let mut event = CEvent::from(Event::Joystick {
            buttons: initial_buttons,
            x: -x,
            y: -y,
            strafe: -strafe,
            look: -look,
        });

        init_quit_event(&mut event);
        assert_eq!(event.event_type(), Ok(EventType::Quit));

        init_joystick_event(&mut event, buttons, x, y, strafe, look);
        assert_eq!(event.event_type(), Ok(EventType::Joystick));

        let event = event.try_to_rust();
        assert_eq!(
            event,
            Ok(Event::Joystick {
                buttons,
                x,
                y,
                strafe,
                look,
            })
        );
    }
}

#[test]
fn key_release_is_written_for_c_dispatch() {
    let key = i32::from(b'y');
    let mut output = CEvent::from(Event::KeyDown {
        key: i32::from(b'a'),
        localized_key: i32::from(b'b'),
        typed_char: i32::from(b'C'),
    });

    let event = unsafe {
        write_c_event(Event::KeyUp { key }, &mut output);
        assert_eq!(output.event_type(), Ok(EventType::KeyUp));
        output.try_to_rust()
    };

    assert_eq!(event, Ok(Event::KeyUp { key }));
}

#[test]
#[serial(event_queue)]
fn quit_request_is_delivered() {
    let mut output = CEvent::from(Event::KeyUp {
        key: i32::from(b'a'),
    });
    let mut delivered = Vec::new();

    let run = || unsafe {
        D_PostQuitEvent();
        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
        });
    };
    with_event_queue(run).unwrap();

    assert_eq!(delivered, [Event::Quit]);
    assert_eq!(output.event_type(), Ok(EventType::Quit));
}

#[test]
#[serial(event_queue)]
fn joystick_input_is_delivered_with_buttons_and_axes() {
    let run = || unsafe {
        let buttons = 1_i32 << joybfire;
        let initial_buttons = 1_i32 << joybstrafe;
        assert_ne!(buttons, initial_buttons);

        let x = 12000;
        let y = -14000;
        let strafe = 16000;
        let look = -18000;
        let mut output = CEvent::from(Event::Joystick {
            buttons: initial_buttons,
            x: -x,
            y: -y,
            strafe: -strafe,
            look: -look,
        });

        init_quit_event(&mut output);
        let expected = Event::Joystick {
            buttons,
            x,
            y,
            strafe,
            look,
        };
        let mut delivered = Vec::new();

        D_PostJoystickEvent(buttons, x, y, strafe, look);
        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
        });

        assert_eq!(delivered, [expected]);
        assert_eq!(output.event_type(), Ok(EventType::Joystick));
        let decoded = output.try_to_rust();
        assert_eq!(decoded, Ok(expected));
    };
    with_event_queue(run).unwrap();
}

#[test]
#[serial(event_queue)]
fn mouse_input_is_delivered_with_buttons_and_movement() {
    let run = || unsafe {
        let buttons = 1_i32 << mousebfire;
        let initial_buttons = 1_i32 << mousebstrafe;
        assert_ne!(buttons, initial_buttons);

        let x = 12;
        let y = -4;
        let mut output = CEvent::from(Event::Mouse {
            buttons: initial_buttons,
            x: -x,
            y: -y,
        });

        init_quit_event(&mut output);
        let expected = Event::Mouse { buttons, x, y };
        let mut delivered = Vec::new();

        post_mouse_event(buttons, x, y);
        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
        });

        assert_eq!(delivered, [expected]);
        assert_eq!(output.event_type(), Ok(EventType::Mouse));
        let decoded = output.try_to_rust();
        assert_eq!(decoded, Ok(expected));
    };
    with_event_queue(run).unwrap();
}

#[test]
#[serial(event_queue)]
fn different_event_types_are_delivered_in_posting_order() {
    let key = i32::from(b'a');
    let mut output = CEvent::from(Event::Quit);
    let mut delivered = Vec::new();
    let mut output_types = Vec::new();

    let run = || unsafe {
        post_key_up_event(key);
        D_PostQuitEvent();

        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
            output_types.push(output.event_type());
        });
    };
    with_event_queue(run).unwrap();

    assert_eq!(delivered, [Event::KeyUp { key }, Event::Quit]);
    assert_eq!(output_types, [Ok(EventType::KeyUp), Ok(EventType::Quit)]);
}

#[test]
#[serial(event_queue)]
fn all_pending_events_are_delivered_after_a_large_burst() {
    let event_count = 100;
    let mut output = CEvent::from(Event::KeyUp {
        key: i32::from(b'a'),
    });
    let mut delivered = Vec::new();
    let mut remaining = Vec::new();

    let run = || unsafe {
        for _ in 0..event_count {
            D_PostQuitEvent();
        }

        process_queued_events(|event| {
            delivered.push(event);
            write_c_event(event, &mut output);
            assert_eq!(output.event_type(), Ok(EventType::Quit));
        });
        process_queued_events(|event| remaining.push(event));
    };
    with_event_queue(run).unwrap();

    assert_eq!(delivered, vec![Event::Quit; event_count]);
    assert!(remaining.is_empty());
}

#[test]
#[serial(event_queue)]
fn active_event_queue_prevents_a_second_session_on_another_thread() {
    let run = || {
        let second_session = std::thread::spawn(|| with_event_queue(|| ()));
        assert!(second_session.join().unwrap().is_err());
    };
    with_event_queue(run).unwrap();
}

#[test]
#[serial(event_queue)]
fn events_posted_during_processing_follow_pending_events() {
    let first_key = i32::from(b'a');
    let later_key = i32::from(b'b');
    let first = Event::KeyUp { key: first_key };
    let mut dispatched = Vec::new();

    let run = || {
        D_PostKeyUpEvent(first_key);
        D_PostQuitEvent();

        process_queued_events(|event| {
            dispatched.push(event);
            if event == first {
                D_PostKeyUpEvent(later_key);
            }
        });
    };
    with_event_queue(run).unwrap();

    assert_eq!(
        dispatched,
        [first, Event::Quit, Event::KeyUp { key: later_key },]
    );
}
