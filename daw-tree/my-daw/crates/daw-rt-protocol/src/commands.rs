/// Команды UI -> DSP (плоский Copy-тип, чтобы исключить аллокации в RT-потоке).
#[derive(Debug, Clone, Copy, Default)]
pub enum EngineCommand {
    #[default]
    Noop,
    Play,
    Stop,
    Seek(u64),
    SetBpm(f64),
    SetMasterGain(f32),
    SetTrackGain {
        track_id: u64,
        gain: f32,
    },
    SetTrackMute {
        track_id: u64,
        muted: bool,
    },
    /// Служебный тон для проверки тракта до подключения аудиоклипов.
    SetTestTone(bool),
}
