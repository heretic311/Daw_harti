//! Hard Real-Time звуковой движок: граф, микшер, транспорт, callback звуковой карты.
//! Правила: никаких Mutex/RwLock, malloc/free, I/O и паник внутри `render_block`.

pub mod automation;
pub mod graph;
pub mod io;
pub mod mixer;
pub mod offline_render;
pub mod transport;

use daw_dsp::PeakMeter;
use daw_rt_protocol::{Consumer, EngineCommand, TelemetryFrame, TelemetryShared};
use std::f32::consts::TAU;
use std::sync::Arc;

pub use mixer::Mixer;
pub use transport::Transport;

pub struct DawEngine {
    sample_rate: f64,
    transport: Transport,
    mixer: Mixer,
    graph: graph::AudioGraph,
    cmd_rx: Consumer<EngineCommand>,
    telemetry: Arc<TelemetryShared>,
    meter: PeakMeter,
    test_tone_enabled: bool,
    test_phase: f32,
}

impl DawEngine {
    pub fn new(
        sample_rate: f64,
        cmd_rx: Consumer<EngineCommand>,
        telemetry: Arc<TelemetryShared>,
    ) -> Self {
        Self {
            sample_rate,
            transport: Transport::new(),
            mixer: Mixer::new(sample_rate as f32),
            graph: graph::AudioGraph::default(),
            cmd_rx,
            telemetry,
            meter: PeakMeter::new(0.92),
            test_tone_enabled: false,
            test_phase: 0.0,
        }
    }

    /// 1. Забирает ожидающие команды из lock-free очереди без блокировок.
    pub fn apply_pending_commands(&mut self) {
        while let Some(cmd) = self.cmd_rx.try_pop() {
            match cmd {
                EngineCommand::Noop => {}
                EngineCommand::Play => self.transport.play(),
                EngineCommand::Stop => self.transport.stop(),
                EngineCommand::Seek(pos) => self.transport.seek(pos),
                EngineCommand::SetBpm(bpm) => self.transport.set_bpm(bpm),
                EngineCommand::SetMasterGain(gain) => self.mixer.set_master_gain(gain),
                EngineCommand::SetTrackGain { .. } | EngineCommand::SetTrackMute { .. } => {
                    // Здесь обновляются заранее выделенные слоты линеек микшера
                }
                EngineCommand::SetTestTone(enabled) => self.test_tone_enabled = enabled,
            }
        }
    }

    /// 2. Заполняет interleaved стерео-буфер `[L0, R0, L1, R1, ...]`.
    pub fn render_block(&mut self, output: &mut [f32]) {
        self.apply_pending_commands();

        let mut peak_l = 0.0_f32;
        let mut peak_r = 0.0_f32;
        let phase_inc = (220.0_f64 / self.sample_rate.max(1.0)) as f32;

        self.graph.process_stub();

        for frame in output.chunks_exact_mut(2) {
            let gain = self.mixer.next_master_gain();
            let raw = if self.transport.is_playing() && self.test_tone_enabled {
                let sample = (self.test_phase * TAU).sin() * 0.25;
                self.test_phase = (self.test_phase + phase_inc).fract();
                sample
            } else {
                0.0
            };

            let l = raw * gain;
            let r = raw * gain;
            frame[0] = l;
            frame[1] = r;

            peak_l = peak_l.max(l.abs());
            peak_r = peak_r.max(r.abs());

            if self.transport.is_playing() {
                self.transport.advance(1);
            }
        }

        self.meter.process_block(peak_l, peak_r);
        self.publish_meters();
    }

    /// 3. Публикует метрики для UI через атомарные переменные.
    pub fn publish_meters(&self) {
        let (peak_left, peak_right) = self.meter.peaks();
        self.telemetry.store(TelemetryFrame {
            sample_pos: self.transport.sample_pos(),
            bpm: self.transport.bpm(),
            peak_left,
            peak_right,
            is_playing: u8::from(self.transport.is_playing()),
            _reserved: [0; 7],
        });
    }
}
