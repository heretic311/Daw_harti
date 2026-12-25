use crate::ffi_guard;
use crate::types::{
    DawAppHandle, DAW_ERR_BUSY, DAW_ERR_INVALID_ARG, DAW_ERR_NULL_PTR, DAW_ERR_QUEUE_FULL, DAW_OK,
};
use daw_app::DawApp;
use daw_core::DawError;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn map_err(err: DawError) -> i32 {
    match err {
        DawError::InvalidArgument(_) => DAW_ERR_INVALID_ARG,
        DawError::QueueFull => DAW_ERR_QUEUE_FULL,
        DawError::EngineBusy => DAW_ERR_BUSY,
        DawError::EmptyHistory => DAW_ERR_INVALID_ARG,
    }
}

/// Создаёт экземпляр DAW-сессии. Освобождать строго через `daw_app_destroy`.
/// В Rust edition 2024+ вместо `#[no_mangle]` используйте `#[unsafe(no_mangle)]`.
#[no_mangle]
pub extern "C" fn daw_app_create(sample_rate: f64) -> *mut DawAppHandle {
    catch_unwind(AssertUnwindSafe(|| {
        let sr = if sample_rate > 0.0 {
            sample_rate
        } else {
            48_000.0
        };
        Box::into_raw(Box::new(DawAppHandle {
            app: DawApp::new(sr),
        }))
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn daw_app_destroy(handle: *mut DawAppHandle) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(handle));
        }));
    }
}

#[no_mangle]
pub extern "C" fn daw_transport_play(handle: *mut DawAppHandle) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        h.app.play().map(|()| DAW_OK).unwrap_or_else(map_err)
    })
}

#[no_mangle]
pub extern "C" fn daw_transport_stop(handle: *mut DawAppHandle) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        h.app.stop().map(|()| DAW_OK).unwrap_or_else(map_err)
    })
}

#[no_mangle]
pub extern "C" fn daw_transport_set_bpm(handle: *mut DawAppHandle, bpm: f64) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        h.app.set_bpm(bpm).map(|()| DAW_OK).unwrap_or_else(map_err)
    })
}

#[no_mangle]
pub extern "C" fn daw_mixer_set_master_gain_db(handle: *mut DawAppHandle, gain_db: f32) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        h.app
            .set_master_gain_db(gain_db)
            .map(|()| DAW_OK)
            .unwrap_or_else(map_err)
    })
}

#[no_mangle]
pub extern "C" fn daw_engine_render_offline_test(
    handle: *mut DawAppHandle,
    frames: usize,
    out_interleaved: *mut f32,
) -> i32 {
    ffi_guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return DAW_ERR_NULL_PTR;
        };
        if out_interleaved.is_null() {
            return DAW_ERR_NULL_PTR;
        }
        let sample_len = match frames.checked_mul(2) {
            Some(len) => len,
            None => return DAW_ERR_INVALID_ARG,
        };
        let buf = unsafe { std::slice::from_raw_parts_mut(out_interleaved, sample_len) };
        h.app
            .render_offline_test(buf)
            .map(|()| DAW_OK)
            .unwrap_or_else(map_err)
    })
}
