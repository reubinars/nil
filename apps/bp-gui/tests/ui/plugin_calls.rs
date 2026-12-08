//! Plugin calls on the player: play, append and the queue edits, and how they meet edits made in nil.

use super::*;

#[test]
fn plugin_play_reaches_the_player() {
    let track = "/music/Miles Davis/Kind of Blue/So What.flac";
    let call = format!(r#"call:player.play:{{"paths":["{track}"]}}"#);
    let mut f = fixture_with_plugin(&["reply", &call]);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let log = loop {
        f.harness.run_steps(2);
        let log = f.plugin_log();
        if log.contains("player.changed") || std::time::Instant::now() > deadline {
            break log;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        f.player
            .sent()
            .iter()
            .any(|c| matches!(c, PlayerCommand::Play { items, start: 0 } if items.len() == 1)),
        "sent: {:?}",
        f.player.sent()
    );
    // The fake logs what it receives: the `{}` result, then the notification.
    let lines: Vec<&str> = log.lines().filter(|l| !l.starts_with('#')).collect();
    let result = lines
        .iter()
        .position(|l| l.contains(r#""result":{}"#))
        .unwrap_or_else(|| panic!("no result in {log}"));
    let changed = lines
        .iter()
        .position(|l| l.contains("player.changed"))
        .unwrap_or_else(|| panic!("no player.changed in {log}"));
    assert!(result < changed, "{log}");
    let v: serde_json::Value = serde_json::from_str(lines[changed]).unwrap();
    assert_eq!(v["params"]["state"], "playing");
    assert_eq!(v["params"]["queue_len"], 1);
    assert_eq!(v["params"]["path"], track);
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("player.changed"))
            .count(),
        1
    );
}

#[test]
fn plugin_play_shows_each_tracks_album() {
    let a = "/music/Miles Davis/Kind of Blue/So What.flac";
    let b = "/music/Radiohead/Kid A/Everything in Its Right Place.flac";
    let call = format!(r#"call:player.play:{{"paths":["{a}","{b}"]}}"#);
    let mut f = fixture_with_plugin(&["reply", &call]);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !f.plugin_log().contains("player.changed") && std::time::Instant::now() < deadline {
        f.harness.run_steps(2);
        std::thread::sleep(Duration::from_millis(20));
    }
    f.advance(0.4);
    tab(&mut f, "Albums");
    assert!(in_pill(&f, "Miles Davis"));
    // Past the end of the first 5:00 track.
    f.advance(301.0);
    assert!(in_pill(&f, "Radiohead"));
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    // The large view's artist and album links; the view covers the bar.
    f.harness.get_by_role_and_label(Role::Link, "Radiohead");
    f.harness.get_by_role_and_label(Role::Link, "Kid A");
}

#[test]
fn plugin_append_into_an_idle_queue_clears_a_queue_selection() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    assert_eq!(queue_rows(&f), vec![2]);
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
    assert_eq!(queue_rows(&f), vec![2]);
    let tone = PathBuf::from("/music/Test Artist/Test Tones/Tone 128.flac");
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerAppend { paths: vec![tone] });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    assert!(queue_rows(&f).is_empty());
}

#[test]
fn plugin_append_into_an_idle_queue_drops_the_playing_now_line() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    f.harness.get_by_label(PLAYING_NOW);
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    let so_what = PathBuf::from("/music/Miles Davis/Kind of Blue/So What.flac");
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerAppend {
            paths: vec![so_what],
        });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
}

/// A Kind of Blue track's path.
fn kind_of_blue(title: &str) -> PathBuf {
    PathBuf::from(format!("/music/Miles Davis/Kind of Blue/{title}.flac"))
}

/// `player.remove` of the queue rows given as (index, title), as a plugin sends it.
fn plugin_remove(f: &mut Fixture, tracks: &[(usize, &str)]) -> PluginResult {
    let tracks = tracks
        .iter()
        .map(|&(i, title)| (i, kind_of_blue(title)))
        .collect();
    f.harness
        .state_mut()
        .answer_plugin_call(Call::PlayerRemove { tracks })
}

type PluginResult = Result<serde_json::Value, RpcError>;

fn plugin_replies(f: &mut Fixture) -> Vec<PluginResult> {
    f.harness.state_mut().take_plugin_replies()
}

fn queue_changed(reason: &str) -> PluginResult {
    Err(RpcError::queue_changed(reason))
}

#[test]
fn plugin_remove_is_answered_when_applied() {
    let mut f = library();
    open_now_playing(&mut f);
    let deferred = plugin_remove(&mut f, &[(2, "Blue in Green")]);
    assert_eq!(deferred, Ok(serde_json::Value::Null));
    assert!(plugin_replies(&mut f).is_empty());
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [Ok(serde_json::json!({}))]);
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "Freddie Freeloader",
            "All Blues",
            "Flamenco Sketches"
        ]
    );
    assert!(newest_toast(&f).is_none());
}

#[test]
fn plugin_remove_while_starting_is_refused() {
    let mut f = library();
    open_now_playing(&mut f);
    f.advance(298.5);
    plugin_remove(&mut f, &[(1, "Freddie Freeloader")]).unwrap();
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [queue_changed("started")]);
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
    assert!(newest_toast(&f).is_none());
}

#[test]
fn plugin_clear_while_starting_counts_what_it_cleared() {
    let mut f = library();
    open_now_playing(&mut f);
    f.advance(298.5);
    let deferred = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerClearUpcoming);
    assert_eq!(deferred, Ok(serde_json::Value::Null));
    f.harness.run();
    assert_eq!(
        plugin_replies(&mut f),
        [Ok(serde_json::json!({ "removed": 3 }))]
    );
    assert_eq!(queue_titles(&f), ["So What", "Freddie Freeloader"]);
    assert!(newest_toast(&f).is_none());
}

#[test]
fn plugin_clear_with_nothing_upcoming_is_answered_at_once() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness
        .state_mut()
        .answer_plugin_call(Call::PlayerClearUpcoming)
        .unwrap();
    f.harness.run();
    assert_eq!(
        plugin_replies(&mut f),
        [Ok(serde_json::json!({ "removed": 4 }))]
    );
    let sent = rearranges(&f).len();
    let r = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerClearUpcoming);
    assert_eq!(r, Ok(serde_json::json!({ "removed": 0 })));
    assert_eq!(rearranges(&f).len(), sent);
    assert!(plugin_replies(&mut f).is_empty());
}

#[test]
fn plugin_move_that_changes_nothing_is_answered_at_once() {
    let mut f = library();
    open_now_playing(&mut f);
    let r = f.harness.state_mut().answer_plugin_call(Call::PlayerMove {
        tracks: vec![(1, kind_of_blue("Freddie Freeloader"))],
        to: 1,
    });
    assert_eq!(r, Ok(serde_json::json!({})));
    assert!(rearranges(&f).is_empty());
    let r = f.harness.state_mut().answer_plugin_call(Call::PlayerMove {
        tracks: vec![(4, kind_of_blue("Flamenco Sketches"))],
        to: 1,
    });
    assert_eq!(r, Ok(serde_json::Value::Null));
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [Ok(serde_json::json!({}))]);
    assert_eq!(queue_titles(&f)[1], "Flamenco Sketches");
}

#[test]
fn pending_plugin_edit_gets_stopped_on_stop() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    plugin_remove(&mut f, &[(2, "Blue in Green")]).unwrap();
    f.harness.state_mut().send(PlayerCommand::Stop);
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [queue_changed("stopped")]);
}

#[test]
fn plugin_edit_voided_by_play_ignores_its_late_answer() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    plugin_remove(&mut f, &[(2, "Blue in Green")]).unwrap();
    let paths = ["Flamenco Sketches", "All Blues", "Blue in Green"]
        .map(kind_of_blue)
        .to_vec();
    let played = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerPlay { paths, start: 0 });
    assert_eq!(played, Ok(serde_json::json!({})));
    plugin_remove(&mut f, &[(1, "All Blues")]).unwrap();
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(
        plugin_replies(&mut f),
        [queue_changed("stopped"), Ok(serde_json::json!({}))]
    );
    assert_eq!(queue_titles(&f), ["Flamenco Sketches", "Blue in Green"]);
}

#[test]
fn plugin_edit_drops_the_queue_undo() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Button, "Undo");
    plugin_remove(&mut f, &[(3, "Flamenco Sketches")]).unwrap();
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [Ok(serde_json::json!({}))]);
    assert_eq!(
        queue_titles(&f),
        ["So What", "Freddie Freeloader", "All Blues"]
    );
    let sent = f.player.sent().len();
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(f.player.sent().len(), sent);
    assert_eq!(
        queue_titles(&f),
        ["So What", "Freddie Freeloader", "All Blues"]
    );
}

#[test]
fn edit_held_behind_a_plugin_edit_lands_on_the_clicked_row() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    plugin_remove(&mut f, &[(1, "Freddie Freeloader")]).unwrap();
    f.right_click_track("All Blues");
    f.menu_item("Remove from queue");
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [Ok(serde_json::json!({}))]);
    assert_eq!(
        queue_titles(&f),
        ["So What", "Blue in Green", "Flamenco Sketches"]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Removed 1 track"));
}

/// Plays Kind of Blue from `title` and opens the now-playing view.
fn open_now_playing_from(f: &mut Fixture, title: &str) {
    f.open_album("Kind of Blue");
    f.double_click_track(title);
    f.advance(0.4);
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
}

#[test]
fn plugin_append_while_an_edit_is_on_its_way_is_kept() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    let tone = PathBuf::from("/music/Test Artist/Test Tones/Tone 128.flac");
    let r = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerAppend { paths: vec![tone] });
    assert_eq!(r, Ok(serde_json::json!({})));
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "Freddie Freeloader",
            "All Blues",
            "Flamenco Sketches",
            "Tone 128"
        ]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Removed 1 track"));
}

#[test]
fn plugin_clear_behind_a_gui_edit_clears_what_is_left() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    let deferred = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerClearUpcoming);
    assert_eq!(deferred, Ok(serde_json::Value::Null));
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(
        plugin_replies(&mut f),
        [Ok(serde_json::json!({ "removed": 3 }))]
    );
    assert_eq!(queue_titles(&f), ["So What"]);
}

#[test]
fn plugin_clear_of_only_the_starting_track_removes_none() {
    let mut f = library();
    open_now_playing_from(&mut f, "All Blues");
    f.advance(298.5);
    f.harness
        .state_mut()
        .answer_plugin_call(Call::PlayerClearUpcoming)
        .unwrap();
    f.harness.run();
    assert_eq!(
        plugin_replies(&mut f),
        [Ok(serde_json::json!({ "removed": 0 }))]
    );
    assert_eq!(rearranges(&f).len(), 1);
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
}

#[test]
fn plugin_clear_refused_started_twice_is_answered_once() {
    let mut f = library();
    open_now_playing(&mut f);
    f.advance(298.5);
    f.player.hold_events(true);
    f.harness
        .state_mut()
        .answer_plugin_call(Call::PlayerClearUpcoming)
        .unwrap();
    // The next track plays and nears its end before the refusal is seen: the clear
    // sent again after it is refused too.
    f.advance(300.0);
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [queue_changed("started")]);
    assert_eq!(rearranges(&f).len(), 2);
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
}

#[test]
fn plugin_edit_mid_drag_ends_the_drag() {
    let mut f = library();
    open_now_playing(&mut f);
    let to = above(&f, "Freddie Freeloader");
    press_and_move(&mut f, "All Blues", to);
    plugin_remove(&mut f, &[(2, "Blue in Green")]).unwrap();
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [Ok(serde_json::json!({}))]);
    // Row 3, dragged as All Blues, is Flamenco Sketches now: the release moves nothing.
    pointer(&mut f, to, Some(false));
    f.harness.run();
    assert_eq!(rearranges(&f).len(), 1);
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "Freddie Freeloader",
            "All Blues",
            "Flamenco Sketches"
        ]
    );
}

#[test]
fn plugin_edit_closes_an_open_queue_row_menu() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("All Blues");
    assert!(f.harness.query_all_by_role(Role::Menu).next().is_some());
    // Row 3, whose menu is open, becomes Flamenco Sketches.
    plugin_remove(&mut f, &[(1, "Freddie Freeloader")]).unwrap();
    f.harness.run();
    assert_eq!(plugin_replies(&mut f), [Ok(serde_json::json!({}))]);
    assert!(f.harness.query_all_by_role(Role::Menu).next().is_none());
}
