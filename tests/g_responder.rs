use dmr::game::d_event::{write_c_event, CEvent};
use dmr::game::event::Event;
use serial_test::serial;
use std::ffi::c_int;

extern "C" {
    #[link_name = "G_Responder"]
    fn game_respond(event: *mut CEvent) -> c_int;

    static mut mousebfire: c_int;
}

#[test]
#[serial(game)]
fn key_release_is_not_consumed_by_game() {
    let event = Event::KeyUp {
        key: i32::from(b'a'),
    };
    let mut c_event = CEvent::from(event);

    let response = unsafe {
        write_c_event(event, &mut c_event);
        game_respond(&mut c_event)
    };

    assert_eq!(response, c_int::from(false));
}

#[test]
#[serial(game)]
fn mouse_input_is_consumed_by_game() {
    let response = unsafe {
        let event = Event::Mouse {
            buttons: 1_i32 << mousebfire,
            x: 10,
            y: -10,
        };
        let mut c_event = CEvent::from(event);

        write_c_event(event, &mut c_event);
        game_respond(&mut c_event)
    };

    assert_eq!(response, c_int::from(true));
}
