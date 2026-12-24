use dmr::game::d_event::{with_event_queue, D_PostKeyDownEvent, D_ProcessEvents};
use dmr::game::dispatch::dispatch_event;
use dmr::game::event::Event;
use serial_test::serial;
use std::ffi::{c_int, c_short};

extern "C" {
    #[link_name = "M_StartControlPanel"]
    fn start_control_panel();

    #[link_name = "itemOn"]
    static mut item_on: c_short;

    static mut key_menu_down: c_int;
    static mut storedemo: c_int;
}

#[test]
fn gameplay_receives_menu_changes_when_menu_declines_event() {
    let mut event = Event::KeyUp {
        key: i32::from(b'a'),
    };
    let updated_event = Event::KeyUp {
        key: i32::from(b'b'),
    };
    let mut game_called = false;

    dispatch_event(
        &mut event,
        |event| {
            *event = updated_event;
            false
        },
        |event| {
            game_called = true;
            assert_eq!(*event, updated_event);
        },
    );

    assert!(game_called);
}

#[test]
fn gameplay_is_not_called_when_menu_consumes_event() {
    let mut event = Event::KeyUp {
        key: i32::from(b'a'),
    };
    let mut menu_called = false;
    let mut game_called = false;

    dispatch_event(
        &mut event,
        |_| {
            menu_called = true;
            true
        },
        |_| game_called = true,
    );

    assert!(menu_called);
    assert!(!game_called);
}

#[test]
#[serial(event_dispatch)]
fn storedemo_defers_menu_input_until_storage_finishes() {
    let run = || unsafe {
        start_control_panel();
        let previous_item = item_on;
        let key = key_menu_down;
        let previous_storedemo = storedemo;

        storedemo = c_int::from(true);
        D_PostKeyDownEvent(key, key, key);
        D_ProcessEvents();
        let input_was_deferred = item_on == previous_item;

        storedemo = c_int::from(false);
        D_ProcessEvents();
        let input_was_dispatched = item_on != previous_item;

        storedemo = previous_storedemo;
        (input_was_deferred, input_was_dispatched)
    };

    let (input_was_deferred, input_was_dispatched) = with_event_queue(run).unwrap();
    assert!(input_was_deferred);
    assert!(input_was_dispatched);
}
