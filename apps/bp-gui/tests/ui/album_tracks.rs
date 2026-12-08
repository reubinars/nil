//! Track rows on an album page: playing, selecting and the track menu.

use super::*;

#[test]
fn double_click_track_plays_rest_of_album() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("Blue in Green");
    let items = album_items(&f, "Kind of Blue");
    assert_eq!(items.len(), 5);
    assert_eq!(f.last_sent(), Some(PlayerCommand::Play { items, start: 2 }));
}

#[test]
fn enter_on_focused_track_plays_it() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::ListItem, "All Blues")
        .focus();
    f.harness.run();
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
    assert!(matches!(
        f.last_sent(),
        Some(PlayerCommand::Play { start: 3, .. })
    ));
}

#[test]
fn album_track_right_click_shows_the_track_menu() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("Blue in Green");
    assert_eq!(
        f.menu_labels(),
        [
            "Play",
            "Play next",
            "Add to queue",
            "Add to playlist",
            "Go to artist",
            "File info"
        ]
    );
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![2]);
}

#[test]
fn play_next_sends_insert() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("All Blues");
    f.menu_item("Play next");
    let all = album_items(&f, "Kind of Blue");
    match f.last_sent() {
        Some(PlayerCommand::Insert { items }) => {
            assert_eq!(items, vec![all[3].clone()]);
            assert_eq!(items[0].path, all[3].path);
        }
        other => panic!("expected Insert, got {other:?}"),
    }
}

#[test]
fn add_to_queue_sends_append() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("Freddie Freeloader");
    f.menu_item("Add to queue");
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Append {
            items: vec![all[1].clone()]
        })
    );
}

#[test]
fn menu_play_on_one_album_track_plays_the_album_from_it() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("Blue in Green");
    f.menu_item("Play");
    let items = album_items(&f, "Kind of Blue");
    assert_eq!(f.last_sent(), Some(PlayerCommand::Play { items, start: 2 }));
}

#[test]
fn menu_play_on_several_tracks_plays_just_those() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("So What", Modifiers::NONE);
    f.click_track_with("All Blues", CTRL);
    f.right_click_track("All Blues");
    f.menu_item("Play");
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Play {
            items: vec![all[0].clone(), all[3].clone()],
            start: 0
        })
    );
}

#[test]
fn ctrl_selection_of_three_tracks_is_queued_at_once() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("All Blues", Modifiers::NONE);
    f.click_track_with("So What", CTRL);
    f.click_track_with("Blue in Green", CTRL);
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0, 2, 3]);
    f.right_click_track("So What");
    assert!(
        f.menu_labels()
            .contains(&"Add 3 tracks to queue".to_owned())
    );
    f.menu_item("Add 3 tracks to queue");
    let all = album_items(&f, "Kind of Blue");
    let sent: Vec<_> = f
        .player
        .sent()
        .into_iter()
        .filter(|c| matches!(c, PlayerCommand::Append { .. }))
        .collect();
    assert_eq!(
        sent,
        vec![PlayerCommand::Append {
            items: vec![all[0].clone(), all[2].clone(), all[3].clone()]
        }]
    );
}

#[test]
fn shift_click_selects_a_range() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("Freddie Freeloader", Modifiers::NONE);
    f.click_track_with("All Blues", Modifiers::SHIFT);
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![1, 2, 3]);
}

#[test]
fn ctrl_a_selects_every_track_on_the_album_page() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness.key_press_modifiers(CTRL, egui::Key::A);
    f.harness.run();
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0, 1, 2, 3, 4]);
}

#[test]
fn esc_clears_the_selection_before_going_back() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("So What", Modifiers::NONE);
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0]);
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(album_selection(&f, "Kind of Blue").is_empty());
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
}

#[test]
fn leaving_the_page_clears_the_selection() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("So What", Modifiers::NONE);
    f.harness.get_by_label("Back").click();
    f.harness.run();
    f.open_album("Kind of Blue");
    assert!(album_selection(&f, "Kind of Blue").is_empty());
}

#[test]
fn device_items_disabled_without_a_device() {
    let mut f = fixture_full(tracks(), Vec::new(), vec![PathBuf::from("/music")], None);
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    for label in ["Play", "Play next", "Add to queue"] {
        assert!(!f.menu_item_enabled(label), "{label}");
    }
    for label in ["Add to playlist", "Go to artist"] {
        assert!(f.menu_item_enabled(label), "{label}");
    }
    f.menu_item("Play");
    assert!(
        !f.player
            .sent()
            .iter()
            .any(|c| matches!(c, PlayerCommand::Play { .. })),
        "{:?}",
        f.player.sent()
    );
}

#[test]
fn shift_f10_opens_the_menu_on_the_focused_track() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::ListItem, "All Blues")
        .focus();
    f.harness.run();
    f.harness
        .key_press_modifiers(Modifiers::SHIFT, egui::Key::F10);
    f.harness.run();
    assert_eq!(f.menu_labels()[0], "Play");
    f.menu_item("Add to queue");
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Append {
            items: vec![all[3].clone()]
        })
    );
}

#[test]
fn right_click_on_an_unselected_track_acts_on_it_alone() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("So What", Modifiers::NONE);
    f.click_track_with("Freddie Freeloader", CTRL);
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0, 1]);
    f.right_click_track("Flamenco Sketches");
    f.menu_item("Add to queue");
    let all = album_items(&f, "Kind of Blue");
    let sent: Vec<_> = f
        .player
        .sent()
        .into_iter()
        .filter(|c| matches!(c, PlayerCommand::Append { .. }))
        .collect();
    assert_eq!(
        sent,
        vec![PlayerCommand::Append {
            items: vec![all[4].clone()]
        }]
    );
}

#[test]
fn backspace_with_a_selection_goes_back() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("So What", Modifiers::NONE);
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0]);
    f.harness.key_press(egui::Key::Backspace);
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
}

#[test]
fn esc_with_the_device_list_open_closes_it_and_keeps_the_selection() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.click_track_with("So What", Modifiers::NONE);
    f.harness
        .get_by_role_and_label(Role::Button, "DAC A")
        .click();
    f.harness.run();
    f.harness.get_by_label("Device capabilities…");
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0]);
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(f.harness.query_by_label("Device capabilities…").is_none());
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![0]);
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
}

#[test]
fn track_error_is_marked_on_its_row() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    let path = album_items(&f, "Kind of Blue")[0].path.clone();
    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::TrackError {
            index: 0,
            path,
            error: bp_core::DecodeError::Corrupt("bad frame".into()),
        }));
    f.harness.run();
    f.hover_long(Role::ListItem, "So What");
    f.harness.get_by_label_contains("corrupt file: bad frame");
}
