use crate::ffi_guard;
use crate::types::{DawAppHandle, DAW_ERR_EMPTY_HISTORY, DAW_ERR_NULL_PTR, DAW_OK};
use std::ffi::{c_char, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[no_mangle]
pub extern "C" fn daw_project_add_track(
    handle: *mut DawAppHandle,
    name_utf8: *const c_char,
) -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return 0;
        };
        if name_utf8.is_null() {
            return 0;
        }
        let Ok(name) = (unsafe { CStr::from_ptr(name_utf8) }).to_str() else {
            return 0;
        };
        h.app.add_track(name).0
    }))
    .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn daw_project_undo(handle: *mut DawAppHandle) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        match h.app.undo() {
            Ok(()) => DAW_OK,
            Err(_) => DAW_ERR_EMPTY_HISTORY,
        }
    })
}

#[no_mangle]
pub extern "C" fn daw_project_redo(handle: *mut DawAppHandle) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        match h.app.redo() {
            Ok(()) => DAW_OK,
            Err(_) => DAW_ERR_EMPTY_HISTORY,
        }
    })
}
