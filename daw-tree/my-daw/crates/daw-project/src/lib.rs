//! «Единый источник истины» проекта: дорожки, клипы, история Undo/Redo, сохранение.
//! Не зависит ни от звукового драйвера, ни от GUI.

pub mod clip;
pub mod document;
pub mod history;
pub mod serializer;
pub mod track;

pub use clip::ClipModel;
pub use document::ProjectDocument;
pub use history::UndoHistory;
pub use track::TrackModel;
