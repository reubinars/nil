//! Playlist rows: select, menu, remove, undo, and reorder by the handle: dragged, or Up
//! and Down.

use super::*;

fn playlist_selection(f: &Fixture, name: &str, n: usize) -> Vec<usize> {
    let shown: Vec<usize> = (0..n).collect();
    f.harness
        .state()
        .selection()
        .rows(&ListId::Playlist(name.into()), &shown)
}

fn paths_of(f: &Fixture, name: &str) -> Vec<PathBuf> {
    bp_gui::playlists::read(&playlists_dir(f), name)
        .unwrap()
        .into_iter()
        .map(|e| e.path)
        .collect()
}

/// "Mix" holding real files a, b and c, open; returns their paths.
fn open_abc(f: &mut Fixture) -> Vec<PathBuf> {
    let files = real_files(f, &["a", "b", "c"]);
    save_playlist(f, "Mix", &files);
    open_playlist(f, "Mix");
    files
}

/// The handle that moves row `title`.
fn handle(f: &Fixture, title: &str) -> egui::Rect {
    f.harness
        .get_by_role_and_label(
            Role::Button,
            &format!("Move {title}. Use Up and Down to move"),
        )
        .rect()
}

/// Presses on row `title`'s handle and moves to `to`, holding the button.
fn press_handle_and_move(f: &mut Fixture, title: &str, to: egui::Pos2) {
    let start = handle(f, title).center();
    press_at_and_move(f, start, to);
}

/// Drags row `title` by its handle to `to`.
fn drag_handle(f: &mut Fixture, title: &str, to: egui::Pos2) {
    press_handle_and_move(f, title, to);
    pointer(f, to, Some(false));
    f.harness.run();
}

fn remove_row(f: &mut Fixture, title: &str) {
    f.right_click_track(title);
    f.menu_item("Remove from playlist");
}

#[test]
fn playlist_row_right_click_shows_the_playlist_menu() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Chill", &files);
    open_abc(&mut f);
    f.right_click_track("b");
    assert_eq!(
        f.menu_labels(),
        [
            "Play from here",
            "Play next",
            "Add to queue",
            "Add to playlist",
            "Remove from playlist",
            "File info"
        ]
    );
    f.menu_item("Add to playlist");
    let labels = f.menu_labels();
    assert!(labels.contains(&"Chill".to_owned()), "{labels:?}");
    assert!(!labels.contains(&"Mix".to_owned()), "{labels:?}");
}

#[test]
fn playlist_click_selects_and_ctrl_a_selects_every_row() {
    let mut f = library();
    let mut files = real_files(&f, &["a", "c"]);
    files.insert(1, f.dir.path().join("gone.flac"));
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.click_track_with("c", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![2]);
    // The row whose file is not found too.
    f.harness.key_press_modifiers(CTRL, egui::Key::A);
    f.harness.run();
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![0, 1, 2]);
}

#[test]
fn playlist_play_from_here_plays_the_rows_from_it() {
    let mut f = library();
    open_abc(&mut f);
    f.right_click_track("b");
    f.menu_item("Play from here");
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            let titles: Vec<_> = items.iter().map(|i| i.title.as_str()).collect();
            assert_eq!(titles, ["a", "b", "c"]);
            assert_eq!(start, 1);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn remove_from_playlist_then_undo_puts_rows_back() {
    let mut f = library();
    let files = open_abc(&mut f);
    remove_row(&mut f, "b");
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[0].clone(), files[2].clone()]
    );
    f.harness.get_by_label("Removed 1 track from Mix");
    assert!(
        f.harness
            .query_by_role_and_label(Role::ListItem, "b")
            .is_none()
    );
    assert!(playlist_selection(&f, "Mix", 3).is_empty());
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
    f.harness.get_by_role_and_label(Role::ListItem, "b");
}

#[test]
fn removing_several_rows_says_how_many() {
    let mut f = library();
    let files = open_abc(&mut f);
    f.click_track_with("a", Modifiers::NONE);
    f.click_track_with("c", CTRL);
    f.right_click_track("c");
    f.menu_item("Remove 2 tracks");
    assert_eq!(paths_of(&f, "Mix"), vec![files[1].clone()]);
    f.harness.get_by_label("Removed 2 tracks from Mix");
}

#[test]
fn ctrl_z_undoes_a_remove() {
    let mut f = library();
    let files = open_abc(&mut f);
    remove_row(&mut f, "a");
    assert_eq!(paths_of(&f, "Mix"), files[1..].to_vec());
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
    // Undo is not itself undoable.
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
}

#[test]
fn ctrl_z_on_another_playlist_does_nothing() {
    let mut f = library();
    let chill = real_files(&f, &["x", "y"]);
    save_playlist(&f, "Chill", &chill);
    let files = open_abc(&mut f);
    remove_row(&mut f, "b");
    open_playlist(&mut f, "Chill");
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    let after = vec![files[0].clone(), files[2].clone()];
    assert_eq!(paths_of(&f, "Mix"), after);
    assert_eq!(paths_of(&f, "Chill"), chill);
    // Leaving the page dropped the undo.
    open_playlist(&mut f, "Mix");
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), after);
}

#[test]
fn undo_refused_after_an_outside_change() {
    let mut f = library();
    let files = open_abc(&mut f);
    remove_row(&mut f, "b");
    let outside = vec![files[2].clone(), files[0].clone()];
    save_playlist(&f, "Mix", &outside);
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    f.harness.get_by_label("Mix changed since. Can't undo.");
    assert_eq!(paths_of(&f, "Mix"), outside);
}

#[test]
fn remove_refused_after_an_outside_reorder() {
    let mut f = library();
    let files = open_abc(&mut f);
    let outside = vec![files[2].clone(), files[0].clone(), files[1].clone()];
    save_playlist(&f, "Mix", &outside);
    remove_row(&mut f, "a");
    f.harness
        .get_by_label("Couldn't change Mix: Mix changed on disk. Reopen it.");
    assert_eq!(paths_of(&f, "Mix"), outside);
    let top = |f: &Fixture, t: &str| {
        f.harness
            .get_by_role_and_label(Role::ListItem, t)
            .rect()
            .top()
    };
    assert!(top(&f, "c") < top(&f, "a"), "the page shows the new order");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Undo")
            .is_none()
    );
}

#[test]
fn plugin_add_to_the_open_playlist_clears_its_selection() {
    let mut f = library();
    let files = real_files(&f, &["a", "b"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.click_track_with("b", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 2), vec![1]);
    let so_what = PathBuf::from("/music/Miles Davis/Kind of Blue/So What.flac");
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlaylistsAdd {
            name: "Mix".into(),
            paths: vec![so_what],
        });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    assert!(playlist_selection(&f, "Mix", 3).is_empty());
    // Re-read: the new row is not on disk here, so it is listed as not found.
    f.harness
        .get_by_label("3 tracks · 7 min · 1 not found · Edited just now");
    f.click_track_with("a", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![0]);
}

#[test]
fn plugin_add_to_another_playlist_keeps_the_open_selection() {
    let mut f = library();
    let files = real_files(&f, &["a", "b"]);
    save_playlist(&f, "Mix", &files);
    save_playlist(&f, "Other", &files[..1]);
    open_playlist(&mut f, "Mix");
    f.click_track_with("b", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 2), vec![1]);
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlaylistsAdd {
            name: "Other".into(),
            paths: vec![PathBuf::from(
                "/music/Miles Davis/Kind of Blue/So What.flac",
            )],
        });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    assert_eq!(playlist_selection(&f, "Mix", 2), vec![1]);
}

fn mtime(f: &Fixture, name: &str) -> std::time::SystemTime {
    std::fs::metadata(playlists_dir(f).join(format!("{name}.m3u8")))
        .unwrap()
        .modified()
        .unwrap()
}

#[test]
fn drag_a_row_reorders_the_file() {
    let mut f = library();
    let files = open_abc(&mut f);
    let to = above(&f, "a");
    drag_handle(&mut f, "b", to);
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[1].clone(), files[0].clone(), files[2].clone()]
    );
    f.harness.get_by_label("Moved 1 track");
    assert!(row_rect(&f, "b").top() < row_rect(&f, "a").top());
    // The moved row stays selected, at its new file index.
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![0]);
}

#[test]
fn drag_several_selected_rows_moves_them_together() {
    let mut f = library();
    let files = open_abc(&mut f);
    f.click_track_with("a", Modifiers::NONE);
    f.click_track_with("b", CTRL);
    let r = row_rect(&f, "c");
    drag_handle(&mut f, "a", egui::pos2(r.center().x, r.bottom() - 4.0));
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[2].clone(), files[0].clone(), files[1].clone()]
    );
    f.harness.get_by_label("Moved 2 tracks");
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![1, 2]);
}

#[test]
fn drag_moves_a_row_past_a_missing_one() {
    let mut f = library();
    let mut files = real_files(&f, &["a", "c"]);
    files.insert(1, f.dir.path().join("gone.flac"));
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    let to = above(&f, "a");
    drag_handle(&mut f, "c", to);
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[2].clone(), files[0].clone(), files[1].clone()]
    );
    f.harness.get_by_label("Moved 1 track");
}

#[test]
fn drag_then_undo_restores_the_order() {
    let mut f = library();
    let files = open_abc(&mut f);
    let to = above(&f, "a");
    drag_handle(&mut f, "c", to);
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[2].clone(), files[0].clone(), files[1].clone()]
    );
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
    assert!(row_rect(&f, "a").top() < row_rect(&f, "c").top());
}

#[test]
fn drop_in_place_does_not_write() {
    let mut f = library();
    let files = open_abc(&mut f);
    let before = mtime(&f, "Mix");
    let to = above(&f, "b");
    drag_handle(&mut f, "b", to);
    assert_eq!(paths_of(&f, "Mix"), files);
    assert_eq!(mtime(&f, "Mix"), before);
    assert!(f.harness.query_by_label("Moved 1 track").is_none());
}

#[test]
fn esc_cancels_a_drag() {
    let mut f = library();
    let files = open_abc(&mut f);
    let to = above(&f, "a");
    press_handle_and_move(&mut f, "b", to);
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    pointer(&mut f, to, Some(false));
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
    assert!(f.harness.query_by_label("Moved 1 track").is_none());
    // Esc cancelled only the drag: the row it selected stays selected, the page open.
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![1]);
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Playlist("Mix".into())
    );
}

#[test]
fn release_outside_the_list_cancels_a_drag() {
    let mut f = library();
    let files = open_abc(&mut f);
    // Up over the playlist's heading, above the rows.
    let r = f
        .harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .rect();
    let to = egui::pos2(row_rect(&f, "a").center().x, r.top() - 30.0);
    drag_handle(&mut f, "b", to);
    assert_eq!(paths_of(&f, "Mix"), files);
    assert!(f.harness.query_by_label("Moved 1 track").is_none());
}

#[test]
fn click_on_a_playlist_row_still_selects_after_drag_support() {
    let mut f = library();
    open_abc(&mut f);
    f.click_track_with("b", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![1]);
    f.double_click_track("c");
    match f.last_sent() {
        Some(PlayerCommand::Play { start, .. }) => assert_eq!(start, 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn drag_near_the_bottom_scrolls_the_list() {
    let mut f = library();
    let names: Vec<String> = (0..30).map(|i| format!("t{i:02}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let files = real_files(&f, &names);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    let top = row_rect(&f, "t00").top();
    // Just above the floating bar: within one row of the list's visible bottom.
    let screen = f.harness.ctx.content_rect();
    let to = egui::pos2(screen.center().x, screen.bottom() - 76.0 - 10.0);
    let start = handle(&f, "t00").center();
    pointer(&mut f, start, None);
    pointer(&mut f, start, Some(true));
    for k in 1..=4 {
        let t = k as f32 / 4.0;
        f.harness
            .input_mut()
            .events
            .push(egui::Event::PointerMoved(start + (to - start) * t));
        f.harness.step();
    }
    f.harness.run_steps(20);
    assert!(
        row_rect(&f, "t00").top() < top - 50.0,
        "the list scrolled while the pointer sat near its bottom"
    );
    // Esc ends it; nothing moved.
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    pointer(&mut f, to, Some(false));
    assert_eq!(paths_of(&f, "Mix"), files);
}

#[test]
fn scan_progress_tick_keeps_a_playlist_selection() {
    let mut f = library();
    open_abc(&mut f);
    f.click_track_with("b", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![1]);
    f.lib
        .set_scan_status(ScanStatus::Scanning { done: 1, total: 9 });
    f.harness.run();
    f.lib
        .set_scan_status(ScanStatus::Scanning { done: 2, total: 9 });
    f.harness.run();
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![1]);
    // The scan finishing may have changed the list: the selection goes.
    f.lib.set_scan_status(ScanStatus::Done { unreadable: 0 });
    f.harness.run();
    assert!(playlist_selection(&f, "Mix", 3).is_empty());
}

#[test]
fn secondary_drag_does_not_reorder() {
    let mut f = library();
    let files = open_abc(&mut f);
    let start = handle(&f, "b").center();
    let to = above(&f, "a");
    let press = |f: &mut Fixture, pos: egui::Pos2, pressed: Option<bool>| {
        let events = &mut f.harness.input_mut().events;
        events.push(egui::Event::PointerMoved(pos));
        if let Some(pressed) = pressed {
            events.push(egui::Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::default(),
            });
        }
        f.harness.run();
    };
    press(&mut f, start, None);
    press(&mut f, start, Some(true));
    for k in 1..=4 {
        let t = k as f32 / 4.0;
        press(&mut f, start + (to - start) * t, None);
    }
    press(&mut f, to, Some(false));
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
    assert!(f.harness.query_by_label("Moved 1 track").is_none());
    assert!(row_rect(&f, "a").top() < row_rect(&f, "b").top());
}

#[test]
fn undo_works_with_now_playing_open() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    let files = open_abc(&mut f);
    remove_row(&mut f, "b");
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[0].clone(), files[2].clone()]
    );
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
    // Now Playing has no bar, so Undo is the shortcut here.
    f.harness.key_press_modifiers(CTRL, egui::Key::Z);
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
}

#[test]
fn dragging_a_row_away_from_its_handle_does_not_reorder() {
    let mut f = library();
    let files = open_abc(&mut f);
    let to = above(&f, "a");
    drag_row(&mut f, "b", to);
    assert_eq!(paths_of(&f, "Mix"), files);
    assert!(f.harness.query_by_label("Moved 1 track").is_none());
}

/// "Mix" holding real files a and c around a missing "gone", open; returns the paths.
fn open_with_gone(f: &mut Fixture) -> Vec<PathBuf> {
    let mut files = real_files(f, &["a", "c"]);
    files.insert(1, f.dir.path().join("gone.flac"));
    save_playlist(f, "Mix", &files);
    open_playlist(f, "Mix");
    files
}

#[test]
fn a_missing_row_can_be_selected_removed_and_restored() {
    let mut f = library();
    let files = open_with_gone(&mut f);
    f.click_track_with("gone, not found", Modifiers::NONE);
    assert_eq!(playlist_selection(&f, "Mix", 3), vec![1]);
    remove_row(&mut f, "gone, not found");
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[0].clone(), files[2].clone()]
    );
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    assert_eq!(paths_of(&f, "Mix"), files);
}

#[test]
fn the_row_menu_leaves_out_missing_rows() {
    let mut f = library();
    open_with_gone(&mut f);
    f.right_click_track("gone, not found");
    f.menu_item("Play from here");
    assert!(f.last_sent().is_none(), "{:?}", f.last_sent());
    f.right_click_track("gone, not found");
    f.menu_item("Add to queue");
    assert!(f.last_sent().is_none(), "{:?}", f.last_sent());
    f.click_track_with("a", Modifiers::NONE);
    f.click_track_with("gone, not found", CTRL);
    f.right_click_track("a");
    f.menu_item("Play next");
    match f.last_sent() {
        Some(PlayerCommand::Insert { items }) => {
            let titles: Vec<_> = items.iter().map(|i| i.title.as_str()).collect();
            assert_eq!(titles, ["a"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_missing_row_moves_by_its_handle() {
    let mut f = library();
    let files = open_with_gone(&mut f);
    let label = "Move gone. Use Up and Down to move";
    f.harness.get_by_role_and_label(Role::Button, label).focus();
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowUp);
    f.harness.run();
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[1].clone(), files[0].clone(), files[2].clone()]
    );
}

#[test]
fn up_and_down_on_a_focused_handle_move_its_row() {
    let mut f = library();
    let files = open_abc(&mut f);
    let label = "Move b. Use Up and Down to move";
    f.harness.get_by_role_and_label(Role::Button, label).focus();
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowUp);
    f.harness.run();
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[1].clone(), files[0].clone(), files[2].clone()]
    );
    f.harness.get_by_label("Moved 1 track");
    // The handle keeps focus as its row moves, so the row can go on moving.
    assert!(
        f.harness
            .get_by_role_and_label(Role::Button, label)
            .is_focused()
    );
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[0].clone(), files[2].clone(), files[1].clone()]
    );
    // At the end, Down does nothing.
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
    assert_eq!(
        paths_of(&f, "Mix"),
        vec![files[0].clone(), files[2].clone(), files[1].clone()]
    );
    assert!(
        f.harness
            .get_by_role_and_label(Role::Button, label)
            .is_focused()
    );
}
