use daw_app::DawApp;
use daw_rt_protocol::TelemetryFrame;

/// Непрозрачный дескриптор сессии DAW для C# `SafeHandle`.
pub struct DawAppHandle {
    pub(crate) app: DawApp,
}

/// Коды возврата через границу C ABI (совпадают с `MyDaw.Interop.DawStatus`).
pub const DAW_OK: i32 = 0;
pub const DAW_ERR_NULL_PTR: i32 = -1;
pub const DAW_ERR_INVALID_ARG: i32 = -2;
pub const DAW_ERR_QUEUE_FULL: i32 = -3;
pub const DAW_ERR_EMPTY_HISTORY: i32 = -4;
pub const DAW_ERR_BUSY: i32 = -5;
pub const DAW_ERR_PANIC: i32 = -99;

/// Реэкспорт blittable-структуры (32 байта) для C#.
pub type TelemetryFrameC = TelemetryFrame;
