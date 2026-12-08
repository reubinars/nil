//! The Settings page: audio, library folders, the data folder and plugins.

use bp_gui::views::settings::SettingsAction;

use super::*;

#[test]
fn settings_page_shows_capabilities_and_reprobes() {
    let mut f = library();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Heading, "Audio");
    f.harness.get_by_label("Output device");
    // DAC A's table: 384 kHz and DSD256 are there.
    f.harness.get_by_label("384");
    f.harness.get_by_label("DSD256");
    f.harness.get_by_label("Re-probe").click();
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Reprobe {
            id: DeviceId("dac-a".into())
        })
    );
}

#[test]
fn settings_dop_switch_asks_before_turning_on() {
    let mut f = library();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    let dac_a = || DeviceId("dac-a".into());
    let toggled = |f: &Fixture| {
        f.harness
            .get_by_label("DSD over PCM (DoP)")
            .accesskit_node()
            .toggled()
    };
    assert_eq!(toggled(&f), Some(egui::accesskit::Toggled::True));
    // Turning it off needs no question.
    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SetDop {
            id: dac_a(),
            enabled: false
        })
    );
    f.harness.run();
    assert_eq!(toggled(&f), Some(egui::accesskit::Toggled::False));

    // Turning it on warns first; Cancel sends nothing.
    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    f.harness.get_by_label("Turn on DoP for DAC A?");
    f.harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    f.harness.run();
    assert!(f.harness.query_by_label("Turn on DoP for DAC A?").is_none());
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SetDop {
            id: dac_a(),
            enabled: false
        })
    );
    assert_eq!(toggled(&f), Some(egui::accesskit::Toggled::False));

    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Turn on")
        .click();
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SetDop {
            id: dac_a(),
            enabled: true
        })
    );
    f.harness.run();
    assert_eq!(toggled(&f), Some(egui::accesskit::Toggled::True));
}

#[test]
fn settings_output_dropdown_selects_device() {
    let mut f = library();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    f.harness.get_by_label("Output device").click();
    f.harness.run();
    f.harness.get_all_by_label("DAC B").last().unwrap().click();
    f.harness.run();
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::SelectDevice {
            id: DeviceId("dac-b".into())
        })
    );
    assert_eq!(f.harness.state().prefs().device.as_deref(), Some("dac-b"));
    // The table now shows DAC B, which tops out at 192 kHz.
    assert!(f.harness.query_by_label("384").is_none());
    f.harness.get_by_label("192");
}

/// Whether the side nav shows `category` as the current one.
fn current_category(f: &Fixture, category: &str) -> bool {
    f.harness
        .get_by_role_and_label(Role::Tab, category)
        .accesskit_node()
        .toggled()
        == Some(egui::accesskit::Toggled::True)
}

#[test]
fn the_side_nav_switches_categories_by_click() {
    let mut f = library();
    open_settings(&mut f);
    assert!(current_category(&f, "Audio"));
    f.harness.get_by_label("Output device");
    f.harness
        .get_by_role_and_label(Role::Tab, "Library")
        .click();
    f.harness.run();
    assert!(current_category(&f, "Library"));
    f.harness.get_by_role_and_label(Role::Heading, "Library");
    f.harness.get_by_label("Add folder…");
    assert!(f.harness.query_by_label("Output device").is_none());
    f.harness
        .get_by_role_and_label(Role::Tab, "Plugins")
        .click();
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Link, "Plugin API");
    f.harness.get_by_role_and_label(Role::Tab, "About").click();
    f.harness.run();
    f.harness
        .get_by_label(&format!("nil {}", env!("CARGO_PKG_VERSION")));
}

#[test]
fn up_and_down_on_the_side_nav_move_between_categories() {
    let mut f = library();
    open_settings(&mut f);
    f.harness.get_by_role_and_label(Role::Tab, "Audio").focus();
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
    assert!(current_category(&f, "Library"));
    assert!(
        f.harness
            .get_by_role_and_label(Role::Tab, "Library")
            .is_focused()
    );
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
    assert!(current_category(&f, "Plugins"));
    f.harness.key_press(egui::Key::ArrowUp);
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowUp);
    f.harness.run();
    assert!(current_category(&f, "Audio"));
    // Up from the first wraps to the last.
    f.harness.key_press(egui::Key::ArrowUp);
    f.harness.run();
    assert!(current_category(&f, "About"));
}

#[test]
fn at_medium_the_side_nav_keeps_its_labels_for_screen_readers() {
    let mut f = fixture_sized(tracks(), egui::vec2(640.0, 900.0), false);
    open_settings(&mut f);
    f.harness
        .get_by_role_and_label(Role::Tab, "Plugins")
        .click();
    f.harness.run();
    assert!(current_category(&f, "Plugins"));
}

#[test]
fn turning_animation_effects_off_in_about_turns_motion_off() {
    let mut f = library();
    open_settings_at(&mut f, "About");
    assert!(!bp_gui::theme::motion_off(&f.harness.ctx));
    let switch = f.harness.get_by_label("Animation effects");
    assert_eq!(
        switch.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    switch.click();
    f.harness.run();
    assert!(bp_gui::theme::motion_off(&f.harness.ctx));
    assert_eq!(f.harness.state().prefs().motion_off, Some(true));
    f.harness.get_by_label("Animation effects").click();
    f.harness.run();
    assert!(!bp_gui::theme::motion_off(&f.harness.ctx));
}

// Settings page through the shell: the Library card drawn from the model's Data, and
// its buttons sent to the model.

/// A window on the Settings page of a library with `folders` and no albums, whose
/// folder picker answers `picked`. No albums, so no art loads ask for repaints.
fn settings_fixture(folders: Vec<PathBuf>, picked: Option<PathBuf>) -> Fixture {
    let mut f = fixture_with(Vec::new(), folders, picked);
    f.harness.run();
    open_settings_at(&mut f, "Library");
    f
}

fn no_devices() -> bp_gui::views::settings::SettingsData<'static> {
    bp_gui::views::settings::SettingsData {
        devices: &[],
        selected: None,
        table: None,
        home: Path::new("/nil"),
        home_note: None,
        logs_dir: Path::new("/nil/data/logs"),
        plugins: &[],
        plugin_error: None,
        plugin_panels: &NO_PANELS,
        size_class: bp_gui::state::size_class::SizeClass::Expanded,
        category: bp_gui::state::settings_category::SettingsCategory::Audio,
        motion_off: false,
    }
}

static NO_PANELS: std::collections::BTreeMap<String, bp_gui::plugins::panel::Panel> =
    std::collections::BTreeMap::new();

/// A harness with the app's theme, whose fonts the views name.
fn themed() -> egui_kittest::HarnessBuilder {
    harness().with_context_setup(bp_gui::theme::apply)
}

#[test]
fn settings_lists_missing_folder() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    let f = settings_fixture(vec![dir.path().to_path_buf(), gone.clone()], None);
    f.harness.get_by_label(&gone.display().to_string());
    f.harness.get_by_label(&dir.path().display().to_string());
    assert_eq!(f.harness.get_all_by_label("(missing)").count(), 1);
    assert_eq!(f.harness.get_all_by_label("Remove").count(), 2);
}

#[test]
fn settings_add_remove_rescan() {
    let dir = tempfile::tempdir().unwrap();
    let music = PathBuf::from("/music");
    let mut f = settings_fixture(vec![music.clone()], Some(dir.path().to_path_buf()));
    f.harness.get_by_label("Add folder…").click();
    f.harness.run();
    assert_eq!(f.lib.folders(), vec![music, dir.path().to_path_buf()]);
    f.harness.get_by_label("Rescan").click();
    f.harness.run();
    assert_eq!(f.lib.rescan_count(), 1);
    f.harness.get_all_by_label("Remove").next().unwrap().click();
    f.harness.run();
    assert_eq!(f.lib.folders(), vec![dir.path().to_path_buf()]);
}

#[test]
fn settings_cancelled_picker_adds_nothing() {
    let mut f = settings_fixture(vec![PathBuf::from("/music")], None);
    f.harness.get_by_label("Add folder…").click();
    f.harness.run();
    assert_eq!(f.lib.folders(), vec![PathBuf::from("/music")]);
}

#[test]
fn settings_reports_unreadable() {
    let mut f = settings_fixture(vec![PathBuf::from("/music")], None);
    f.lib.set_scan_status(ScanStatus::Done { unreadable: 3 });
    f.harness.run();
    f.harness.get_by_label("3 files couldn't be read");
}

#[test]
fn settings_lists_unreadable_files() {
    let mut f = settings_fixture(vec![PathBuf::from("/music")], None);
    f.lib.set_unreadable(vec![
        (
            PathBuf::from("/m/a/x.m4a"),
            "unknown or unsupported file format".into(),
        ),
        (
            PathBuf::from("/m/b/y.flac"),
            "corrupt file: bad header".into(),
        ),
    ]);
    f.lib.set_scan_status(ScanStatus::Done { unreadable: 2 });
    f.harness.run();
    assert!(f.harness.query_by_label("x.m4a").is_none());
    f.harness.get_by_label("2 files couldn't be read").click();
    f.harness.run();
    f.harness.get_by_label("x.m4a");
    f.harness.get_by_label("y.flac");
    f.harness
        .get_by_label_contains("unknown or unsupported file format");
    f.harness.get_by_label_contains("corrupt file: bad header");
}

#[test]
fn settings_disables_rescan_while_scanning() {
    let mut f = settings_fixture(vec![PathBuf::from("/music")], None);
    f.lib
        .set_scan_status(ScanStatus::Scanning { done: 4, total: 9 });
    f.harness.step();
    f.harness.get_by_label("Scanning 4 / 9");
    f.harness.get_by_label("Rescan").click();
    f.harness.step();
    f.harness.step();
    assert_eq!(f.lib.rescan_count(), 0);
}

fn settings_repaint_delay(status: ScanStatus) -> Duration {
    let mut f = settings_fixture(vec![PathBuf::from("/music")], None);
    f.lib.set_scan_status(status);
    f.harness.step();
    f.harness.step();
    repaint_delay(&f.harness)
}

#[test]
fn settings_idle_schedules_no_repaint() {
    let d = settings_repaint_delay(ScanStatus::Done { unreadable: 0 });
    assert!(d > Duration::from_secs(1), "{d:?}");
}

#[test]
fn settings_scanning_repaints_within_250ms() {
    let d = settings_repaint_delay(ScanStatus::Scanning { done: 1, total: 2 });
    assert!(d <= Duration::from_millis(250), "{d:?}");
}

/// A tall window, so every Settings card is on screen.
pub(crate) fn tall() -> egui::Vec2 {
    egui::vec2(1280.0, 2600.0)
}

pub(crate) fn open_settings(f: &mut Fixture) {
    f.harness.get_by_label("Settings").click();
    f.harness.run();
}

/// Opens Settings at `category` of its side nav.
pub(crate) fn open_settings_at(f: &mut Fixture, category: &str) {
    open_settings(f);
    f.harness.get_by_role_and_label(Role::Tab, category).click();
    f.harness.run();
}

#[test]
fn settings_shows_the_data_folder_and_fallback_note() {
    let note = "The program folder is not writable; using the per-user folder.";
    let data = bp_gui::views::settings::SettingsData {
        home: Path::new("/home/me/nil"),
        home_note: Some(note),
        category: bp_gui::state::settings_category::SettingsCategory::About,
        ..no_devices()
    };
    let library = bp_gui::views::settings::LibraryData {
        folders: Vec::new(),
        scan: ScanStatus::Idle,
        unreadable: &[],
    };
    let mut harness = themed()
        .with_size(egui::vec2(1000.0, 900.0))
        .build_ui(|ui| {
            bp_gui::views::settings::view(ui, &data, &library);
        });
    harness.run();
    harness.get_by_label("/home/me/nil");
    harness.get_by_label(note);
    harness.get_by_label("Open folder");
}

#[test]
fn open_folder_asks_to_open_the_data_folder() {
    let mut f = fixture_sized(tracks(), tall(), false);
    open_settings_at(&mut f, "About");
    f.harness.get_by_label("Open folder").click();
    f.harness.run();
    assert_eq!(
        f.harness.state().plugin_actions(),
        vec![SettingsAction::OpenFolder(PathBuf::from("/nil"))]
    );
}

#[test]
fn plugins_section_shows_the_warning_and_each_status() {
    let all = vec![
        Permission::Playback,
        Permission::Library,
        Permission::Playlists,
    ];
    let on = Consent {
        enabled: true,
        granted: all.clone(),
    };
    let mut f = fixture_sized(tracks(), tall(), false);
    f.harness.state_mut().set_plugin_infos(vec![
        info(
            "off",
            Status::Off,
            Consent::default(),
            vec![Permission::Library],
        ),
        info("starting", Status::Starting, on.clone(), vec![]),
        info(
            "running",
            Status::Running,
            on.clone(),
            vec![Permission::Playback],
        ),
        info("old", Status::Incompatible, Consent::default(), vec![]),
        PluginInfo {
            folder: "bad".into(),
            manifest: None,
            consent: Consent::default(),
            status: Status::InvalidManifest("missing field `name`".into()),
            stderr_tail: Vec::new(),
        },
        // Approved before, but the manifest has since asked for more.
        info(
            "grown",
            Status::Off,
            Consent {
                enabled: true,
                granted: vec![Permission::Playback],
            },
            vec![
                Permission::Playback,
                Permission::Library,
                Permission::Playlists,
            ],
        ),
    ]);
    open_settings_at(&mut f, "Plugins");
    f.harness.get_by_label(
        "A plugin is an ordinary program running as you. Permissions limit what it can do \
         through nil, not what it can do on your PC.",
    );
    f.harness.get_by_role_and_label(Role::Link, "Plugin API");
    f.harness.get_by_label("Starting…");
    f.harness.get_by_label("Running");
    f.harness.get_by_label("Incompatible (needs plugin API 1)");
    f.harness
        .get_by_label("Invalid manifest: missing field `name`");
    f.harness
        .get_by_label("Wants new permission: Library, Playlists");
    f.harness
        .get_by_label("Permissions: Playback, Library, Playlists");
    f.harness.get_by_label("Permissions: Playback");
    f.harness.get_by_label("old does things");
}

/// Settings open, with plugin "dj" running and `elements` as its settings panel.
fn settings_with_panel(elements: Option<serde_json::Value>) -> Fixture {
    let mut f = fixture_sized(tracks(), tall(), false);
    let on = Consent {
        enabled: true,
        granted: vec![],
    };
    f.harness
        .state_mut()
        .set_plugin_infos(vec![info("dj", Status::Running, on, vec![])]);
    let panel = elements.map(|e| panel_of(serde_json::json!({ "elements": e })));
    f.harness.state_mut().set_settings_panel("dj".into(), panel);
    open_settings_at(&mut f, "Plugins");
    f
}

#[test]
fn settings_panel_shows_in_the_plugin_entry() {
    let f = settings_with_panel(Some(
        serde_json::json!([{"type": "text", "text": "2,890 tracks indexed"}]),
    ));
    let text = f.harness.get_by_label("2,890 tracks indexed").rect();
    let status = f.harness.get_by_label("Running").rect();
    let restart = f.harness.get_by_label("Restart").rect();
    assert!(status.bottom() <= text.top(), "{status:?} {text:?}");
    assert!(text.bottom() <= restart.top(), "{text:?} {restart:?}");
}

#[test]
fn settings_panel_button_sends_its_place() {
    let mut f = settings_with_panel(Some(serde_json::json!([
        {"type": "button", "id": "index", "label": "Update index"},
    ])));
    f.harness.get_by_label("Update index").click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "index", "place": "settings"})
        )]
    );
    assert!(f.harness.state().plugin_actions().is_empty());
}

#[test]
fn settings_entry_without_a_panel_is_unchanged() {
    let f = settings_with_panel(None);
    f.harness.get_by_label("Restart");
    f.harness.get_by_label("Open log");
    // The plugin's; the data folder's is in About.
    assert_eq!(f.harness.get_all_by_label("Open folder").count(), 1);
    assert!(f.harness.query_by_label("2,890 tracks indexed").is_none());
}

#[test]
fn turning_a_plugin_on_asks_for_its_permissions() {
    let mut f = fixture_with_plugin_sized(&[], tall());
    let toml = f.dir.path().join("data").join("plugins.toml");
    open_settings_at(&mut f, "Plugins");
    let switch = || format!("Enable {PLUGIN}");
    // Turning it off needs no question.
    f.harness.get_by_label(&switch()).click();
    f.harness.run();
    assert!(!consent_of(&toml).enabled);
    let before = std::fs::read_to_string(&toml).unwrap();

    f.harness.get_by_label(&switch()).click();
    f.harness.run();
    f.harness.get_by_label("Turn on p?");
    f.harness.get_by_label("It will be allowed to:");
    // Each permission is listed once in the dialog, besides other places on the page.
    for name in ["Playback", "Library", "Playlists"] {
        assert!(f.harness.get_all_by_label(name).count() >= 1, "{name}");
    }
    assert_eq!(f.harness.get_all_by_label("Playlists").count(), 2);
    f.harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    f.harness.run();
    assert!(f.harness.query_by_label("Allow and turn on").is_none());
    assert_eq!(std::fs::read_to_string(&toml).unwrap(), before);
    assert_eq!(
        f.harness.get_by_label(&switch()).accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False)
    );

    f.harness.get_by_label(&switch()).click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Allow and turn on")
        .click();
    f.harness.run();
    let c = consent_of(&toml);
    assert!(c.enabled);
    assert_eq!(c.granted.len(), 3);
}

fn consent_of(path: &Path) -> Consent {
    bp_gui::plugins::consent::ConsentStore::load(path).get(PLUGIN)
}

#[test]
fn restart_and_open_actions_are_recorded_without_a_host() {
    let mut f = fixture_sized(tracks(), tall(), false);
    f.harness.state_mut().set_plugin_infos(vec![info(
        "dj",
        Status::Running,
        Consent::default(),
        vec![],
    )]);
    open_settings_at(&mut f, "Plugins");
    f.harness.get_by_label("Restart").click();
    f.harness.run();
    f.harness.get_by_label("Open log").click();
    f.harness.run();
    let root = PathBuf::from("/nil");
    assert_eq!(
        f.harness.state().plugin_actions(),
        vec![
            SettingsAction::PluginRestart("dj".into()),
            SettingsAction::OpenFile(
                root.join("data")
                    .join("logs")
                    .join("plugins")
                    .join("dj.log")
            ),
        ]
    );
}

#[test]
fn crashed_plugin_shows_its_stderr_tail() {
    let mut crashed = info(
        "dj",
        Status::Crashed {
            reason: "exited with code 1".into(),
        },
        Consent {
            enabled: true,
            granted: vec![],
        },
        vec![],
    );
    crashed.stderr_tail = vec!["Traceback (most recent call last):".into(), "boom".into()];
    let mut f = fixture_sized(tracks(), tall(), false);
    f.harness.state_mut().set_plugin_infos(vec![crashed]);
    open_settings_at(&mut f, "Plugins");
    f.harness.get_by_label("Crashed: exited with code 1");
    f.harness
        .get_by_label_contains("Traceback (most recent call last):");
    f.harness.get_by_label_contains("boom");
}

#[test]
fn grown_permissions_show_the_switch_off_and_ask_for_the_new_ones() {
    let mut f = fixture_sized(tracks(), tall(), false);
    f.harness.state_mut().set_plugin_infos(vec![info(
        "grown",
        Status::Off,
        Consent {
            enabled: true,
            granted: vec![Permission::Playback],
        },
        vec![Permission::Playback, Permission::Library],
    )]);
    open_settings_at(&mut f, "Plugins");
    let switch = f.harness.get_by_label("Enable grown");
    assert_eq!(
        switch.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False)
    );
    switch.click();
    f.harness.run();
    f.harness.get_by_label("Turn on grown?");
    f.harness.get_by_label("Library (new)");
    assert!(f.harness.query_by_label("Playback (new)").is_none());
    f.harness
        .get_by_role_and_label(Role::Button, "Allow and turn on")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().plugin_actions(),
        vec![SettingsAction::PluginEnable {
            folder: "grown".into(),
            on: true
        }]
    );
}

#[test]
fn a_confirmation_is_dropped_when_its_plugin_vanishes_or_cannot_load() {
    let off = || info("dj", Status::Off, Consent::default(), vec![]);
    for gone in [
        vec![],
        vec![info("dj", Status::Incompatible, Consent::default(), vec![])],
    ] {
        let mut f = fixture_sized(tracks(), tall(), false);
        f.harness.state_mut().set_plugin_infos(vec![off()]);
        open_settings_at(&mut f, "Plugins");
        f.harness.get_by_label("Enable dj").click();
        f.harness.run();
        f.harness.get_by_label("Turn on dj?");
        f.harness.state_mut().set_plugin_infos(gone);
        f.harness.run();
        assert!(f.harness.query_by_label("Turn on dj?").is_none());
        // Back and loadable again: the old question does not come back.
        f.harness.state_mut().set_plugin_infos(vec![off()]);
        f.harness.run();
        assert!(f.harness.query_by_label("Turn on dj?").is_none());
        assert!(f.harness.state().plugin_actions().is_empty());
    }
}

#[test]
fn a_switch_change_that_cannot_be_saved_shows_on_the_row() {
    let mut f = fixture_with_plugin_sized(&[], tall());
    // A folder where the consent file goes makes saving it fail.
    let toml = f.dir.path().join("data").join("plugins.toml");
    std::fs::remove_file(&toml).unwrap();
    std::fs::create_dir_all(toml.join("x")).unwrap();
    open_settings_at(&mut f, "Plugins");
    f.harness.get_by_label(&format!("Enable {PLUGIN}")).click();
    f.harness.run();
    f.harness.get_by_label_contains("Couldn't save the change");
    // The next action clears it.
    f.harness.get_by_label("Restart").click();
    f.harness.run();
    assert!(
        f.harness
            .query_by_label_contains("Couldn't save the change")
            .is_none()
    );
}
