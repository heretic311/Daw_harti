//! Экспорт микса (bounce) прогоном `DawEngine::render_block` быстрее реального времени.
use crate::DawEngine;

pub fn render_interleaved(engine: &mut DawEngine, output: &mut [f32], block_frames: usize) {
    let chunk_len = block_frames.max(1) * 2;
    for chunk in output.chunks_mut(chunk_len) {
        engine.render_block(chunk);
    }
}
