//! Output devices: the device list, choosing a device and restoring the saved one.

use super::*;

#[test]
fn unsupported_track_is_marked_for_selected_device() {
    let mut f = library();
    f.open_album("Test Tones");
    f.hover_long(Role::ListItem, "Tone 256");
    f.harness
        .get_by_label_contains("DAC A: DSD256 exceeds the device maximum");

    f.hover_long(Role::ListItem, "Tone 128");
    assert!(
        f.harness
            .query_by_label_contains("exceeds the device maximum")
            .is_none(),
        "DSD128 plays on DAC A"
    );

    select_device(&mut f, "DAC A", "DAC B");
    f.hover_long(Role::ListItem, "Tone 128");
    f.harness
        .get_by_label_contains("DAC B: DSD128 exceeds the device maximum");
}

#[test]
fn select_device_after_fatal_error_keeps_retry_and_goes_idle() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("Blue in Green");
    f.advance(0.4);
    // A fatal error stops the player.
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    select_device(&mut f, "DAC A", "DAC B");
    f.advance(1.0);
    f.harness.get_by_role_and_label(Role::Button, "Retry");
    assert_eq!(f.harness.state().now_playing().badge, Badge::Idle);
    f.harness.step();
    let d = repaint_delay(&f.harness);
    assert!(d > Duration::from_secs(1), "{d:?}");
}

#[test]
fn device_list_switches_device() {
    let mut f = library();
    tab(&mut f, "Albums");
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    // Opening the list lists the devices again (one may have been plugged in).
    assert_eq!(f.last_sent(), Some(PlayerCommand::RefreshDevices));
    f.harness
        .get_all_by_role_and_label(Role::Button, "DAC B")
        .last()
        .unwrap()
        .click();
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SelectDevice {
            id: DeviceId("dac-b".into())
        })
    );
    assert_eq!(f.harness.state().prefs().device.as_deref(), Some("dac-b"));
    assert_eq!(
        Prefs::load(&f.prefs_path()).device.as_deref(),
        Some("dac-b")
    );
    // Selecting closes the list.
    assert!(f.harness.query_by_label("Device capabilities…").is_none());
}

#[test]
fn device_list_has_no_table_and_links_to_settings() {
    let mut f = library();
    tab(&mut f, "Albums");
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    assert!(f.harness.query_by_label("384").is_none());
    assert!(f.harness.query_by_label("Re-probe").is_none());
    f.harness.get_by_label("Device capabilities…").click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Settings);
    assert!(f.harness.query_by_label("Device capabilities…").is_none());
}

#[test]
fn saved_device_is_restored_at_startup() {
    let prefs = Prefs {
        device: Some("dac-b".into()),
        ..Prefs::default()
    };
    let mut f = fixture_prefs(
        tracks(),
        demo_devices(),
        vec![PathBuf::from("/music")],
        None,
        Some(prefs),
    );
    f.harness.run();
    tab(&mut f, "Albums");
    assert_eq!(f.player.devices().1, Some(DeviceId("dac-b".into())));
    assert_eq!(
        f.player.sent(),
        vec![PlayerCommand::SelectDevice {
            id: DeviceId("dac-b".into())
        }]
    );
    f.harness.get_by_role_and_label(Role::Button, "DAC B");

    let prefs = Prefs {
        device: Some("gone".into()),
        ..Prefs::default()
    };
    let mut f = fixture_prefs(
        tracks(),
        demo_devices(),
        vec![PathBuf::from("/music")],
        None,
        Some(prefs),
    );
    f.harness.run();
    assert_eq!(f.player.sent(), vec![]);
}

fn dac_b_prefs() -> Prefs {
    Prefs {
        device: Some("dac-b".into()),
        ..Prefs::default()
    }
}

fn dac_b() -> DeviceId {
    DeviceId("dac-b".into())
}

#[test]
fn saved_device_is_restored_when_devices_arrive_late() {
    let mut f = fixture_prefs(
        tracks(),
        Vec::new(),
        vec![PathBuf::from("/music")],
        None,
        Some(dac_b_prefs()),
    );
    f.harness.run();
    assert_eq!(f.last_sent(), None);
    f.player.set_devices(demo_devices());
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SelectDevice { id: dac_b() })
    );
}

#[test]
fn a_late_devices_changed_does_not_undo_the_users_choice() {
    let mut f = fixture_prefs(
        tracks(),
        Vec::new(),
        vec![PathBuf::from("/music")],
        None,
        Some(dac_b_prefs()),
    );
    f.harness.run();
    tab(&mut f, "Albums");
    f.player.set_devices(demo_devices());
    f.harness.run();
    select_device(&mut f, "DAC B", "DAC A");
    let sent = f.player.sent().len();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SelectDevice {
            id: DeviceId("dac-a".into())
        })
    );
    // A DevicesChanged queued before the engine handled the user's choice: the
    // player still reports B.
    f.player.inject(PlayerEvent::DevicesChanged);
    f.harness.run();
    assert_eq!(f.player.sent().len(), sent, "no further commands");
}

#[test]
fn esc_closes_the_device_list() {
    let mut f = library();
    tab(&mut f, "Albums");
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    f.harness.get_by_label("Device capabilities…");
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(f.harness.query_by_label("Device capabilities…").is_none());
}
