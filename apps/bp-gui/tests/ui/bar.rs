//! The bar, the player pill: its controls, the signal path in the device list,
//! notices, errors, transport keys and seeking.

use super::*;

#[test]
fn the_device_list_shows_the_badge_and_signal_path() {
    // DAC A without packed 24-bit: 24-bit audio is padded into 32-bit samples.
    let mut devices = demo_devices();
    let packed_24 = SampleEncoding::Int {
        container: 24,
        valid: 24,
    };
    devices[0]
        .caps
        .caps
        .formats
        .retain(|(_, _, e)| *e != packed_24);
    let mut f = fixture_full(tracks(), devices, vec![PathBuf::from("/music")], None);
    tab(&mut f, "Albums");
    f.harness.get_by_label_contains("DAC A · Idle");
    f.open_album("Kid A");
    f.double_click_track("Everything in Its Right Place");
    f.advance(0.4);
    // The pill keeps to the track: the badge and the path are in the device list.
    assert!(f.harness.query_by_label("Bit-perfect").is_none());
    for line in ["Everything in Its Right Place", "Radiohead", "0:00", "5:00"] {
        assert!(in_pill(&f, line), "{line}");
    }
    f.harness.get_by_role_and_label(Role::Button, "Pause");
    f.harness.get_by_role_and_label(Role::Button, "Previous");
    f.harness.get_by_role_and_label(Role::Button, "Next");

    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::Underrun { total: 3 }));
    f.harness.run();
    assert!(f.harness.query_by_label_contains("underruns").is_none());
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    f.harness.get_by_label("Bit-perfect");
    f.harness
        .get_by_label("FLAC 24bit 192.0kHz ▸ DAC A 32bit ▸ Exclusive ▸ Bit-perfect");
    f.harness.get_by_label("underruns: 3");
}

#[test]
fn skip_notice_in_bar() {
    let mut f = library();
    f.open_album("Test Tones");
    f.double_click_track("Tone 256");
    f.advance(0.4);
    f.harness
        .get_by_label_contains("Skipped: Tone 256 — DSD256 exceeds the device maximum");
    f.advance(5.0);
    assert!(f.harness.query_by_label_contains("Skipped:").is_none());
}

#[test]
fn fatal_error_shows_retry_and_retry_replays() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("Blue in Green");
    f.advance(0.4);
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    f.harness.get_by_label_contains("no audio device available");
    f.harness
        .get_by_role_and_label(Role::Button, "Retry")
        .click();
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Play {
            items: album_items(&f, "Kind of Blue"),
            start: 2
        })
    );
    assert_eq!(f.harness.state().now_playing().fatal, None);
    assert!(f.harness.query_by_label("Retry").is_none());
}

fn transport_sent(f: &Fixture) -> Vec<PlayerCommand> {
    f.player
        .sent()
        .into_iter()
        .filter(|c| !matches!(c, PlayerCommand::Play { .. }))
        .collect()
}

#[test]
fn keys_in_search_do_not_control_playback() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    let view = f.harness.state().nav().current().clone();

    f.harness.key_press_modifiers(CTRL, egui::Key::F);
    f.harness.run();
    assert!(f.harness.get_by_label("Search").is_focused());
    f.harness.key_press(egui::Key::Space);
    f.harness.get_by_label("Search").type_text(" ");
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowRight);
    f.harness.run();
    assert_eq!(
        f.harness.get_by_label("Search").value().as_deref(),
        Some(" ")
    );
    f.harness.key_press(egui::Key::Backspace);
    f.harness.run();
    assert_eq!(
        f.harness.get_by_label("Search").value().as_deref(),
        Some("")
    );
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();

    assert_eq!(transport_sent(&f), vec![]);
    assert_eq!(f.harness.state().nav().current(), &view);
}

#[test]
fn space_and_ctrl_arrows_control_playback() {
    let mut f = library();
    f.open_album("Kind of Blue");
    // Idle on an album page: Space plays it from the top.
    f.harness.key_press(egui::Key::Space);
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Play {
            items: album_items(&f, "Kind of Blue"),
            start: 0
        })
    );
    f.advance(0.4);
    f.harness.key_press(egui::Key::Space);
    f.harness.run();
    assert_eq!(f.last_sent(), Some(PlayerCommand::Pause));
    f.harness.get_by_role_and_label(Role::Button, "Play");
    f.harness.key_press(egui::Key::Space);
    f.harness.run();
    assert_eq!(f.last_sent(), Some(PlayerCommand::Resume));

    f.harness.key_press_modifiers(CTRL, egui::Key::ArrowRight);
    f.harness.run();
    assert_eq!(f.last_sent(), Some(PlayerCommand::Next));
    f.harness.key_press_modifiers(CTRL, egui::Key::ArrowLeft);
    f.harness.run();
    assert_eq!(f.last_sent(), Some(PlayerCommand::Previous));

    f.advance(1.0);
    let pos = f.harness.state().now_playing().position;
    f.harness.key_press(egui::Key::ArrowRight);
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Seek {
            position: pos + Duration::from_secs(10)
        })
    );
    f.harness.key_press(egui::Key::ArrowLeft);
    f.harness.key_press(egui::Key::ArrowLeft);
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Seek {
            position: Duration::ZERO
        })
    );
}

#[test]
fn transport_keys_do_nothing_without_a_track() {
    let mut f = library();
    f.harness.key_press(egui::Key::Space);
    f.harness.key_press_modifiers(CTRL, egui::Key::ArrowRight);
    f.harness.key_press(egui::Key::ArrowRight);
    f.harness.run();
    assert_eq!(f.player.sent(), vec![]);
}

#[test]
fn long_title_does_not_widen_bar() {
    let title = "A".repeat(300);
    let mut f = fixture_with(
        vec![st("Artist", "Album", &title, 1)],
        vec![PathBuf::from("/music")],
        None,
    );
    f.open_album("Album");
    f.double_click_track(&title);
    f.advance(0.4);
    let bar = pill(&f);
    assert!(bar.width() < 1280.0, "{bar:?}");
    let line = f
        .harness
        .get_by(|n| n.role() == Role::Label && n.value().is_some_and(|l| l.starts_with("AAAA")));
    let text = line.accesskit_node().value().unwrap();
    assert!(text.ends_with('…'), "{text}");
    let elapsed = f.harness.get_by_label("0:00").rect();
    assert!(line.rect().right() < elapsed.left());
}

#[test]
fn skip_notice_shows_when_the_last_track_is_skipped() {
    let mut f = library();
    f.open_album("Test Tones");
    select_device(&mut f, "DAC A", "DAC B");
    f.double_click_track("Tone 128");
    f.advance(0.4);
    assert_eq!(
        f.harness.state().now_playing().index(),
        None,
        "queue finished"
    );
    f.harness.get_by_label_contains("Skipped: Tone 128");
}

#[test]
fn idle_skip_notice_schedules_its_own_expiry() {
    let mut f = library();
    f.open_album("Test Tones");
    select_device(&mut f, "DAC A", "DAC B");
    f.double_click_track("Tone 128");
    f.advance(0.4);
    f.advance(1.0);
    assert_eq!(f.harness.state().now_playing().index(), None);
    f.harness.get_by_label_contains("Skipped: Tone 128");
    f.harness.step();
    let d = repaint_delay(&f.harness);
    assert!(d <= Duration::from_secs(3), "{d:?}");
}

#[test]
fn arrows_seek_only_without_a_focused_widget() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(1.0);
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Home | Page::Albums | Page::Artist(_)
    ));

    // A focused text field keeps its arrow keys.
    f.harness.get_by_label("Search").focus();
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowRight);
    f.harness.run();
    assert!(
        !transport_sent(&f)
            .iter()
            .any(|c| matches!(c, PlayerCommand::Seek { .. }))
    );

    // Nothing focused: the arrow seeks.
    f.harness
        .ctx
        .memory_mut(|m| m.surrender_focus(m.focused().unwrap()));
    f.harness.run();
    let pos = f.harness.state().now_playing().position;
    f.harness.key_press(egui::Key::ArrowRight);
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Seek {
            position: pos + Duration::from_secs(10)
        })
    );
}

#[test]
fn keyboard_seek_clamps_to_track_length_without_engine_duration() {
    let mut short = st("Artist", "Album", "Short", 1);
    short.duration = Duration::from_secs(5);
    let mut f = fixture_with(vec![short], vec![PathBuf::from("/music")], None);
    f.open_album("Album");
    f.double_click_track("Short");
    // The engine may not know the length.
    let item = album_items(&f, "Album").remove(0);
    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::TrackStarted {
            index: 0,
            path: item.path,
            playback: bp_core::PlaybackPath {
                source: item.source,
                device: bp_core::DeviceFormat {
                    sample_rate: 44_100,
                    channels: 2,
                    encoding: SampleEncoding::Int {
                        container: 16,
                        valid: 16,
                    },
                },
                kind: bp_core::PathKind::Native,
            },
            duration: None,
        }));
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowRight);
    f.harness.run();
    let Some(PlayerCommand::Seek { position }) = f.last_sent() else {
        panic!("seek sent");
    };
    assert!(position <= Duration::from_secs(5), "{position:?}");
}

#[test]
fn the_pill_floats_centred_above_the_window_foot() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    let bar = pill(&f);
    assert_eq!(bar.bottom(), 780.0, "{bar:?}");
    assert!((bar.center().x - 640.0).abs() < 1.0, "{bar:?}");
    // At the narrowest window it still fits, with its times hidden.
    f.harness.set_size(egui::vec2(640.0, 480.0));
    f.harness.run();
    let bar = pill(&f);
    assert!(bar.left() >= 16.0 && bar.right() <= 624.0, "{bar:?}");
    for button in ["Previous", "Pause", "Next", "DAC A"] {
        let r = f.harness.get_by_role_and_label(Role::Button, button).rect();
        assert!(bar.contains_rect(r), "{button} at {r:?}");
    }
    assert!(!in_pill(&f, "0:00"));
}

#[test]
fn the_pill_plays_pauses_skips_and_seeks() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    let clicked = |f: &mut Fixture, label: &str| {
        f.harness.get_by_role_and_label(Role::Button, label).click();
        f.harness.run();
        f.last_sent()
    };
    assert_eq!(clicked(&mut f, "Pause"), Some(PlayerCommand::Pause));
    f.harness.run();
    assert_eq!(clicked(&mut f, "Play"), Some(PlayerCommand::Resume));
    assert_eq!(clicked(&mut f, "Next"), Some(PlayerCommand::Next));
    assert_eq!(clicked(&mut f, "Previous"), Some(PlayerCommand::Previous));

    // Halfway along the 5:00 line.
    let seek = f.harness.get_by_role_and_label(Role::Slider, "Seek").rect();
    pointer(&mut f, seek.center(), Some(true));
    pointer(&mut f, seek.center(), Some(false));
    let Some(PlayerCommand::Seek { position }) = f.last_sent() else {
        panic!("{:?}", f.last_sent());
    };
    assert!(position.abs_diff(Duration::from_secs(150)) < Duration::from_secs(2));
}

#[test]
fn the_pill_opens_now_playing_and_the_device_list() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    let list = f
        .harness
        .get_by_role_and_label(Role::Button, "Device capabilities…")
        .rect();
    assert!(
        list.bottom() <= pill(&f).top(),
        "the list opens above the pill"
    );
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();

    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
}

#[test]
fn every_pill_control_takes_focus_from_the_keyboard() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    for (role, label) in [
        (Role::Button, "Open now playing"),
        (Role::Slider, "Seek"),
        (Role::Button, "Previous"),
        (Role::Button, "Pause"),
        (Role::Button, "Next"),
        (Role::Button, "DAC A"),
    ] {
        f.harness.get_by_role_and_label(role, label).focus();
        f.harness.run();
        assert!(
            f.harness.get_by_role_and_label(role, label).is_focused(),
            "{label}"
        );
    }
}

#[test]
fn toasts_sit_above_the_pill() {
    let mut f = library();
    f.open_album("Test Tones");
    f.double_click_track("Tone 256");
    f.advance(0.4);
    let toast = f.harness.get_by_label_contains("Skipped: Tone 256").rect();
    assert!(toast.bottom() <= pill(&f).top(), "{toast:?}");
}
