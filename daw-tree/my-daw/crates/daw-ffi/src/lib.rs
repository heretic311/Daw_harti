//! Тонкий слой C ABI для вызова `daw-app` из C# (P/Invoke `[LibraryImport]`).
//! Правила: никаких паник через границу, единое владение памятью, никаких вызовов на каждый семпл.

pub mod engine_api;
pub mod project_api;
pub mod telemetry_api;
pub mod types;

pub use engine_api::*;
pub use project_api::*;
pub use telemetry_api::*;
pub use types::*;

use std::panic::{catch_unwind, AssertUnwindSafe};

pub(crate) fn ffi_guard<F: FnOnce() -> i32>(f: F) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(DAW_ERR_PANIC)
}
