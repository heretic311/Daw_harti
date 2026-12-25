use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DawError {
    InvalidArgument(&'static str),
    QueueFull,
    EmptyHistory,
    EngineBusy,
}

impl fmt::Display for DawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(msg) => write!(f, "Invalid argument: {msg}"),
            Self::QueueFull => write!(f, "RT command queue is full"),
            Self::EmptyHistory => write!(f, "Undo/redo history is empty"),
            Self::EngineBusy => write!(f, "Audio engine is owned by another thread"),
        }
    }
}

impl std::error::Error for DawError {}
