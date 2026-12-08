//! Whole-app UI tests: the real `BpApp` driven through egui_kittest, one module per
//! area of the app.

#[path = "../common/mod.rs"]
mod common;

mod album_page;
mod album_tracks;
mod artists;
mod bar;
mod chrome;
mod devices;
mod dialogs;
mod file_info;
mod harnesses;
mod home;
mod library;
mod media_session;
mod menu_flyout;
mod now_playing;
mod playlist_rows;
mod playlists;
mod plugin_calls;
mod plugin_panels;
mod queue_rows;
mod search;
mod settings;
mod toast;

use std::path::{Path, PathBuf};
use std::time::Duration;

use bp_core::{DeviceId, EngineError, SampleEncoding};
use bp_gui::app::BpApp;
use bp_gui::backend::mock_player::demo_devices;
use bp_gui::backend::{
    AlbumId, LibrarySource, PlayerCommand, PlayerEvent, PlayerHandle, ScanStatus,
};
use bp_gui::media_session::{self as media, Button, Track, Update};
use bp_gui::plugins::consent::Consent;
use bp_gui::plugins::host::{PluginInfo, Status};
use bp_gui::plugins::manifest::Manifest;
use bp_gui::plugins::rpc::{Call, Permission, RpcError};
use bp_gui::prefs::Prefs;
use bp_gui::state::nav::Page;
use bp_gui::state::now_playing::Badge;
use bp_gui::state::selection::ListId;
use common::*;
use egui::{Modifiers, PointerButton, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

// Helpers used by more than one area.

fn wheel(f: &mut Fixture, at: egui::Pos2, dy: f32) {
    let events = &mut f.harness.input_mut().events;
    events.push(egui::Event::PointerMoved(at));
    events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, dy),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::default(),
        source: egui::MouseWheelSource::Wheel,
    });
    f.harness.run();
}

fn tab(f: &mut Fixture, label: &str) {
    f.harness.get_by_role_and_label(Role::Tab, label).click();
    f.harness.run();
}

fn repaint_delay(h: &Harness<'static, BpApp>) -> Duration {
    h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

/// Plays Kind of Blue from "So What" and opens the now-playing view.
fn open_now_playing(f: &mut Fixture) {
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
}

fn rearranges(f: &Fixture) -> Vec<PlayerCommand> {
    f.player
        .sent()
        .into_iter()
        .filter(|c| matches!(c, PlayerCommand::Rearrange { .. }))
        .collect()
}

fn album_id(f: &Fixture, title: &str) -> AlbumId {
    f.lib
        .albums(None)
        .into_iter()
        .find(|a| a.title == title)
        .unwrap()
        .id
}

fn album_selection(f: &Fixture, title: &str) -> Vec<usize> {
    let id = album_id(f, title);
    let n = f.lib.tracks(id).len();
    let shown: Vec<usize> = (0..n).collect();
    f.harness
        .state()
        .selection()
        .rows(&ListId::Album(id), &shown)
}

fn select_device(f: &mut Fixture, current: &str, name: &str) {
    f.harness
        .get_by_role_and_label(Role::Button, current)
        .click();
    f.harness.run();
    // With the list open, the target is the row, not the bar button. Selecting closes
    // the list.
    f.harness
        .get_all_by_role_and_label(Role::Button, name)
        .last()
        .unwrap()
        .click();
    f.harness.run();
}

fn playlists_dir(f: &Fixture) -> PathBuf {
    f.dir.path().join("playlists")
}

/// Creates empty files `name.flac` in the fixture's temp dir and returns their paths.
fn real_files(f: &Fixture, names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| {
            let p = f.dir.path().join(format!("{n}.flac"));
            std::fs::write(&p, b"").unwrap();
            p
        })
        .collect()
}

fn save_playlist(f: &Fixture, name: &str, paths: &[PathBuf]) {
    let entries: Vec<_> = paths
        .iter()
        .map(|p| bp_gui::playlists::Entry {
            path: p.clone(),
            title: p.file_stem().map(|s| s.to_string_lossy().into_owned()),
            artist: None,
            duration_s: Some(60),
        })
        .collect();
    bp_gui::playlists::save(&playlists_dir(f), name, &entries).unwrap();
}

fn open_playlist(f: &mut Fixture, name: &str) {
    tab(f, "Playlists");
    f.harness.get_by_role_and_label(Role::Button, name).click();
    f.harness.run();
}

fn panel_of(v: serde_json::Value) -> bp_gui::plugins::panel::Panel {
    bp_gui::plugins::panel::parse(&v).unwrap()
}

fn info(folder: &str, status: Status, consent: Consent, perms: Vec<Permission>) -> PluginInfo {
    PluginInfo {
        folder: folder.into(),
        manifest: Some(Manifest {
            name: folder.into(),
            version: "0.2".into(),
            description: format!("{folder} does things"),
            api_version: 1,
            command: vec!["x".into()],
            permissions: perms,
            title: None,
        }),
        consent,
        status,
        stderr_tail: Vec::new(),
    }
}

/// Saves "Mix" with one real file and returns its path.
fn mix_with_one_file(f: &Fixture) -> Vec<PathBuf> {
    let files = real_files(f, &["a"]);
    save_playlist(f, "Mix", &files);
    files
}

fn mix_paths(f: &Fixture) -> Vec<PathBuf> {
    bp_gui::playlists::read(&playlists_dir(f), "Mix")
        .unwrap()
        .into_iter()
        .map(|e| e.path)
        .collect()
}

const ALBUM_MENU: [&str; 5] = [
    "Play album",
    "Add album to queue",
    "Add to playlist",
    "Go to artist",
    "File info",
];

const PLAYING_NOW: &str = "Playing now · changes apply next time you play it.";

/// The player pill.
fn pill(f: &Fixture) -> egui::Rect {
    f.harness
        .get_by_role_and_label(Role::Group, "Now playing")
        .rect()
}

/// Whether the pill shows the line `label`.
fn in_pill(f: &Fixture, label: &str) -> bool {
    let pill = pill(f);
    f.harness
        .query_all_by_label(label)
        .any(|n| pill.contains_rect(n.rect()))
}

fn row_rect(f: &Fixture, title: &str) -> egui::Rect {
    f.harness
        .get_by_role_and_label(Role::ListItem, title)
        .rect()
}

fn pointer(f: &mut Fixture, pos: egui::Pos2, pressed: Option<bool>) {
    let events = &mut f.harness.input_mut().events;
    events.push(egui::Event::PointerMoved(pos));
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        });
    }
    f.harness.run();
}

/// Presses on the row titled `title` and moves, in steps past the drag threshold, to
/// `to`, holding the button.
fn press_and_move(f: &mut Fixture, title: &str, to: egui::Pos2) {
    let start = row_rect(f, title).center();
    press_at_and_move(f, start, to);
}

/// Presses at `start` and moves, in steps past the drag threshold, to `to`, holding the
/// button.
fn press_at_and_move(f: &mut Fixture, start: egui::Pos2, to: egui::Pos2) {
    pointer(f, start, None);
    pointer(f, start, Some(true));
    for k in 1..=4 {
        let t = k as f32 / 4.0;
        pointer(f, start + (to - start) * t, None);
    }
}

fn drag_row(f: &mut Fixture, title: &str, to: egui::Pos2) {
    press_and_move(f, title, to);
    pointer(f, to, Some(false));
    f.harness.run();
}

/// A point just inside the top of row `title`: the gap above it.
fn above(f: &Fixture, title: &str) -> egui::Pos2 {
    let r = row_rect(f, title);
    egui::pos2(r.center().x, r.top() + 4.0)
}

fn queue_rows(f: &Fixture) -> Vec<usize> {
    let shown: Vec<usize> = (0..16).collect();
    f.harness.state().selection().rows(&ListId::Queue, &shown)
}

/// The play queue's titles, in order.
fn queue_titles(f: &Fixture) -> Vec<String> {
    f.harness
        .state()
        .now_playing()
        .queue()
        .iter()
        .map(|i| i.title.clone())
        .collect()
}

/// The newest toast's text. Toasts are the only nodes with `Role::Status`, oldest first.
fn newest_toast(f: &Fixture) -> Option<String> {
    f.harness
        .query_all_by(|n| n.role() == Role::Status)
        .last()
        .and_then(|n| n.accesskit_node().label())
}
