use daw_core::Bpm;

#[derive(Debug, Default)]
pub struct Transport {
    sample_pos: u64,
    bpm: Bpm,
    playing: bool,
}

impl Transport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn stop(&mut self) {
        self.playing = false;
    }

    pub fn seek(&mut self, pos: u64) {
        self.sample_pos = pos;
    }

    pub fn set_bpm(&mut self, bpm: f64) {
        self.bpm = Bpm::clamped(bpm);
    }

    pub fn advance(&mut self, frames: u64) {
        self.sample_pos = self.sample_pos.saturating_add(frames);
    }

    pub fn sample_pos(&self) -> u64 {
        self.sample_pos
    }

    pub fn bpm(&self) -> f64 {
        self.bpm.0
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }
}
