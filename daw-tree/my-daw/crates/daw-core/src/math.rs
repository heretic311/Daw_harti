pub const MIN_DB: f32 = -120.0;

pub fn db_to_gain(db: f32) -> f32 {
    if db <= MIN_DB {
        0.0
    } else {
        10.0_f32.powf(db / 20.0)
    }
}

pub fn gain_to_db(gain: f32) -> f32 {
    if gain <= 1e-6 {
        MIN_DB
    } else {
        20.0 * gain.log10()
    }
}
