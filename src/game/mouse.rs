use std::ffi::{c_int, c_uint};

pub const DISABLED_MOUSE_SENSITIVITY: i32 = 0;

const SENSITIVITY_OFFSET: i32 = 5;
const SENSITIVITY_DIVISOR: i32 = 10;

pub fn scale_mouse_motion(motion: i32, sensitivity: i32) -> i32 {
    if sensitivity == DISABLED_MOUSE_SENSITIVITY {
        0
    } else {
        motion.wrapping_mul(sensitivity.wrapping_add(SENSITIVITY_OFFSET)) / SENSITIVITY_DIVISOR
    }
}

#[no_mangle]
pub extern "C" fn G_ScaleMouseMotion(motion: c_int, sensitivity: c_int) -> c_int {
    scale_mouse_motion(motion, sensitivity)
}

pub fn wheel_button_states(buttons: u32, wheel_y: i32, up_mask: u32, down_mask: u32) -> (u32, u32) {
    let wheel_button = if wheel_y > 0 { up_mask } else { down_mask };
    let pressed = buttons | wheel_button;
    (pressed, pressed & !wheel_button)
}

#[no_mangle]
pub extern "C" fn I_PostMouseWheelEvents(
    buttons: c_uint,
    wheel_y: c_int,
    up_mask: c_uint,
    down_mask: c_uint,
) -> c_uint {
    let (pressed, released) = wheel_button_states(buttons, wheel_y, up_mask, down_mask);
    crate::game::d_event::D_PostMouseEvent(pressed as c_int, 0, 0);
    crate::game::d_event::D_PostMouseEvent(released as c_int, 0, 0);
    released
}

pub fn update_mouse_button_state(buttons: u32, button: u32, pressed: bool) -> Option<u32> {
    let mask = 1_u32.checked_shl(button)?;
    Some(if pressed {
        buttons | mask
    } else {
        buttons & !mask
    })
}

#[no_mangle]
pub extern "C" fn I_PostMouseButtonEvent(buttons: c_uint, button: c_uint, on: c_int) -> c_uint {
    match update_mouse_button_state(buttons, button, on != c_int::from(false)) {
        Some(buttons) => {
            crate::game::d_event::D_PostMouseEvent(buttons as c_int, 0, 0);
            buttons
        }
        None => buttons,
    }
}

pub fn accelerate_mouse(motion: i32, threshold: i32, factor: f32) -> i32 {
    let excess = i64::from(motion).abs() - i64::from(threshold);
    if excess <= 0 {
        return motion;
    }

    let accelerated = (excess as f32 * factor + threshold as f32) as i32;
    if motion < 0 {
        accelerated.saturating_neg()
    } else {
        accelerated
    }
}

#[no_mangle]
pub extern "C" fn I_AccelerateMouse(motion: c_int, threshold: c_int, factor: f32) -> c_int {
    accelerate_mouse(motion, threshold, factor)
}
