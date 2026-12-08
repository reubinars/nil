//! Pixel snapshots of the main views. Baselines are generated on Windows:
//! `UPDATE_SNAPSHOTS=1 cargo test -p bp-gui --features snapshots --test snapshots`.
//! On Windows add `-- --test-threads=1`: harnesses running in parallel crash in the
//! GPU stack.
#![cfg(feature = "snapshots")]

mod common;

use std::path::PathBuf;

use bp_core::EngineError;
use bp_gui::backend::{LibrarySource, PlayerEvent};
use common::*;
use egui::Role;
use egui_kittest::kittest::Queryable;

/// Compares the frame with its baseline, after checking that it is on the pixel grid.
fn snapshot(f: &mut common::Fixture, name: &str) {
    assert_on_pixel_grid(&f.harness);
    f.harness.snapshot(name);
}

#[test]
fn grid() {
    let mut f = library();
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Tab, "Albums").click();
    f.harness.run();
    snapshot(&mut f, "grid");
}

#[test]
fn home() {
    let mut f = library();
    f.harness.run();
    snapshot(&mut f, "home");
}

/// Home led by the playing album: the lead block over Recently added, no pill.
#[test]
fn home_playing() {
    let mut f = library();
    play_on_home(&mut f);
    snapshot(&mut f, "home_playing");
}

/// Plays Kid A 80 s in, then opens Home.
fn play_on_home(f: &mut common::Fixture) {
    f.open_album("Kid A");
    f.double_click_track("Everything in Its Right Place");
    f.advance(80.0);
    // The mock writes audio as its clock moves.
    f.advance(0.2);
    f.harness.get_by_role_and_label(Role::Tab, "Home").click();
    f.harness.run();
}

/// The library with Miles Davis on three albums, so his tile is a mosaic and his
/// page fans three covers.
fn three_by_miles(size: egui::Vec2) -> common::Fixture {
    let mut t = tracks();
    t.push(st(
        "Miles Davis",
        "Sketches of Spain",
        "Concierto de Aranjuez",
        1,
    ));
    t.push(st("Miles Davis", "Bitches Brew", "Pharaoh's Dance", 1));
    let mut f = fixture_sized(t, size, false);
    f.harness.run();
    f
}

fn open_miles(f: &mut common::Fixture) {
    f.harness
        .get_by_role_and_label(Role::Tab, "Artists")
        .click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Miles Davis")
        .click();
    f.harness.run();
}

#[test]
fn artist_page() {
    let mut f = three_by_miles(egui::vec2(1280.0, 800.0));
    open_miles(&mut f);
    f.harness.snapshot("artist_page");
}

#[test]
fn artist_page_640() {
    let mut f = three_by_miles(egui::vec2(640.0, 800.0));
    open_miles(&mut f);
    f.harness.snapshot("artist_page_640");
}

#[test]
fn artists_page_640() {
    let mut f = three_by_miles(egui::vec2(640.0, 800.0));
    f.harness
        .get_by_role_and_label(Role::Tab, "Artists")
        .click();
    f.harness.run();
    f.harness.snapshot("artists_page_640");
}

#[test]
fn artists_page() {
    let mut f = library();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Tab, "Artists")
        .click();
    f.harness.run();
    snapshot(&mut f, "artists_page");
}

#[test]
fn grid_under_the_bar() {
    let many: Vec<_> = (1..=24)
        .map(|i| st(&format!("Artist {i:02}"), &format!("Album {i:02}"), "t", 1))
        .collect();
    let mut f = fixture_with(many, vec![PathBuf::from("/music")], None);
    f.harness.run();
    // Home has no pill: Back returns to Albums.
    f.harness.get_by_role_and_label(Role::Tab, "Albums").click();
    f.harness.run();
    f.open_album("Album 01");
    f.double_click_track("t");
    f.advance(30.0);
    // The mock writes audio as its clock moves.
    f.advance(0.2);
    f.harness.get_by_label("Back").click();
    f.harness.run();
    snapshot(&mut f, "grid_under_the_bar");
}

#[test]
fn album_page() {
    let mut f = library();
    f.open_album("Kind of Blue");
    snapshot(&mut f, "album_page");
}

#[test]
fn context_menu() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    snapshot(&mut f, "context_menu");
}

#[test]
fn settings() {
    let mut f = library();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    snapshot(&mut f, "settings");
}

#[test]
fn device_list() {
    let mut f = library();
    // Home has no pill, so the device button is on the other pages.
    f.harness.get_by_role_and_label(Role::Tab, "Albums").click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    snapshot(&mut f, "device_list");
}

#[test]
fn playing_bar() {
    let mut f = library();
    f.open_album("Kid A");
    f.double_click_track("Everything in Its Right Place");
    f.advance(80.0);
    // The mock writes audio as its clock moves.
    f.advance(0.2);
    snapshot(&mut f, "playing_bar");
}

/// The device list over a playing track: the badge and the signal path first.
#[test]
fn device_list_playing() {
    let mut f = library();
    f.open_album("Kid A");
    f.double_click_track("Everything in Its Right Place");
    f.advance(0.4);
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    snapshot(&mut f, "device_list_playing");
}

/// Plays Freddie Freeloader with a cover and opens Now Playing, letting the cover land.
fn open_now_playing(f: &mut common::Fixture) {
    let kob = f
        .lib
        .albums(None)
        .into_iter()
        .find(|a| a.title == "Kind of Blue")
        .unwrap()
        .id;
    let img = image::RgbaImage::from_fn(64, 64, |x, y| {
        image::Rgba([0xD7 - (x + y) as u8 / 2, 0x26, 0x3D, 255])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    img.write_to(&mut png, image::ImageFormat::Png).unwrap();
    f.lib.set_art(kob, png.into_inner());
    // A rescan picks the cover up.
    f.lib
        .set_scan_status(bp_gui::backend::ScanStatus::Scanning { done: 0, total: 1 });
    f.harness.run();
    f.lib
        .set_scan_status(bp_gui::backend::ScanStatus::Done { unreadable: 0 });
    f.harness.run();
    f.open_album("Kind of Blue");
    f.double_click_track("Freddie Freeloader");
    f.advance(50.0);
    // The mock writes audio as its clock moves.
    f.advance(0.2);
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    settle(f);
}

/// Runs frames in real time, so the motion finishes.
fn settle(f: &mut common::Fixture) {
    for _ in 0..50 {
        f.harness.run();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Up next open beside the stage.
#[test]
fn now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    snapshot(&mut f, "now_playing");
}

/// At 640 px Up next starts closed and the stage has the window.
#[test]
fn now_playing_640() {
    let mut f = narrow();
    f.harness.run();
    open_now_playing(&mut f);
    snapshot(&mut f, "now_playing_640");
}

/// At 640 px Up next slides over the stage behind a scrim.
#[test]
fn now_playing_up_next_640() {
    let mut f = narrow();
    f.harness.run();
    open_now_playing(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Up next")
        .click();
    settle(&mut f);
    snapshot(&mut f, "now_playing_up_next_640");
}

#[test]
fn fatal_error_bar() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("Blue in Green");
    f.advance(0.4);
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    snapshot(&mut f, "fatal_error_bar");
}

#[test]
fn first_run() {
    let mut f = fixture(Vec::<PathBuf>::new(), None);
    f.harness.run();
    snapshot(&mut f, "first_run");
}

/// Saves three playlists into `f`'s folder: "Late night", whose library tracks from
/// three albums give its mosaic (their files are not on disk, so its rows are the two
/// real files after them); "Road trip", one album; and "夜のドライブ", empty.
fn save_playlists(f: &common::Fixture) {
    let real: Vec<_> = ["a", "b"]
        .iter()
        .map(|n| {
            let p = f.dir.path().join(format!("{n}.flac"));
            std::fs::write(&p, b"").unwrap();
            bp_gui::playlists::Entry {
                path: p,
                title: Some(format!("Track {n}")),
                artist: Some("Someone".into()),
                duration_s: Some(60),
            }
        })
        .collect();
    let library = |artist: &str, album: &str, title: &str| bp_gui::playlists::Entry {
        path: PathBuf::from(format!("/music/{artist}/{album}/{title}.flac")),
        title: Some(title.into()),
        artist: Some(artist.into()),
        duration_s: Some(300),
    };
    let mut late = vec![
        library("Miles Davis", "Kind of Blue", "So What"),
        library("Radiohead", "Kid A", "Everything in Its Right Place"),
        library("Test Artist", "Test Tones", "Tone 256"),
    ];
    late.extend(real);
    let dir = f.dir.path().join("playlists");
    bp_gui::playlists::save(&dir, "Late night", &late).unwrap();
    let road = [library("Miles Davis", "Kind of Blue", "Blue in Green")];
    bp_gui::playlists::save(&dir, "Road trip", &road).unwrap();
    bp_gui::playlists::save(&dir, "夜のドライブ", &[]).unwrap();
}

fn open_playlists(f: &mut common::Fixture) {
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Tab, "Playlists")
        .click();
    f.harness.run();
}

fn open_late_night(f: &mut common::Fixture) {
    open_playlists(f);
    f.harness
        .get_by_role_and_label(Role::Button, "Late night")
        .click();
    f.harness.run();
}

/// The cover grid: the New playlist tile, then mosaics of three, one and no covers.
#[test]
fn playlists_page() {
    let mut f = library();
    save_playlists(&f);
    open_playlists(&mut f);
    snapshot(&mut f, "playlists_page");
}

/// File info for a track whose size the library knows: every row, the path in mono.
fn open_file_info(f: &mut common::Fixture) {
    f.lib.set_file_size(
        PathBuf::from("/music/Miles Davis/Kind of Blue/So What.flac"),
        31_457_280,
    );
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    f.harness.run();
}

#[test]
fn file_info() {
    let mut f = library();
    open_file_info(&mut f);
    snapshot(&mut f, "file_info");
}

#[test]
fn file_info_640() {
    let mut f = narrow();
    f.harness.run();
    open_file_info(&mut f);
    snapshot(&mut f, "file_info_640");
}

/// A playlist laid out as an album: its mosaic beside the rows.
#[test]
fn playlist_page() {
    let mut f = library();
    save_playlists(&f);
    open_late_night(&mut f);
    snapshot(&mut f, "playlist_page");
}

/// The shared dialog style, on Rename: a card over the dimmed window, with the
/// buttons in a footer.
#[test]
fn rename_playlist_dialog() {
    let mut f = library();
    save_playlists(&f);
    open_late_night(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "More options for Late night")
        .click();
    f.harness.run();
    f.menu_item("Rename…");
    snapshot(&mut f, "rename_playlist_dialog");
}

/// nil-dj's tab in state `name` as plugin "dj"'s panel, its tab open, in a window of
/// `size`.
fn nil_dj_page(name: &str, size: egui::Vec2) -> common::Fixture {
    let mut f = fixture_sized(tracks(), size, false);
    let panel = bp_gui::plugins::panel::parse(&nil_dj(name)).unwrap();
    f.harness.state_mut().set_panel("dj".into(), panel);
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Tab, "dj").click();
    f.harness.run();
    f
}

/// nil-dj's result: the prompt first, its pills, then the playlist block with its
/// mosaic, buttons and rows. Tall, so the block shows.
#[test]
fn plugin_page() {
    let mut f = nil_dj_page("ready", egui::vec2(1280.0, 1200.0));
    snapshot(&mut f, "plugin_page");
}

/// At 640 px, with Radio on: the accent pill with its "On" chip, and the block's cover
/// beside its info over the rows.
#[test]
fn plugin_page_640() {
    let mut f = nil_dj_page("ready-radio", egui::vec2(640.0, 1200.0));
    snapshot(&mut f, "plugin_page_640");
}

/// Not indexed: where to index, centred under the pills.
#[test]
fn plugin_page_not_indexed() {
    let mut f = nil_dj_page("not-indexed", egui::vec2(1280.0, 800.0));
    snapshot(&mut f, "plugin_page_not_indexed");
}

/// nil-dj's settings elements shown as a tab: with no input, a stack in the new style.
#[test]
fn plugin_page_stack() {
    let mut f = nil_dj_page("settings", egui::vec2(1280.0, 800.0));
    snapshot(&mut f, "plugin_page_stack");
}

#[test]
fn plugins_page() {
    use bp_gui::plugins::consent::Consent;
    use bp_gui::plugins::host::{PluginInfo, Status};
    use bp_gui::plugins::manifest::Manifest;
    use bp_gui::plugins::rpc::Permission;

    let all = vec![
        Permission::Playback,
        Permission::Library,
        Permission::Playlists,
    ];
    let manifest = |name: &str, description: &str| Manifest {
        name: name.into(),
        version: "0.3.1".into(),
        description: description.into(),
        api_version: 1,
        command: vec!["python".into(), "main.py".into()],
        permissions: all.clone(),
        title: None,
    };
    let on = Consent {
        enabled: true,
        granted: all.clone(),
    };
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 1700.0), false);
    f.harness.state_mut().set_plugin_infos(vec![
        PluginInfo {
            folder: "nil-dj".into(),
            manifest: Some(manifest("nil-dj", "Builds playlists from a mood")),
            consent: on.clone(),
            status: Status::Running,
            stderr_tail: Vec::new(),
        },
        PluginInfo {
            folder: "scrobbler".into(),
            manifest: Some(manifest("scrobbler", "Reports what you play")),
            consent: on,
            status: Status::Crashed {
                reason: "exited with code 1".into(),
            },
            stderr_tail: vec![
                "Traceback (most recent call last):".into(),
                "  File \"main.py\", line 12, in <module>".into(),
                "ConnectionError: no network".into(),
            ],
        },
        PluginInfo {
            folder: "broken".into(),
            manifest: None,
            consent: Consent::default(),
            status: Status::InvalidManifest("missing field `command`".into()),
            stderr_tail: Vec::new(),
        },
    ]);
    let settings = bp_gui::plugins::panel::parse(&serde_json::json!({"elements": [
        {"type": "text", "text": "2,890 tracks indexed"},
        {"type": "progress", "value": 0.4, "label": "Indexing new tracks"},
        {"type": "row", "children": [
            {"type": "button", "id": "index", "label": "Update index"},
        ]},
    ]}))
    .unwrap();
    f.harness
        .state_mut()
        .set_settings_panel("nil-dj".into(), Some(settings));
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Tab, "Plugins")
        .click();
    f.harness.run();
    snapshot(&mut f, "plugins_page");
}

/// The main pages at 640 px, where the gutter and the fluid titles sit at their
/// smallest, on the drawn Mica.
fn narrow() -> common::Fixture {
    fixture_sized(tracks(), egui::vec2(640.0, 800.0), false)
}

#[test]
fn home_640() {
    let mut f = narrow();
    f.harness.run();
    snapshot(&mut f, "home_640");
}

#[test]
fn home_playing_640() {
    let mut f = narrow();
    f.harness.run();
    play_on_home(&mut f);
    snapshot(&mut f, "home_playing_640");
}

#[test]
fn grid_640() {
    let mut f = narrow();
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Tab, "Albums").click();
    f.harness.run();
    snapshot(&mut f, "grid_640");
}

/// The pill at 640 px: a Medium window, so the seek line has no times.
#[test]
fn playing_bar_640() {
    let mut f = narrow();
    f.harness.run();
    f.open_album("Kid A");
    f.double_click_track("Everything in Its Right Place");
    f.advance(80.0);
    f.advance(0.2);
    snapshot(&mut f, "playing_bar_640");
}

#[test]
fn album_page_640() {
    let mut f = narrow();
    f.harness.run();
    f.open_album("Kind of Blue");
    snapshot(&mut f, "album_page_640");
}

#[test]
fn playlists_page_640() {
    let mut f = narrow();
    save_playlists(&f);
    open_playlists(&mut f);
    snapshot(&mut f, "playlists_page_640");
}

/// At Medium the mosaic sits above the rows.
#[test]
fn playlist_page_640() {
    let mut f = narrow();
    save_playlists(&f);
    open_late_night(&mut f);
    snapshot(&mut f, "playlist_page_640");
}

#[test]
fn settings_640() {
    let mut f = narrow();
    f.harness.run();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    snapshot(&mut f, "settings_640");
}

/// Two toasts above the bar: the player's skip, and below it a playlist remove that
/// offers Undo.
#[test]
fn toasts() {
    let mut f = library();
    let files: Vec<_> = ["a", "b"]
        .iter()
        .map(|n| {
            let p = f.dir.path().join(format!("{n}.flac"));
            std::fs::write(&p, b"").unwrap();
            bp_gui::playlists::Entry {
                path: p,
                title: Some(format!("Track {n}")),
                artist: None,
                duration_s: Some(60),
            }
        })
        .collect();
    bp_gui::playlists::save(&f.dir.path().join("playlists"), "Mix", &files).unwrap();
    f.open_album("Test Tones");
    f.double_click_track("Tone 256");
    f.advance(0.4);
    f.harness
        .get_by_role_and_label(Role::Tab, "Playlists")
        .click();
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Button, "Mix").click();
    f.harness.run();
    f.right_click_track("Track a");
    f.menu_item("Remove from playlist");
    f.harness.run();
    snapshot(&mut f, "toasts");
}

/// The player's skip toast at 640 px.
#[test]
fn toast_640() {
    let mut f = narrow();
    f.harness.run();
    f.open_album("Test Tones");
    f.double_click_track("Tone 256");
    f.advance(0.4);
    snapshot(&mut f, "toast_640");
}

/// Types "blue" in the title bar's search field and moves to the first suggestion.
fn suggest(f: &mut common::Fixture) {
    f.harness.run();
    f.harness.get_by_label("Search").focus();
    f.harness.run();
    f.harness.get_by_label("Search").type_text("blue");
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
}

#[test]
fn search_suggestions() {
    let mut f = library();
    suggest(&mut f);
    f.harness.snapshot("search_suggestions");
}

#[test]
fn search_suggestions_640() {
    let mut f = narrow();
    suggest(&mut f);
    f.harness.snapshot("search_suggestions_640");
}

/// The results for "blue" on the All tab.
fn results(f: &mut common::Fixture) {
    suggest(f);
    // Up past the first row leaves none selected, so Enter opens the results.
    f.harness.key_press(egui::Key::ArrowUp);
    f.harness.run();
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
}

#[test]
fn search_results() {
    let mut f = library();
    results(&mut f);
    f.harness.snapshot("search_results");
}

#[test]
fn search_results_640() {
    let mut f = narrow();
    results(&mut f);
    f.harness.snapshot("search_results_640");
}
