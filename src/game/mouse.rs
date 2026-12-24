use std::ffi::c_int;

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
