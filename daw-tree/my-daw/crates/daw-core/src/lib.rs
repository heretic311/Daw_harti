//! Базовые типы, единицы времени, пересчёт громкости и ошибки.
//! Не должен зависеть от ОС-аудиодрайверов, GUI, файлового I/O или сети.

pub mod error;
pub mod ids;
pub mod math;
pub mod time;

pub use error::DawError;
pub use ids::{ClipId, ParamId, TrackId};
pub use math::{db_to_gain, gain_to_db};
pub use time::{Bpm, SamplePos};
