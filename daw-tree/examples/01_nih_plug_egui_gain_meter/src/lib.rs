use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, widgets, EguiState};
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub struct GainMeterPlugin {
    params: Arc<GainMeterParams>,
    /// Общий атомарный индикатор пикового уровня (DSP пишет -> UI читает)
    peak_meter: Arc<AtomicF32>,
}

#[derive(Params)]
struct GainMeterParams {
    /// Сохраняет размер окна интерфейса между закрытием и открытием плагина
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,

    /// Параметр громкости, видимый для DAW (автоматизация, пресеты)
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for GainMeterPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(GainMeterParams::default()),
            peak_meter: Arc::new(AtomicF32::new(0.0)),
        }
    }
}

impl Default for GainMeterParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(320, 160),
            gain: FloatParam::new(
                "Gain",
                util::db_to_gain(0.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-60.0),
                    max: util::db_to_gain(12.0),
                    factor: FloatRange::gain_skew_factor(-60.0, 12.0),
                },
            )
            // Сглаживание на 50 мс защищает от щелчков при резком движении слайдера
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(2))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl Plugin for GainMeterPlugin {
    const NAME: &'static str = "Gain & Peak Meter";
    const VENDOR: &'static str = "AudioDev";
    const URL: &'static str = "https://example.com";
    const EMAIL: &'static str = "dev@example.com";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let peak_meter = self.peak_meter.clone();

        create_egui_editor(
            self.params.editor_state.clone(),
            (),
            |_, _| {},
            move |egui_ctx, setter, _state| {
                egui::CentralPanel::default().show(egui_ctx, |ui| {
                    ui.heading("Gain & Peak Meter");
                    ui.add_space(10.0);

                    // 1. UI -> DSP: встроенный виджет обновляет параметр через ParamSetter
                    ui.label("Громкость:");
                    ui.add(widgets::ParamSlider::for_param(&params.gain, setter));

                    ui.add_space(14.0);

                    // 2. DSP -> UI: читаем актуальный пик без блокировок
                    let peak_linear = peak_meter.load(Ordering::Relaxed);
                    let peak_db = util::gain_to_db(peak_linear);
                    let bar_fill = ((peak_db + 60.0) / 60.0).clamp(0.0, 1.0);

                    ui.label(format!("Пик выхода: {:.1} dB", peak_db));
                    ui.add(egui::ProgressBar::new(bar_fill));

                    // Принудительно запрашиваем следующий кадр, чтобы индикатор не замирал
                    egui_ctx.request_repaint();
                });
            },
        )
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut block_peak = 0.0_f32;

        for channel_samples in buffer.iter_samples() {
            // Получаем сглаженное значение громкости для текущего семпла
            let gain = self.params.gain.smoothed.next();

            for sample in channel_samples {
                *sample *= gain;
                block_peak = block_peak.max(sample.abs());
            }
        }

        // Обновляем пикметр с плавным затуханием, чтобы короткие транзиенты были видны глазу
        let prev_peak = self.peak_meter.load(Ordering::Relaxed);
        let decayed_peak = prev_peak * 0.90;
        self.peak_meter
            .store(block_peak.max(decayed_peak), Ordering::Relaxed);

        ProcessStatus::Normal
    }
}

impl ClapPlugin for GainMeterPlugin {
    const CLAP_ID: &'static str = "com.audiodev.gain-meter";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Minimal gain and peak meter");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Utility,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for GainMeterPlugin {
    const VST3_CLASS_ID: [u8; 16] = *b"GainMeterRust001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}

nih_export_clap!(GainMeterPlugin);
nih_export_vst3!(GainMeterPlugin);
