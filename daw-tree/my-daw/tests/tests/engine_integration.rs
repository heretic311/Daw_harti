use daw_app::DawApp;

#[test]
fn offline_render_and_telemetry_work_without_gui() {
    let mut app = DawApp::new(48_000.0);
    app.play().unwrap();
    app.set_test_tone(true).unwrap();
    app.set_bpm(128.0).unwrap();
    app.set_master_gain_db(-6.0).unwrap();

    let mut buffer = vec![0.0_f32; 512 * 2];
    app.render_offline_test(&mut buffer).unwrap();

    let max_abs = buffer.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
    assert!(max_abs > 0.01, "expected audible test tone, got {max_abs}");

    let frame = app.poll_telemetry();
    assert_eq!(frame.is_playing, 1);
    assert_eq!(frame.sample_pos, 512);
    assert!((frame.bpm - 128.0).abs() < 1e-6);
    assert!(frame.peak_left > 0.01);
}

#[test]
fn undo_and_redo_track_creation() {
    let mut app = DawApp::new(48_000.0);
    assert_eq!(app.track_count(), 0);

    let id = app.add_track("Lead Synth");
    assert_eq!(id.0, 1);
    assert_eq!(app.track_count(), 1);

    app.undo().unwrap();
    assert_eq!(app.track_count(), 0);

    app.redo().unwrap();
    assert_eq!(app.track_count(), 1);
}
