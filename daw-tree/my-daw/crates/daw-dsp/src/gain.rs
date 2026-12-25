/// Посемпловое экспоненциальное сглаживание громкости (защита от щелчков).
#[derive(Debug, Clone, Copy)]
pub struct GainSmoother {
    current: f32,
    target: f32,
    coeff: f32,
}

impl GainSmoother {
    pub fn new(sample_rate: f32, smoothing_ms: f32, initial_gain: f32) -> Self {
        let coeff = Self::calc_coeff(sample_rate, smoothing_ms);
        Self {
            current: initial_gain,
            target: initial_gain,
            coeff,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target.max(0.0);
    }

    pub fn next(&mut self) -> f32 {
        self.current = self.target + (self.current - self.target) * self.coeff;
        self.current
    }

    fn calc_coeff(sample_rate: f32, smoothing_ms: f32) -> f32 {
        if smoothing_ms <= 0.0 || sample_rate <= 0.0 {
            0.0
        } else {
            (-1.0 / (0.001 * smoothing_ms * sample_rate)).exp()
        }
    }
}
