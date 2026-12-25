use daw_core::{ClipId, SamplePos, TrackId};

#[derive(Debug, Clone)]
pub struct ClipModel {
    pub id: ClipId,
    pub track_id: TrackId,
    pub start: SamplePos,
    pub length_samples: u64,
}
