//! The Now Playing page: opening and closing it, its errors and its spectrum.

use super::*;

#[test]
fn bar_cover_opens_now_playing_and_esc_closes() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    // Esc closed the view only; the album page is still there.
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
}

#[test]
fn close_button_closes_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Close now playing")
        .click();
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
}

#[test]
fn backspace_still_closes_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.harness.key_press(egui::Key::Backspace);
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    assert!(rearranges(&f).is_empty());
}

#[test]
fn cannot_open_now_playing_without_a_queue() {
    let f = library();
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Open now playing")
            .is_none()
    );
}

#[test]
fn queue_finished_closes_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::QueueFinished));
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
}

#[test]
fn fatal_error_in_now_playing_shows_retry() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
    f.harness.get_by_label_contains("no audio device available");
    f.harness
        .get_by_role_and_label(Role::Button, "Retry")
        .click();
    f.harness.run();
    assert!(matches!(f.last_sent(), Some(PlayerCommand::Play { .. })));
}

#[test]
fn min_window_keeps_controls_and_queue() {
    let mut f = fixture_sized(tracks(), egui::vec2(900.0, 600.0), false);
    f.harness.run();
    open_now_playing(&mut f);
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
    for (role, label) in [
        (Role::Button, "Pause"),
        (Role::Button, "Next"),
        (Role::ListItem, "So What"),
    ] {
        let r = f.harness.get_by_role_and_label(role, label).rect();
        assert!(window.contains_rect(r), "{label} at {r:?}");
    }
}

fn spectrum_shown(f: &Fixture) -> bool {
    f.harness
        .query_by_role_and_label(Role::Image, "Spectrum")
        .is_some()
}

#[test]
fn spectrum_shows_in_bar_and_now_playing_while_playing() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.5);
    f.advance(0.2);
    assert!(spectrum_shown(&f), "in the bar");
    let levels = f.harness.state().spectrum().levels();
    assert!(levels.iter().any(|&l| l > 0.3), "{levels:?}");
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    f.advance(0.2);
    assert!(spectrum_shown(&f), "in the now-playing view");
}

#[test]
fn spectrum_stops_repainting_when_paused() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.5);
    f.advance(0.2);
    f.harness.step();
    assert!(repaint_delay(&f.harness) <= Duration::from_millis(40));
    f.harness.key_press(egui::Key::Space);
    f.harness.run();
    // The bars fall for under a second of real time.
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(33));
        f.harness.step();
    }
    f.harness.step();
    let d = repaint_delay(&f.harness);
    assert!(d > Duration::from_millis(100), "{d:?}");
}

#[test]
fn mini_spectrum_keeps_clear_of_the_transport_at_minimum_width() {
    let mut devices = demo_devices();
    devices[0].info.name = "Speakers (Topping D90 USB Audio Device)".into();
    let name = devices[0].info.name.clone();
    let mut f = build(
        tracks(),
        devices,
        vec![PathBuf::from("/music")],
        None,
        None,
        egui::vec2(900.0, 600.0),
        false,
    );
    f.harness.run();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.5);
    f.advance(0.2);
    let next = f.harness.get_by_role_and_label(Role::Button, "Next").rect();
    let end = f.harness.get_by_label("5:00").rect();
    let device = f.harness.get_by_role_and_label(Role::Button, &name).rect();
    if let Some(s) = f.harness.query_by_role_and_label(Role::Image, "Spectrum") {
        let s = s.rect();
        for (what, r) in [("Next", next), ("end time", end), ("device", device)] {
            assert!(!s.intersects(r), "spectrum {s:?} overlaps {what} {r:?}");
        }
    }
}

#[test]
fn no_spectrum_without_a_queue() {
    let f = library();
    assert!(!spectrum_shown(&f));
}
