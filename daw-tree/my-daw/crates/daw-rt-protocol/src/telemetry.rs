use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// Снимок телеметрии DSP -> UI, пригодный для прямой передачи через C ABI (32 байта).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct TelemetryFrame {
    pub sample_pos: u64,
    pub bpm: f64,
    pub peak_left: f32,
    pub peak_right: f32,
    pub is_playing: u8,
    pub _reserved: [u8; 7],
}

/// Потокобезопасное хранилище последних метрик без мьютексов.
pub struct TelemetryShared {
    sample_pos: AtomicU64,
    bpm_bits: AtomicU64,
    peak_left_bits: AtomicU32,
    peak_right_bits: AtomicU32,
    is_playing: AtomicBool,
}

impl Default for TelemetryShared {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryShared {
    pub fn new() -> Self {
        Self {
            sample_pos: AtomicU64::new(0),
            bpm_bits: AtomicU64::new(120.0_f64.to_bits()),
            peak_left_bits: AtomicU32::new(0.0_f32.to_bits()),
            peak_right_bits: AtomicU32::new(0.0_f32.to_bits()),
            is_playing: AtomicBool::new(false),
        }
    }

    /// Вызывается из DSP-потока (wait-free).
    pub fn store(&self, frame: TelemetryFrame) {
        self.sample_pos.store(frame.sample_pos, Ordering::Relaxed);
        self.bpm_bits.store(frame.bpm.to_bits(), Ordering::Relaxed);
        self.peak_left_bits
            .store(frame.peak_left.to_bits(), Ordering::Relaxed);
        self.peak_right_bits
            .store(frame.peak_right.to_bits(), Ordering::Relaxed);
        self.is_playing
            .store(frame.is_playing != 0, Ordering::Relaxed);
    }

    /// Вызывается из UI-потока (60-120 Гц, wait-free).
    pub fn load(&self) -> TelemetryFrame {
        TelemetryFrame {
            sample_pos: self.sample_pos.load(Ordering::Relaxed),
            bpm: f64::from_bits(self.bpm_bits.load(Ordering::Relaxed)),
            peak_left: f32::from_bits(self.peak_left_bits.load(Ordering::Relaxed)),
            peak_right: f32::from_bits(self.peak_right_bits.load(Ordering::Relaxed)),
            is_playing: u8::from(self.is_playing.load(Ordering::Relaxed)),
            _reserved: [0; 7],
        }
    }
}
