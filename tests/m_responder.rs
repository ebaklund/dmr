use dmr::game::d_event::CEvent;
use dmr::game::event::Event;
use serial_test::serial;
use std::ffi::c_int;

extern "C" {
    #[link_name = "D_InitKeyDownEvent"]
    fn init_key_down_event(event: *mut CEvent, key: c_int, localized_key: c_int, typed_char: c_int);

    #[link_name = "D_InitKeyUpEvent"]
    fn init_key_up_event(event: *mut CEvent, key: c_int);

    #[link_name = "M_Responder"]
    fn menu_respond(event: *mut CEvent) -> c_int;

    #[link_name = "M_StartControlPanel"]
    fn start_control_panel();

    static mut key_menu_back: c_int;
}

#[test]
#[serial(menu)]
fn key_release_is_not_consumed_by_menu() {
    let key = i32::from(b'a');
    let mut event = CEvent::from(Event::KeyUp { key });

    let response = unsafe {
        init_key_up_event(&mut event, key);
        menu_respond(&mut event)
    };

    assert_eq!(response, c_int::from(false));
}

#[test]
#[serial(menu)]
fn back_key_is_consumed_when_menu_is_open() {
    let response = unsafe {
        let key = key_menu_back;
        let mut event = CEvent::from(Event::KeyDown {
            key,
            localized_key: key,
            typed_char: key,
        });
        init_key_down_event(&mut event, key, key, key);

        start_control_panel();
        menu_respond(&mut event)
    };

    assert_eq!(response, c_int::from(true));
}
