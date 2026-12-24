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
