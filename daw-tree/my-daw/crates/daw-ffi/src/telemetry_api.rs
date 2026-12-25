use crate::ffi_guard;
use crate::types::{DawAppHandle, TelemetryFrameC, DAW_ERR_NULL_PTR, DAW_OK};

#[no_mangle]
pub extern "C" fn daw_telemetry_poll(
    handle: *mut DawAppHandle,
    out_frame: *mut TelemetryFrameC,
) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return DAW_ERR_NULL_PTR;
        };
        if out_frame.is_null() {
            return DAW_ERR_NULL_PTR;
        }
        unsafe {
            out_frame.write(h.app.poll_telemetry());
        }
        DAW_OK
    })
}
