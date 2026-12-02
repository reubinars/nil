//! Plugin panels: their elements, plugin tabs and track lists.

use super::*;

/// Shows `elements` as the panel of plugin "dj" and opens its tab.
fn open_panel(f: &mut Fixture, elements: serde_json::Value) {
    f.harness.state_mut().set_panel(
        "dj".into(),
        panel_of(serde_json::json!({ "elements": elements })),
    );
    f.harness.run();
    tab(f, "dj");
}

#[test]
fn each_element_renders() {
    let mut f = library();
    // The spinner repaints forever, which `run` rejects: it joins the panel last.
    open_panel(&mut f, serde_json::json!([]));
    f.harness.state_mut().set_panel(
        "dj".into(),
        panel_of(serde_json::json!({"elements": [
            {"type": "heading", "text": "Big title"},
            {"type": "text", "text": "Some words", "muted": true},
            {"type": "input", "id": "q", "placeholder": "Ask for a mood", "submit_label": "Go"},
            {"type": "button", "id": "b", "label": "Press me"},
            {"type": "button", "id": "d", "label": "Not yet", "enabled": false},
            {"type": "toggle", "id": "t", "label": "Shuffle", "value": true},
            {"type": "progress", "value": 0.5, "label": "Half way"},
            {"type": "progress", "value": null, "label": "Thinking"},
            {"type": "tracks", "items": [{"path": "/m/a.flac", "title": "Song A", "artist": "Band"}]},
            {"type": "row", "children": [{"type": "text", "text": "In a row"}]},
            {"type": "chart", "data": 1},
        ]}),
        ),
    );
    f.harness.run_steps(3);
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Plugin("dj".into())
    );
    for label in [
        "Big title",
        "Some words",
        "Ask for a mood",
        "Go",
        "Press me",
        "Not yet",
        "Shuffle",
        "Thinking",
        "Song A",
        "In a row",
        "unsupported element",
    ] {
        f.harness.get_by_label(label);
    }
}

#[test]
fn input_enter_sends_its_text() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([
            {"type": "input", "id": "q", "placeholder": "Ask", "submit_label": "Go"},
        ]),
    );
    let input = f.harness.get_by_label("Ask");
    input.click();
    input.type_text("sunny");
    f.harness.run();
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "q", "value": "sunny"})
        )]
    );
}

#[test]
fn input_button_sends_its_text() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([
            {"type": "input", "id": "q", "placeholder": "Ask", "submit_label": "Go", "value": "rain"},
        ]),
    );
    f.harness.get_by_role_and_label(Role::Button, "Go").click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "q", "value": "rain"})
        )]
    );
}

#[test]
fn button_click_sends_its_id() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([
            {"type": "button", "id": "go", "label": "Go on"},
            {"type": "button", "id": "no", "label": "Stuck", "enabled": false},
        ]),
    );
    f.harness.get_by_label("Stuck").click();
    f.harness.run();
    assert!(f.harness.state().sent_panel_events().is_empty());
    f.harness
        .get_by_role_and_label(Role::Button, "Go on")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![("dj".to_owned(), serde_json::json!({"id": "go"}))]
    );
}

#[test]
fn toggle_sends_the_new_value() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([{"type": "toggle", "id": "t", "label": "Shuffle", "value": false}]),
    );
    f.harness.get_by_label("Shuffle").click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "t", "value": true})
        )]
    );
}

#[test]
fn toggle_off_sends_false() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([{"type": "toggle", "id": "t", "label": "Shuffle", "value": true}]),
    );
    f.harness.get_by_label("Shuffle").click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "t", "value": false})
        )]
    );
}

fn panel_with_files(f: &mut Fixture) {
    let files = real_files(f, &["a", "b"]);
    let items: Vec<_> = files
        .iter()
        .map(|p| serde_json::json!({"path": p, "title": p.file_stem().unwrap().to_string_lossy()}))
        .collect();
    open_panel(f, serde_json::json!([{"type": "tracks", "items": items}]));
}

#[test]
fn panel_last_track_clears_the_bar() {
    let mut f = library();
    let names: Vec<String> = (1..=30).map(|i| format!("t{i:02}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let files = real_files(&f, &names);
    let items: Vec<_> = files
        .iter()
        .map(|p| serde_json::json!({"path": p, "title": p.file_stem().unwrap().to_string_lossy()}))
        .collect();
    open_panel(
        &mut f,
        serde_json::json!([{"type": "tracks", "items": items}]),
    );
    for _ in 0..10 {
        wheel(&mut f, egui::pos2(640.0, 300.0), -2000.0);
    }
    let last = f
        .harness
        .get_by_role_and_label(Role::ListItem, "t30")
        .rect();
    let bar = f
        .harness
        .get_by_role_and_label(Role::Group, "Now playing")
        .rect();
    assert!(
        last.bottom() <= bar.top(),
        "last track {last:?} under the bar {bar:?}"
    );
}

#[test]
fn plugin_tab_uses_the_manifest_title() {
    let mut f = library();
    let mut dj = info("dj", Status::Running, Consent::default(), vec![]);
    dj.manifest.as_mut().unwrap().title = Some("DJ".into());
    f.harness.state_mut().set_plugin_infos(vec![dj]);
    f.harness.state_mut().set_panel(
        "dj".into(),
        panel_of(serde_json::json!({"elements": [{"type": "text", "text": "hi"}]})),
    );
    f.harness.run();
    assert!(f.harness.query_by_role_and_label(Role::Tab, "dj").is_none());
    tab(&mut f, "DJ");
    f.harness.get_by_label("hi");
}

#[test]
fn a_settings_panel_alone_adds_no_tab() {
    let mut f = library();
    f.harness.state_mut().set_settings_panel(
        "dj".into(),
        Some(panel_of(
            serde_json::json!({"elements": [{"type": "text", "text": "hi"}]}),
        )),
    );
    f.harness.run();
    assert!(f.harness.state().panels().is_empty());
    assert_eq!(f.harness.state().settings_panels().len(), 1);
    assert!(f.harness.query_by_role_and_label(Role::Tab, "dj").is_none());
}

#[test]
fn plugin_tab_shows_its_title_as_heading() {
    let mut f = library();
    open_panel(&mut f, serde_json::json!([{"type": "text", "text": "hi"}]));
    let mut dj = info("dj", Status::Running, Consent::default(), vec![]);
    dj.manifest.as_mut().unwrap().title = Some("DJ".into());
    f.harness.state_mut().set_plugin_infos(vec![dj]);
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Heading, "DJ");
}

#[test]
fn tracks_label_is_shown_uppercased() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([{"type": "tracks", "label": "Mix · 2 tracks", "items": [
            {"path": "/m/a.flac", "title": "Song A"},
        ]}]),
    );
    f.harness.get_by_label("MIX · 2 TRACKS");
}

#[test]
fn panel_track_rows_double_click_to_play() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([{"type": "tracks", "items": [
            {"path": "/music/Miles Davis/Kind of Blue/So What.flac", "title": "So What"},
            {"path": "/music/Miles Davis/Kind of Blue/All Blues.flac", "title": "All Blues"},
        ]}]),
    );
    f.double_click_track("All Blues");
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(items.len(), 2);
            assert_eq!(start, 1);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn panel_tracks_outside_the_library_render() {
    let mut f = library();
    open_panel(
        &mut f,
        serde_json::json!([{"type": "tracks", "items": [
            {"path": "/nowhere/x.flac", "title": "Lost", "duration_s": 61},
        ]}]),
    );
    f.harness.run();
    f.harness.get_by_role_and_label(Role::ListItem, "Lost");
}

#[test]
fn panel_tracks_play_all_acts_in_nil() {
    let mut f = library();
    panel_with_files(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Play all")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(items.len(), 2);
            assert_eq!(start, 0);
            assert_eq!(items[1].title, "b");
        }
        other => panic!("{other:?}"),
    }
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn panel_tracks_double_click_plays_from_the_row() {
    let mut f = library();
    panel_with_files(&mut f);
    f.double_click_track("b");
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(items.len(), 2);
            assert_eq!(start, 1);
        }
        other => panic!("{other:?}"),
    }
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn panel_tracks_queue_all_appends() {
    let mut f = library();
    panel_with_files(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Queue all")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Append { items }) => assert_eq!(items.len(), 2),
        other => panic!("{other:?}"),
    }
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn panel_tracks_save_as_playlist_writes_the_file() {
    let mut f = library();
    panel_with_files(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Save as playlist")
        .click();
    f.harness.run();
    f.harness.get_by_label("Playlist name").type_text("From dj");
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Save")
        .click();
    f.harness.run();
    let text = std::fs::read_to_string(playlists_dir(&f).join("From dj.m3u8")).unwrap();
    assert_eq!(text.matches("#EXTINF").count(), 2);
    assert!(f.harness.query_by_label("Playlist name").is_none());
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn plugin_tab_disappears_with_its_panel() {
    let mut f = library();
    open_panel(&mut f, serde_json::json!([{"type": "text", "text": "hi"}]));
    f.harness.state_mut().remove_panel("dj");
    f.harness.run();
    assert!(f.harness.query_by_role_and_label(Role::Tab, "dj").is_none());
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
    // Back does not land on the vanished page.
    f.harness
        .key_press_modifiers(Modifiers::ALT, egui::Key::ArrowLeft);
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
}

#[test]
fn removing_another_panel_keeps_the_open_page() {
    let mut f = library();
    f.harness.state_mut().set_panel(
        "other".into(),
        panel_of(serde_json::json!({"elements": []})),
    );
    open_panel(&mut f, serde_json::json!([{"type": "text", "text": "hi"}]));
    f.harness.state_mut().remove_panel("other");
    f.harness.run();
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Plugin("dj".into())
    );
    f.harness.get_by_label("hi");
}
