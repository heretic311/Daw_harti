// Минимальный пример Rust FFI (иллюстративный фрагмент из переписки, тип сборки cdylib).
use std::sync::atomic::{AtomicU32, Ordering};

pub struct AudioEngine {
    gain_bits: AtomicU32,
}

// В Rust 2024+ вместо #[no_mangle] пишется #[unsafe(no_mangle)]
#[no_mangle]
pub extern "C" fn engine_create() -> *mut AudioEngine {
    let engine = Box::new(AudioEngine {
        gain_bits: AtomicU32::new(1.0_f32.to_bits()),
    });
    Box::into_raw(engine)
}

#[no_mangle]
pub extern "C" fn engine_set_gain(engine: *mut AudioEngine, gain: f32) {
    if engine.is_null() {
        return;
    }
    unsafe {
        (*engine).gain_bits.store(gain.to_bits(), Ordering::Relaxed);
    }
}

#[no_mangle]
pub extern "C" fn engine_destroy(engine: *mut AudioEngine) {
    if !engine.is_null() {
        unsafe {
            // Возвращаем указатель обратно в Box, чтобы память освободил аллокатор Rust
            drop(Box::from_raw(engine));
        }
    }
}
