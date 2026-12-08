//! Plugin panels: their elements, plugin tabs and track lists.

use super::*;
use egui::accesskit::Toggled;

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

/// Shows nil-dj's tab in state `name` as the panel of plugin "dj" and opens its tab.
fn open_nil_dj(f: &mut Fixture, name: &str) {
    open_panel(f, nil_dj(name)["elements"].clone());
}

/// As [`open_nil_dj`] in state "ready", each track moved to a file that exists, and
/// scrolled down to the result's buttons, which are under the hero.
fn open_ready_with_files(f: &mut Fixture) {
    let mut v = nil_dj("ready");
    let items = v["elements"][2]["items"].as_array_mut().unwrap();
    let names: Vec<String> = items
        .iter()
        .map(|t| t["title"].as_str().unwrap().to_owned())
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    for (t, p) in items.iter_mut().zip(real_files(f, &names)) {
        t["path"] = serde_json::json!(p);
    }
    open_panel(f, v["elements"].clone());
    wheel(f, egui::pos2(640.0, 400.0), -400.0);
}

#[test]
fn make_sends_the_prompt() {
    let mut f = library();
    open_nil_dj(&mut f, "ready");
    f.harness
        .get_by_role_and_label(Role::Button, "Make")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "prompt", "value": "rainy evening, slow piano"})
        )]
    );
}

#[test]
fn enter_in_the_prompt_sends_it() {
    let mut f = library();
    open_nil_dj(&mut f, "empty");
    let field = f.harness.get_by_label("Describe a playlist…");
    field.click();
    field.type_text("late night jazz");
    f.harness.run();
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "prompt", "value": "late night jazz"})
        )]
    );
}

#[test]
fn the_radio_pill_is_a_switch_that_sends_its_new_value() {
    let mut f = library();
    open_nil_dj(&mut f, "ready");
    let radio = f.harness.get_by_role_and_label(Role::CheckBox, "Radio");
    assert_eq!(radio.accesskit_node().toggled(), Some(Toggled::False));
    radio.click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "radio", "value": true})
        )]
    );
}

#[test]
fn the_radio_pill_shows_when_radio_is_on() {
    let mut f = library();
    open_nil_dj(&mut f, "ready-radio");
    let radio = f.harness.get_by_role_and_label(Role::CheckBox, "Radio");
    assert_eq!(radio.accesskit_node().toggled(), Some(Toggled::True));
    radio.click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![(
            "dj".to_owned(),
            serde_json::json!({"id": "radio", "value": false})
        )]
    );
}

#[test]
fn more_like_this_is_a_pill_that_sends_its_id() {
    let mut f = library();
    open_nil_dj(&mut f, "ready");
    f.harness
        .get_by_role_and_label(Role::Button, "More like this")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().sent_panel_events(),
        vec![("dj".to_owned(), serde_json::json!({"id": "more"}))]
    );
}

#[test]
fn while_the_model_loads_the_prompt_and_pills_are_disabled() {
    let mut f = library();
    // The spinner repaints forever, which `run` rejects: it joins the panel last.
    open_panel(&mut f, serde_json::json!([]));
    f.harness
        .state_mut()
        .set_panel("dj".into(), panel_of(nil_dj("model-loading")));
    f.harness.run_steps(3);
    f.harness.get_by_label("Loading the sound model…");
    for (role, label) in [
        (Role::TextInput, "Describe a playlist…"),
        (Role::Button, "Make"),
        (Role::Button, "More like this"),
        (Role::CheckBox, "Radio"),
    ] {
        let node = f.harness.get_by_role_and_label(role, label);
        assert!(node.accesskit_node().is_disabled(), "{label} is enabled");
    }
    f.harness
        .get_by_role_and_label(Role::Button, "Make")
        .click();
    f.harness
        .get_by_role_and_label(Role::CheckBox, "Radio")
        .click();
    f.harness.run_steps(3);
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn not_indexed_says_where_to_index_and_keeps_the_prompt() {
    let mut f = library();
    open_nil_dj(&mut f, "not-indexed");
    let make = f.harness.get_by_role_and_label(Role::Button, "Make");
    assert!(!make.accesskit_node().is_disabled());
    let text = nil_dj("not-indexed")["elements"][0]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    f.harness.get_by_label(&text);
}

#[test]
fn no_matches_is_said_with_no_tracks_block() {
    let mut f = library();
    open_nil_dj(&mut f, "no-matches");
    f.harness.get_by_label("No matching tracks.");
    assert!(f.harness.query_by_label("Play all").is_none());
}

#[test]
fn a_result_is_a_playlist_block_from_the_plugin() {
    let mut f = library();
    open_nil_dj(&mut f, "ready");
    f.harness.get_by_label("From dj");
    f.harness
        .get_by_role_and_label(Role::Heading, "rainy evening, slow piano");
    f.harness.get_by_label("3 tracks · 15 min");
    for title in [
        "Blue in Green",
        "Flamenco Sketches",
        "Everything in Its Right Place",
    ] {
        f.harness.get_by_role_and_label(Role::ListItem, title);
    }
}

#[test]
fn a_result_plays_all_in_nil() {
    let mut f = library();
    open_ready_with_files(&mut f);
    eprintln!(
        "DBG play {:?} make {:?} sent {:?}",
        f.harness
            .get_by_role_and_label(Role::Button, "Play all")
            .rect(),
        f.harness.get_by_role_and_label(Role::Button, "Make").rect(),
        f.player.sent().len()
    );
    f.harness
        .get_by_role_and_label(Role::Button, "Play all")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(items.len(), 3);
            assert_eq!(start, 0);
            assert_eq!(items[1].title, "Flamenco Sketches");
        }
        other => panic!("{other:?}"),
    }
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn a_result_queues_all_in_nil() {
    let mut f = library();
    open_ready_with_files(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Queue all")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Append { items }) => assert_eq!(items.len(), 3),
        other => panic!("{other:?}"),
    }
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn a_result_saves_as_a_playlist() {
    let mut f = library();
    open_ready_with_files(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Save as playlist")
        .click();
    f.harness.run();
    f.harness
        .get_by_label("Playlist name")
        .type_text("Rainy evening");
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Save")
        .click();
    f.harness.run();
    let text = std::fs::read_to_string(playlists_dir(&f).join("Rainy evening.m3u8")).unwrap();
    assert_eq!(text.matches("#EXTINF").count(), 3);
    assert!(f.harness.state().sent_panel_events().is_empty());
}

#[test]
fn saving_a_result_offers_its_name() {
    let mut f = library();
    open_ready_with_files(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Save as playlist")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.get_by_label("Playlist name").value().as_deref(),
        Some("rainy evening, slow piano")
    );
    f.harness
        .get_by_role_and_label(Role::Button, "Save")
        .click();
    f.harness.run();
    let text =
        std::fs::read_to_string(playlists_dir(&f).join("rainy evening, slow piano.m3u8")).unwrap();
    assert_eq!(text.matches("#EXTINF").count(), 3);
}

/// The bottom of the window's page area: the player pill floats over the rest.
fn page_bottom(f: &Fixture) -> f32 {
    f.harness
        .get_by_role_and_label(Role::Group, "Now playing")
        .rect()
        .top()
}

#[test]
fn at_medium_a_new_result_scrolls_into_view() {
    let mut f = library();
    f.harness.set_size(egui::vec2(800.0, 600.0));
    open_nil_dj(&mut f, "empty");
    f.harness
        .state_mut()
        .set_panel("dj".into(), panel_of(nil_dj("ready")));
    f.harness.run();
    let play = f
        .harness
        .get_by_role_and_label(Role::Button, "Play all")
        .rect();
    assert!(
        play.bottom() <= page_bottom(&f),
        "Play all {play:?} is out of view"
    );
}

#[test]
fn at_expanded_a_new_result_stays_under_the_prompt() {
    let mut f = library();
    open_nil_dj(&mut f, "empty");
    f.harness
        .state_mut()
        .set_panel("dj".into(), panel_of(nil_dj("ready")));
    f.harness.run();
    let make = f.harness.get_by_role_and_label(Role::Button, "Make").rect();
    assert!(make.top() >= 0.0, "Make {make:?} scrolled away");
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
