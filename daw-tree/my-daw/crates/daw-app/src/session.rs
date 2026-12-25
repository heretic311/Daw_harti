use daw_core::{db_to_gain, Bpm, DawError, TrackId};
use daw_engine::offline_render::render_interleaved;
use daw_engine::DawEngine;
use daw_project::{ProjectDocument, UndoHistory};
use daw_rt_protocol::{spsc_channel, EngineCommand, Producer, TelemetryFrame, TelemetryShared};
use std::sync::Arc;

pub struct DawApp {
    project: ProjectDocument,
    history: UndoHistory,
    cmd_tx: Producer<EngineCommand>,
    telemetry: Arc<TelemetryShared>,
    /// Пока аудиодрайвер (`cpal`) не подключён, движком владеет сессия (оффлайн-режим).
    engine: Option<DawEngine>,
}

impl Default for DawApp {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl DawApp {
    pub fn new(sample_rate: f64) -> Self {
        let (cmd_tx, cmd_rx) = spsc_channel::<EngineCommand>(1024);
        let telemetry = Arc::new(TelemetryShared::new());
        let engine = DawEngine::new(sample_rate, cmd_rx, Arc::clone(&telemetry));

        Self {
            project: ProjectDocument::default(),
            history: UndoHistory::new(100),
            cmd_tx,
            telemetry,
            engine: Some(engine),
        }
    }

    pub fn play(&mut self) -> Result<(), DawError> {
        self.send_cmd(EngineCommand::Play)
    }

    pub fn stop(&mut self) -> Result<(), DawError> {
        self.send_cmd(EngineCommand::Stop)
    }

    pub fn set_test_tone(&mut self, enabled: bool) -> Result<(), DawError> {
        self.send_cmd(EngineCommand::SetTestTone(enabled))
    }

    pub fn set_bpm(&mut self, bpm: f64) -> Result<(), DawError> {
        self.history.push(self.project.clone());
        self.project.bpm = Bpm::clamped(bpm);
        self.send_cmd(EngineCommand::SetBpm(self.project.bpm.0))
    }

    pub fn set_master_gain_db(&mut self, gain_db: f32) -> Result<(), DawError> {
        self.history.push(self.project.clone());
        self.project.master_gain_db = gain_db;
        self.send_cmd(EngineCommand::SetMasterGain(db_to_gain(gain_db)))
    }

    pub fn add_track(&mut self, name: impl Into<String>) -> TrackId {
        self.history.push(self.project.clone());
        self.project.add_track(name.into())
    }

    pub fn track_count(&self) -> usize {
        self.project.tracks.len()
    }

    pub fn undo(&mut self) -> Result<(), DawError> {
        let prev = self
            .history
            .undo(self.project.clone())
            .ok_or(DawError::EmptyHistory)?;
        self.project = prev;
        self.sync_project_to_engine()
    }

    pub fn redo(&mut self) -> Result<(), DawError> {
        let next = self
            .history
            .redo(self.project.clone())
            .ok_or(DawError::EmptyHistory)?;
        self.project = next;
        self.sync_project_to_engine()
    }

    pub fn poll_telemetry(&self) -> TelemetryFrame {
        self.telemetry.load()
    }

    pub fn render_offline_test(&mut self, out_interleaved: &mut [f32]) -> Result<(), DawError> {
        let engine = self.engine.as_mut().ok_or(DawError::EngineBusy)?;
        render_interleaved(engine, out_interleaved, 128);
        Ok(())
    }

    fn sync_project_to_engine(&mut self) -> Result<(), DawError> {
        self.send_cmd(EngineCommand::SetBpm(self.project.bpm.0))?;
        self.send_cmd(EngineCommand::SetMasterGain(db_to_gain(
            self.project.master_gain_db,
        )))
    }

    fn send_cmd(&mut self, cmd: EngineCommand) -> Result<(), DawError> {
        self.cmd_tx.try_push(cmd).map_err(|_| DawError::QueueFull)
    }
}
