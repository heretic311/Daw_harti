//! Lock-free контракт между UI/координатором и real-time аудиопотоком.

pub mod commands;
pub mod ring_buffer;
pub mod telemetry;

pub use commands::EngineCommand;
pub use ring_buffer::{spsc_channel, Consumer, Producer};
pub use telemetry::{TelemetryFrame, TelemetryShared};
