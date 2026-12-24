use std::ffi::c_int;

pub fn localized_key(key: i32, layout_key: i32, vanilla_mapping: bool) -> i32 {
    if vanilla_mapping {
        key
    } else {
        match u8::try_from(layout_key) {
            Ok(character) if character.is_ascii() => i32::from(character),
            _ => i32::from(b'\0'),
        }
    }
}

#[no_mangle]
pub extern "C" fn I_LocalizedKey(key: c_int, layout_key: c_int, vanilla_mapping: c_int) -> c_int {
    localized_key(key, layout_key, vanilla_mapping != c_int::from(false))
}

pub fn vanilla_typed_char(key: i32, shifted: bool) -> i32 {
    if !shifted {
        return key;
    }

    let character = match u8::try_from(key) {
        Ok(character) => character,
        Err(_) => return key,
    };

    let shifted = match character {
        b'\'' | b'^' => b'"',
        b',' => b'<',
        b'-' => b'_',
        b'.' => b'>',
        b'/' => b'?',
        b'0'..=b'9' => b")!@#$%^&*("[usize::from(character - b'0')],
        b';' => b':',
        b'=' => b'+',
        b'\\' => b'!',
        b'`' => b'\'',
        _ => character.to_ascii_uppercase(),
    };
    i32::from(shifted)
}

#[no_mangle]
pub extern "C" fn I_VanillaTypedChar(key: c_int, shifted: c_int) -> c_int {
    vanilla_typed_char(key, shifted != c_int::from(false))
}
