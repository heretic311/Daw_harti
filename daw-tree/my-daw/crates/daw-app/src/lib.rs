//! Headless-фасад DAW: координирует проект, аудиодвижок, медиа и MIDI без GUI.

pub mod bridge;
pub mod session;

pub use session::DawApp;
