use dmr::game::d_event::{write_c_event, CEvent};
use dmr::game::event::Event;
use dmr::game::mouse::DISABLED_MOUSE_SENSITIVITY;
use serial_test::serial;
use std::ffi::c_int;

extern "C" {
    #[link_name = "G_Responder"]
    fn game_respond(event: *mut CEvent) -> c_int;

    static mut mousebfire: c_int;

    #[link_name = "mouseSensitivity"]
    static mut mouse_sensitivity: c_int;
    #[link_name = "mouseSensitivity_x2"]
    static mut mouse_sensitivity_x2: c_int;
    #[link_name = "mouseSensitivity_y"]
    static mut mouse_sensitivity_y: c_int;

    static mut mousex: c_int;
    static mut mousex2: c_int;
    static mut mousey: c_int;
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
fn mouse_input_scales_each_axis_and_is_consumed_by_game() {
    let x = 10;
    let y = -10;

    let (response, actual_x, actual_x2, actual_y) = unsafe {
        let previous_sensitivities = (mouse_sensitivity, mouse_sensitivity_x2, mouse_sensitivity_y);
        let previous_motion = (mousex, mousex2, mousey);

        mouse_sensitivity = 5;
        mouse_sensitivity_x2 = 15;
        mouse_sensitivity_y = DISABLED_MOUSE_SENSITIVITY;
        mousex = 0;
        mousex2 = 0;
        mousey = y;

        let event = Event::Mouse {
            buttons: 1_i32 << mousebfire,
            x,
            y,
        };
        let mut c_event = CEvent::from(event);

        write_c_event(event, &mut c_event);
        let response = game_respond(&mut c_event);
        let actual_motion = (mousex, mousex2, mousey);

        (mouse_sensitivity, mouse_sensitivity_x2, mouse_sensitivity_y) = previous_sensitivities;
        (mousex, mousex2, mousey) = previous_motion;

        (response, actual_motion.0, actual_motion.1, actual_motion.2)
    };

    assert_eq!(response, c_int::from(true));
    assert_eq!(actual_x, 10);
    assert_eq!(actual_x2, 20);
    assert_eq!(actual_y, 0);
}
