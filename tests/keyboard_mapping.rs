use dmr::game::keyboard::{localized_key, vanilla_typed_char, I_LocalizedKey, I_VanillaTypedChar};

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

#[test]
fn vanilla_shifted_text_uses_dooms_character_mapping() {
    for (key, expected) in (b'a'..=b'z').zip(b'A'..=b'Z') {
        assert_eq!(
            vanilla_typed_char(i32::from(key), true),
            i32::from(expected)
        );
    }

    for (key, expected) in (b'0'..=b'9').zip(*b")!@#$%^&*(") {
        assert_eq!(
            vanilla_typed_char(i32::from(key), true),
            i32::from(expected)
        );
    }

    for (key, expected) in [
        (b'\'', b'"'),
        (b'^', b'"'),
        (b',', b'<'),
        (b'-', b'_'),
        (b'.', b'>'),
        (b'/', b'?'),
        (b';', b':'),
        (b'=', b'+'),
        (b'\\', b'!'),
        (b'`', b'\''),
    ] {
        assert_eq!(
            vanilla_typed_char(i32::from(key), true),
            i32::from(expected)
        );
    }
}

#[test]
fn vanilla_shifted_text_preserves_unmapped_keys() {
    for key in [
        i32::from(b'\t'),
        i32::from(b'['),
        i32::from(b']'),
        'é' as i32,
        i32::MIN,
        i32::MAX,
    ] {
        assert_eq!(vanilla_typed_char(key, true), key);
    }
}

#[test]
fn vanilla_unshifted_text_preserves_the_key() {
    for key in [i32::from(b'a'), i32::from(b'\\'), i32::MIN] {
        assert_eq!(vanilla_typed_char(key, false), key);
    }
}

#[test]
fn vanilla_text_c_facade_treats_nonzero_shift_as_pressed() {
    let key = i32::from(b'a');

    assert_eq!(I_VanillaTypedChar(key, c_int::from(false)), key);
    assert_eq!(I_VanillaTypedChar(key, c_int::MIN), i32::from(b'A'));
}
