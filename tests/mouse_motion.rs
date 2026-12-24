use dmr::game::mouse::{scale_mouse_motion, DISABLED_MOUSE_SENSITIVITY};

#[test]
fn disabled_sensitivity_produces_no_motion() {
    assert_eq!(scale_mouse_motion(12, DISABLED_MOUSE_SENSITIVITY), 0);
}

#[test]
fn mouse_motion_increases_with_sensitivity() {
    assert_eq!(scale_mouse_motion(12, 5), 12);
    assert_eq!(scale_mouse_motion(12, 15), 24);
}

#[test]
fn negative_mouse_motion_rounds_toward_zero() {
    assert_eq!(scale_mouse_motion(-7, 6), -7);
}

#[test]
fn negative_sensitivity_can_reverse_mouse_motion() {
    assert_eq!(scale_mouse_motion(12, -15), -12);
}
