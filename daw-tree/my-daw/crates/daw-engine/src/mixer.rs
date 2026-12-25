use daw_dsp::GainSmoother;

pub struct Mixer {
    master_gain: GainSmoother,
}

impl Mixer {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            master_gain: GainSmoother::new(sample_rate, 25.0, 1.0),
        }
    }

    pub fn set_master_gain(&mut self, gain: f32) {
        self.master_gain.set_target(gain);
    }

    pub fn next_master_gain(&mut self) -> f32 {
        self.master_gain.next()
    }
}
