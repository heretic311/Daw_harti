use daw_core::TrackId;

#[derive(Debug, Clone)]
pub struct TrackModel {
    pub id: TrackId,
    pub name: String,
    pub gain_db: f32,
    pub muted: bool,
}
