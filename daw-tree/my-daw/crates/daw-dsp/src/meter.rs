/// Стерео пикметр с плавным спадом между кадрами UI.
#[derive(Debug, Clone, Copy, Default)]
pub struct PeakMeter {
    left: f32,
    right: f32,
    decay_per_block: f32,
}

impl PeakMeter {
    pub fn new(decay_per_block: f32) -> Self {
        Self {
            left: 0.0,
            right: 0.0,
            decay_per_block: decay_per_block.clamp(0.0, 0.9999),
        }
    }

    pub fn process_block(&mut self, block_peak_l: f32, block_peak_r: f32) {
        self.left = block_peak_l.max(self.left * self.decay_per_block);
        self.right = block_peak_r.max(self.right * self.decay_per_block);
    }

    pub fn peaks(&self) -> (f32, f32) {
        (self.left, self.right)
    }
}
