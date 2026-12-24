use dmr::game::keyboard::{localized_key, I_LocalizedKey};
use std::ffi::c_int;

#[test]
fn vanilla_mapping_uses_the_physical_key() {
    let key = i32::from(b'y');
    let layout_key = i32::from(b'z');

    assert_eq!(localized_key(key, layout_key, true), key);
}

#[test]
fn native_mapping_uses_the_ascii_layout_key() {
    let key = i32::from(b'y');
    let layout_key = i32::from(b'z');

    assert_eq!(localized_key(key, layout_key, false), layout_key);
}

#[test]
fn native_mapping_returns_nul_for_a_non_ascii_layout_key() {
    let key = i32::from(b'y');

    assert_eq!(localized_key(key, 'é' as i32, false), '\0' as i32);
    assert_eq!(localized_key(key, i32::MIN, false), '\0' as i32);
}

#[test]
fn c_facade_treats_nonzero_mapping_as_vanilla() {
    let key = i32::from(b'y');
    let layout_key = i32::from(b'z');

    assert_eq!(I_LocalizedKey(key, layout_key, c_int::MIN), key);
    assert_eq!(
        I_LocalizedKey(key, layout_key, c_int::from(false)),
        layout_key
    );
}
