use crate::track::TrackModel;
use daw_core::{Bpm, TrackId};

#[derive(Debug, Clone)]
pub struct ProjectDocument {
    pub bpm: Bpm,
    pub master_gain_db: f32,
    pub tracks: Vec<TrackModel>,
    next_track_id: u64,
}

impl Default for ProjectDocument {
    fn default() -> Self {
        Self {
            bpm: Bpm::default(),
            master_gain_db: 0.0,
            tracks: Vec::new(),
            next_track_id: 1,
        }
    }
}

impl ProjectDocument {
    pub fn add_track(&mut self, name: String) -> TrackId {
        let id = TrackId(self.next_track_id);
        self.next_track_id += 1;
        self.tracks.push(TrackModel {
            id,
            name,
            gain_db: 0.0,
            muted: false,
        });
        id
    }
}
