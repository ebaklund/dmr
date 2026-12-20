use crate::basics::bbox::BBox;

#[no_mangle]
pub extern "C" fn M_ClearBox(rectp: *mut BBox) {
    unsafe {
        let bbox = &mut *rectp;
        bbox.clear();
    }
}

#[no_mangle]
pub extern "C" fn M_AddToBox(rectp: *mut BBox, x: i32, y: i32) {
    unsafe {
        let bbox = &mut *rectp;
        bbox.add_point(x, y);
    }
}
