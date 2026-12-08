//! Queue rows on Now Playing: play, select, menu, remove, undo and drag to move.

use super::*;

#[test]
fn queue_row_double_click_plays_that_track() {
    let mut f = library();
    open_now_playing(&mut f);
    f.double_click_track("Blue in Green");
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(start, 2);
            assert_eq!(items, album_items(&f, "Kind of Blue"));
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn queue_row_click_selects_it() {
    let mut f = library();
    open_now_playing(&mut f);
    let before = f.player.sent().len();
    f.click_track_with("Blue in Green", Modifiers::NONE);
    assert_eq!(f.player.sent().len(), before);
    let shown: Vec<usize> = (0..5).collect();
    assert_eq!(
        f.harness.state().selection().rows(&ListId::Queue, &shown),
        vec![2]
    );
}

#[test]
fn upcoming_queue_row_menu() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    assert_eq!(
        f.menu_labels(),
        [
            "Play from here",
            "Play next",
            "Add to playlist",
            "Remove from queue",
            "Go to album",
            "Go to artist",
            "File info"
        ]
    );
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    // Already next: Play next would change nothing.
    f.right_click_track("Freddie Freeloader");
    assert_eq!(
        f.menu_labels(),
        [
            "Play from here",
            "Add to playlist",
            "Remove from queue",
            "Go to album",
            "Go to artist",
            "File info"
        ]
    );
}

#[test]
fn current_queue_row_menu_is_unchanged() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("So What");
    assert_eq!(
        f.menu_labels(),
        [
            "Play from here",
            "Add to playlist",
            "Go to album",
            "Go to artist",
            "File info"
        ]
    );
}

#[test]
fn remove_from_queue_removes_the_row() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    let all = album_items(&f, "Kind of Blue");
    let rearrange = f
        .player
        .sent()
        .into_iter()
        .rfind(|c| matches!(c, PlayerCommand::Rearrange { .. }));
    assert_eq!(
        rearrange,
        Some(PlayerCommand::Rearrange {
            from: 1,
            expected: all[1..5].to_vec(),
            items: vec![all[1].clone(), all[3].clone(), all[4].clone()],
        })
    );
    f.harness.run();
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "Freddie Freeloader",
            "All Blues",
            "Flamenco Sketches"
        ]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Removed 1 track"));
    f.harness.get_by_role_and_label(Role::Button, "Undo");
}

#[test]
fn delete_removes_selected_upcoming_rows() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.click_track_with("Flamenco Sketches", Modifiers::SHIFT);
    f.harness.key_press(egui::Key::Delete);
    f.harness.run();
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        rearranges(&f),
        [PlayerCommand::Rearrange {
            from: 1,
            expected: all[1..5].to_vec(),
            items: vec![all[1].clone()],
        }]
    );
    assert_eq!(queue_titles(&f), ["So What", "Freddie Freeloader"]);
    assert_eq!(newest_toast(&f).as_deref(), Some("Removed 3 tracks"));
}

#[test]
fn delete_with_all_rows_selected_removes_only_upcoming() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness.key_press_modifiers(CTRL, egui::Key::A);
    f.harness.run();
    f.harness.key_press(egui::Key::Delete);
    f.harness.run();
    assert_eq!(queue_titles(&f), ["So What"]);
    let sent = rearranges(&f).len();
    // Only the playing row is selected now: nothing to remove.
    f.click_track_with("So What", Modifiers::NONE);
    f.harness.key_press(egui::Key::Delete);
    f.harness.run();
    assert_eq!(rearranges(&f).len(), sent);
    assert_eq!(queue_titles(&f), ["So What"]);
}

#[test]
fn play_next_on_a_queue_row() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("All Blues");
    f.menu_item("Play next");
    f.harness.run();
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "All Blues",
            "Freddie Freeloader",
            "Blue in Green",
            "Flamenco Sketches"
        ]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Playing 1 track next"));
}

fn clear_upcoming(f: &mut Fixture) {
    f.harness
        .get_by_role_and_label(Role::Button, "Clear upcoming")
        .click();
    f.harness.run();
}

#[test]
fn clear_upcoming_pill_clears() {
    let mut f = library();
    open_now_playing(&mut f);
    clear_upcoming(&mut f);
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        rearranges(&f),
        [PlayerCommand::Rearrange {
            from: 1,
            expected: all[1..5].to_vec(),
            items: vec![],
        }]
    );
    assert_eq!(queue_titles(&f), ["So What"]);
    assert_eq!(newest_toast(&f).as_deref(), Some("Cleared 4 tracks"));
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Clear upcoming")
            .is_none()
    );
}

#[test]
fn ctrl_z_undoes_a_queue_remove() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    f.harness.run();
    assert_eq!(queue_titles(&f).len(), 4);
    // Row 2 is All Blues now; after the undo it would be Blue in Green.
    f.click_track_with("All Blues", Modifiers::NONE);
    assert_eq!(queue_rows(&f), vec![2]);
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert!(queue_rows(&f).is_empty());
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        rearranges(&f).last(),
        Some(&PlayerCommand::Rearrange {
            from: 1,
            expected: vec![all[1].clone(), all[3].clone(), all[4].clone()],
            items: all[1..5].to_vec(),
        })
    );
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
    assert!(newest_toast(&f).is_none());
}

#[test]
fn undo_keeps_tracks_appended_since() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.click_track_with("Freddie Freeloader", Modifiers::COMMAND);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove 2 tracks");
    f.harness.run();
    assert_eq!(
        queue_titles(&f),
        ["So What", "All Blues", "Flamenco Sketches"]
    );
    let paths = vec![
        PathBuf::from("/music/Radiohead/Kid A/Everything in Its Right Place.flac"),
        PathBuf::from("/music/Test Artist/Test Tones/Tone 128.flac"),
    ];
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlayerAppend { paths });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    assert_eq!(queue_titles(&f).len(), 5);
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    let mut want: Vec<&str> = KIND_OF_BLUE.to_vec();
    want.extend(["Everything in Its Right Place", "Tone 128"]);
    assert_eq!(queue_titles(&f), want);
}

#[test]
fn undo_after_the_track_changed_is_refused() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Flamenco Sketches");
    f.menu_item("Remove from queue");
    f.harness.run();
    f.advance(301.0);
    assert_eq!(f.harness.state().now_playing().index(), Some(1));
    let sent = f.player.sent().len();
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(
        newest_toast(&f).as_deref(),
        Some("The queue moved on. Can't undo.")
    );
    assert_eq!(f.player.sent().len(), sent);
}

#[test]
fn closing_now_playing_drops_the_queue_undo() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    f.harness.run();
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
    let sent = f.player.sent().len();
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(f.player.sent().len(), sent);
    assert_eq!(queue_titles(&f).len(), 4);
}

#[test]
fn an_edit_answered_after_closing_now_playing_offers_no_undo() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    f.harness
        .get_by_role_and_label(Role::Button, "Close now playing")
        .click();
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(queue_titles(&f).len(), 4);
    f.harness.get_by_label("Removed 1 track");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Undo")
            .is_none()
    );
}

#[test]
fn queue_row_go_to_album_opens_it() {
    let mut f = library();
    let kob = album_id(&f, "Kind of Blue");
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Go to album");
    assert!(!f.harness.state().now_playing_open());
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Album { album: kob }
    );
    f.harness.run();
    let shown: Vec<usize> = (0..5).collect();
    assert_eq!(
        f.harness
            .state()
            .selection()
            .rows(&ListId::Album(kob), &shown),
        vec![2]
    );
}

#[test]
fn queue_rows_add_to_playlist() {
    let mut f = library();
    let files = mix_with_one_file(&f);
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.click_track_with("Freddie Freeloader", Modifiers::COMMAND);
    f.right_click_track("Blue in Green");
    assert_eq!(
        f.menu_labels(),
        ["Play from here", "Add to playlist", "Remove 2 tracks"]
    );
    f.menu_item("Add to playlist");
    f.menu_item("Mix");
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        mix_paths(&f),
        vec![files[0].clone(), all[1].path.clone(), all[2].path.clone()]
    );
}

#[test]
fn queue_selection_is_cleared_when_a_new_queue_plays() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.right_click_track("Blue in Green");
    f.menu_item("Play from here");
    assert!(f.harness.state().selection().is_empty());
}

#[test]
fn ctrl_a_selects_the_whole_queue() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness.key_press_modifiers(CTRL, egui::Key::A);
    f.harness.run();
    let shown: Vec<usize> = (0..5).collect();
    assert_eq!(
        f.harness.state().selection().rows(&ListId::Queue, &shown),
        shown
    );
}

#[test]
fn drag_an_upcoming_row_moves_it() {
    let mut f = library();
    open_now_playing(&mut f);
    let to = above(&f, "Freddie Freeloader");
    drag_row(&mut f, "Flamenco Sketches", to);
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "Flamenco Sketches",
            "Freddie Freeloader",
            "Blue in Green",
            "All Blues"
        ]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Moved 1 track"));
    f.harness.get_by_role_and_label(Role::Button, "Undo");
    // The moved row stays selected where it landed.
    assert_eq!(queue_rows(&f), vec![1]);
}

#[test]
fn drag_above_the_current_row_lands_next() {
    let mut f = library();
    open_now_playing(&mut f);
    let to = above(&f, "So What");
    drag_row(&mut f, "All Blues", to);
    assert_eq!(
        queue_titles(&f),
        [
            "So What",
            "All Blues",
            "Freddie Freeloader",
            "Blue in Green",
            "Flamenco Sketches"
        ]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Moved 1 track"));
    assert_eq!(queue_rows(&f), vec![1]);
}

#[test]
fn the_current_row_does_not_drag() {
    let mut f = library();
    open_now_playing(&mut f);
    // Selected with an upcoming row, the current row would carry it along if it dragged.
    f.click_track_with("So What", Modifiers::NONE);
    f.click_track_with("Flamenco Sketches", CTRL);
    assert_eq!(queue_rows(&f), vec![0, 4]);
    let to = above(&f, "Freddie Freeloader");
    drag_row(&mut f, "So What", to);
    assert!(rearranges(&f).is_empty());
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
    assert_eq!(queue_rows(&f), vec![0, 4]);
}

#[test]
fn drag_held_behind_a_remove_lands_where_it_was_dropped() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.hold_events(true);
    f.right_click_track("Freddie Freeloader");
    f.menu_item("Remove from queue");
    // The rows still show the queue before the remove: the gap is above All Blues.
    let to = above(&f, "All Blues");
    drag_row(&mut f, "Flamenco Sketches", to);
    f.player.hold_events(false);
    f.harness.run();
    assert_eq!(
        queue_titles(&f),
        ["So What", "Blue in Green", "Flamenco Sketches", "All Blues"]
    );
    assert_eq!(newest_toast(&f).as_deref(), Some("Moved 1 track"));
}

#[test]
fn add_to_playlist_row_matches_its_siblings() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    let menu = f.harness.get_all_by_role(Role::Menu).last().unwrap();
    let rect = |label: &str| menu.get_by_role_and_label(Role::MenuItem, label).rect();
    let sibling = rect("Play from here");
    let sub = rect("Add to playlist");
    assert_eq!(sub.height(), sibling.height());
    assert_eq!(sub.height(), 32.0);
    assert_eq!(sub.left(), sibling.left());
    assert_eq!(sub.width(), sibling.width());
}

#[test]
fn delete_with_a_queue_row_menu_open_sends_nothing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.right_click_track("Blue in Green");
    f.harness.key_press(egui::Key::Delete);
    f.harness.run();
    assert!(rearranges(&f).is_empty());
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
}
