//! Чистые алгоритмы DSP (без I/O, GUI и сетевых зависимостей).

pub mod fft;
pub mod filters;
pub mod gain;
pub mod meter;

pub use gain::GainSmoother;
pub use meter::PeakMeter;
