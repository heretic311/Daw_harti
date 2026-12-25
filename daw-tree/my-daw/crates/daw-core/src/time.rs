#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
#[repr(transparent)]
pub struct SamplePos(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct Bpm(pub f64);

impl Default for Bpm {
    fn default() -> Self {
        Self(120.0)
    }
}

impl Bpm {
    pub fn clamped(value: f64) -> Self {
        Self(value.clamp(20.0, 999.0))
    }
}

pub fn samples_per_beat(sample_rate: f64, bpm: Bpm) -> f64 {
    sample_rate * 60.0 / bpm.0.max(1.0)
}
