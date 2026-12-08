//! Playlists: the tab, saving, renaming and deleting, adding from a menu, and the playing-now line.

use super::*;

/// Opens the open playlist `name`'s More menu and chooses `item`.
fn more(f: &mut Fixture, name: &str, item: &str) {
    f.harness
        .get_by_role_and_label(Role::Button, &format!("More options for {name}"))
        .click();
    f.harness.run();
    f.menu_item(item);
}

#[test]
fn playlists_tab_lists_saved_playlists() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix B", &files);
    save_playlist(&f, "Mix A", &files);
    tab(&mut f, "Playlists");
    let a = f.harness.get_by_label("Mix A").rect();
    let b = f.harness.get_by_label("Mix B").rect();
    // The grid reads left to right, then top to bottom.
    assert!((a.top(), a.left()) < (b.top(), b.left()), "Mix A first");
}

#[test]
fn playlist_play_skips_missing_files() {
    let mut f = library();
    let mut files = real_files(&f, &["a", "c"]);
    files.insert(1, f.dir.path().join("gone.flac"));
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(items.len(), 2);
            assert_eq!(start, 0);
            assert_eq!(items[0].title, "a");
            assert_eq!(items[1].title, "c");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn playlist_shuffle_skips_missing_files() {
    let mut f = library();
    let mut files = real_files(&f, &["a", "c"]);
    files.insert(1, f.dir.path().join("gone.flac"));
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Shuffle playlist")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, .. }) => {
            let mut titles: Vec<_> = items.iter().map(|i| i.title.as_str()).collect();
            titles.sort();
            assert_eq!(titles, ["a", "c"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_rows_are_listed_dimmed_in_their_place_and_counted() {
    let mut f = library();
    let mut files = real_files(&f, &["a", "c"]);
    files.insert(1, f.dir.path().join("gone.flac"));
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    let top = |f: &Fixture, label: &str| {
        f.harness
            .get_by_role_and_label(Role::ListItem, label)
            .rect()
            .top()
    };
    let gone = top(&f, "gone, not found");
    assert!(top(&f, "a") < gone && gone < top(&f, "c"), "in its place");
    f.harness
        .get_by_label("3 tracks · 3 min · 1 not found · Edited just now");
    // It does not play.
    f.double_click_track("gone, not found");
    assert!(f.last_sent().is_none(), "{:?}", f.last_sent());
}

#[test]
fn playlist_queue_appends() {
    let mut f = library();
    let files = real_files(&f, &["a", "b"]);
    save_playlist(&f, "Mix", &files);
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    open_playlist(&mut f, "Mix");
    more(&mut f, "Mix", "Add to queue");
    match f.last_sent() {
        Some(PlayerCommand::Append { items }) => assert_eq!(items.len(), 2),
        other => panic!("{other:?}"),
    }
}

fn save_queue_as(f: &mut Fixture, name: &str) {
    f.harness
        .get_by_role_and_label(Role::Button, "Save queue as playlist…")
        .click();
    f.harness.run();
    f.harness.get_by_label("Playlist name").type_text(name);
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Save")
        .click();
    f.harness.run();
}

#[test]
fn save_queue_as_playlist_writes_the_file() {
    let mut f = library();
    open_now_playing(&mut f);
    save_queue_as(&mut f, "Late");
    let file = playlists_dir(&f).join("Late.m3u8");
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text.matches("#EXTINF").count(), KIND_OF_BLUE.len());
    assert!(f.harness.query_by_label("Playlist name").is_none());
}

#[test]
fn save_over_an_existing_name_asks_first() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Late", &files);
    open_now_playing(&mut f);
    save_queue_as(&mut f, "Late");
    f.harness.get_by_label("Replace \"Late\"?");
    let file = playlists_dir(&f).join("Late.m3u8");
    assert_eq!(
        std::fs::read_to_string(&file)
            .unwrap()
            .matches("#EXTINF")
            .count(),
        1,
        "unchanged until confirmed"
    );
    f.harness
        .get_by_role_and_label(Role::Button, "Replace")
        .click();
    f.harness.run();
    assert_eq!(
        std::fs::read_to_string(&file)
            .unwrap()
            .matches("#EXTINF")
            .count(),
        KIND_OF_BLUE.len()
    );
}

#[test]
fn delete_removes_at_once_and_undo_brings_it_back() {
    let mut f = library();
    let files = real_files(&f, &["a", "b"]);
    save_playlist(&f, "Mix", &files);
    let file = playlists_dir(&f).join("Mix.m3u8");
    let before = std::fs::read(&file).unwrap();
    open_playlist(&mut f, "Mix");
    more(&mut f, "Mix", "Delete playlist");
    assert!(!file.exists());
    assert_eq!(f.harness.state().nav().current(), &Page::Playlists);
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Mix")
            .is_none()
    );
    f.harness.get_by_label("Deleted Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    f.harness.get_by_role_and_label(Role::Button, "Mix");
}

#[test]
fn create_open_rename_delete_and_undo() {
    let mut f = library();
    tab(&mut f, "Playlists");
    click_new_playlist(&mut f, "Fresh");
    tab(&mut f, "Playlists");
    open_playlist(&mut f, "Fresh");
    f.harness.get_by_label("No tracks yet · Edited just now");
    rename_open_playlist(&mut f, "Renamed");
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Playlist("Renamed".into())
    );
    more(&mut f, "Renamed", "Delete playlist");
    assert!(!playlists_dir(&f).join("Renamed.m3u8").exists());
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    assert!(playlists_dir(&f).join("Renamed.m3u8").exists());
    f.harness.get_by_role_and_label(Role::Button, "Renamed");
}

#[test]
fn the_list_is_a_grid_of_tiles_after_the_new_playlist_tile() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix A", &files);
    save_playlist(&f, "Mix B", &files);
    tab(&mut f, "Playlists");
    let new = f
        .harness
        .get_by_role_and_label(Role::Button, "New playlist")
        .rect();
    let a = f
        .harness
        .get_by_role_and_label(Role::Button, "Mix A")
        .rect();
    let b = f
        .harness
        .get_by_role_and_label(Role::Button, "Mix B")
        .rect();
    // One row of square-ish tiles, left to right.
    assert!(new.right() < a.left() && a.right() < b.left());
    assert!((new.top() - a.top()).abs() < 1.0 && (a.top() - b.top()).abs() < 1.0);
    assert!((a.width() - new.width()).abs() < 1.0);
}

/// The open playlist's cover and its first row.
fn cover_and_first_row(f: &Fixture) -> (egui::Rect, egui::Rect) {
    let cover = f
        .harness
        .get_by_role_and_label(Role::Image, "Cover of Mix")
        .rect();
    let row = f.harness.get_by_role_and_label(Role::ListItem, "a").rect();
    (cover, row)
}

#[test]
fn at_expanded_the_playlist_cover_sits_beside_the_rows() {
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 800.0), false);
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    let (cover, row) = cover_and_first_row(&f);
    assert!(cover.right() < row.left(), "cover {cover:?}, row {row:?}");
    assert!(row.top() < cover.bottom(), "cover {cover:?}, row {row:?}");
}

#[test]
fn at_medium_the_playlist_cover_sits_above_the_rows() {
    let mut f = fixture_sized(tracks(), egui::vec2(640.0, 800.0), false);
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    let (cover, row) = cover_and_first_row(&f);
    assert!(cover.bottom() < row.top(), "cover {cover:?}, row {row:?}");
}

#[test]
fn an_unreadable_playlist_offers_only_delete() {
    let mut f = library();
    std::fs::create_dir_all(playlists_dir(&f)).unwrap();
    std::fs::write(playlists_dir(&f).join("Bad.m3u8"), [0xff, 0xfe, 0x00]).unwrap();
    open_playlist(&mut f, "Bad");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Play playlist")
            .is_none()
    );
    f.harness
        .get_by_role_and_label(Role::Button, "More options for Bad")
        .click();
    f.harness.run();
    assert_eq!(f.menu_labels(), ["Delete playlist"]);
}

#[test]
fn rename_changes_the_file_name() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    save_playlist(&f, "Other", &files);
    open_playlist(&mut f, "Mix");
    more(&mut f, "Mix", "Rename…");
    // Onto an existing playlist: refused, the dialog stays with the error.
    f.harness.get_by_label("Playlist name").type_text("Other");
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Rename")
        .click();
    f.harness.run();
    f.harness.get_by_label_contains("already exists");
    assert!(playlists_dir(&f).join("Mix.m3u8").exists());
    assert!(playlists_dir(&f).join("Other.m3u8").exists());
    f.harness.get_by_label("Playlist name").focus();
    f.harness.run();
    f.harness.key_press_modifiers(CTRL, egui::Key::A);
    f.harness.run();
    f.harness.get_by_label("Playlist name").type_text("Renamed");
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Rename")
        .click();
    f.harness.run();
    assert!(!playlists_dir(&f).join("Mix.m3u8").exists());
    assert!(playlists_dir(&f).join("Renamed.m3u8").exists());
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Playlist("Renamed".into())
    );
}

#[test]
fn reopening_a_playlist_rereads_its_files() {
    let mut f = library();
    let files = real_files(&f, &["a", "c"]);
    save_playlist(&f, "Trip", &files);
    open_playlist(&mut f, "Trip");
    std::fs::remove_file(&files[0]).unwrap();
    tab(&mut f, "Home");
    open_playlist(&mut f, "Trip");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, .. }) => {
            let titles: Vec<_> = items.iter().map(|i| i.title.as_str()).collect();
            assert_eq!(titles, ["c"]);
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn back_after_a_delete_skips_the_list_it_left() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Trip", &files);
    open_playlist(&mut f, "Trip");
    more(&mut f, "Trip", "Delete playlist");
    assert_eq!(f.harness.state().nav().current(), &Page::Playlists);
    f.harness.get_by_label("Back").click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
}

fn add_track_to(f: &mut Fixture, title: &str, playlist: &str) {
    f.right_click_track(title);
    f.menu_item("Add to playlist");
    f.menu_item(playlist);
}

#[test]
fn add_to_playlist_adds_and_says_so() {
    let mut f = library();
    let files = mix_with_one_file(&f);
    f.open_album("Kind of Blue");
    add_track_to(&mut f, "Blue in Green", "Mix");
    let all = album_items(&f, "Kind of Blue");
    assert_eq!(mix_paths(&f), vec![files[0].clone(), all[2].path.clone()]);
    f.harness.get_by_label("Added 1 track to Mix");
    // The selection stays.
    assert_eq!(album_selection(&f, "Kind of Blue"), vec![2]);
}

#[test]
fn add_again_says_already_in() {
    let mut f = library();
    mix_with_one_file(&f);
    f.open_album("Kind of Blue");
    add_track_to(&mut f, "Blue in Green", "Mix");
    let before = std::fs::read(playlists_dir(&f).join("Mix.m3u8")).unwrap();
    add_track_to(&mut f, "Blue in Green", "Mix");
    f.harness.get_by_label("Already in Mix");
    assert_eq!(
        std::fs::read(playlists_dir(&f).join("Mix.m3u8")).unwrap(),
        before
    );
}

#[test]
fn add_some_already_there_counts_them() {
    let mut f = library();
    mix_with_one_file(&f);
    f.open_album("Kind of Blue");
    add_track_to(&mut f, "Blue in Green", "Mix");
    f.click_track_with("So What", Modifiers::NONE);
    f.click_track_with("Blue in Green", CTRL);
    add_track_to(&mut f, "Blue in Green", "Mix");
    f.harness
        .get_by_label("Added 1 track to Mix (1 already there)");
    f.click_track_with("All Blues", CTRL);
    add_track_to(&mut f, "All Blues", "Mix");
    f.harness
        .get_by_label("Added 1 track to Mix (2 already there)");
}

#[test]
fn notice_expires() {
    let mut f = library();
    mix_with_one_file(&f);
    f.open_album("Kind of Blue");
    add_track_to(&mut f, "Blue in Green", "Mix");
    f.harness.get_by_label("Added 1 track to Mix");
    f.advance(5.0);
    assert!(f.harness.query_by_label("Added 1 track to Mix").is_none());
}

#[test]
fn new_playlist_from_the_menu_creates_and_adds() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("Blue in Green");
    f.menu_item("Add to playlist");
    f.menu_item("New playlist…");
    f.harness.get_by_label("Playlist name").type_text("Fresh");
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Create")
        .click();
    f.harness.run();
    let all = album_items(&f, "Kind of Blue");
    let got = bp_gui::playlists::read(&playlists_dir(&f), "Fresh").unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].path, all[2].path);
    assert!(f.harness.query_by_label("Playlist name").is_none());
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
    f.harness.get_by_label("Added 1 track to Fresh");
}

#[test]
fn album_menu_lists_playlists_from_disk() {
    let mut f = library();
    mix_with_one_file(&f);
    f.open_album("Kind of Blue");
    f.right_click_track("Blue in Green");
    f.menu_item("Add to playlist");
    assert!(f.menu_labels().contains(&"Mix".to_owned()));
}

#[test]
fn add_to_a_deleted_playlist_shows_the_error() {
    let mut f = library();
    mix_with_one_file(&f);
    f.open_album("Kind of Blue");
    f.right_click_track("Blue in Green");
    f.menu_item("Add to playlist");
    std::fs::remove_file(playlists_dir(&f).join("Mix.m3u8")).unwrap();
    f.menu_item("Mix");
    f.harness
        .get_by_label("Couldn't change Mix: Mix no longer exists");
    assert!(!playlists_dir(&f).join("Mix.m3u8").exists());
}

#[test]
fn open_page_rereads_after_a_plugin_save() {
    let mut f = library();
    let files = real_files(&f, &["a", "b"]);
    save_playlist(&f, "Mix", &files[..1]);
    open_playlist(&mut f, "Mix");
    assert!(
        f.harness
            .query_by_role_and_label(Role::ListItem, "b")
            .is_none()
    );
    // Changed outside nil; the page has no file watching.
    save_playlist(&f, "Mix", &files);
    let so_what = PathBuf::from("/music/Miles Davis/Kind of Blue/So What.flac");
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlaylistsSave {
            name: "Mix".into(),
            paths: vec![so_what],
        });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    f.harness.get_by_role_and_label(Role::ListItem, "b");
}

fn click_new_playlist(f: &mut Fixture, name: &str) {
    f.harness
        .get_by_role_and_label(Role::Button, "New playlist")
        .click();
    f.harness.run();
    f.harness.get_by_label("Playlist name").type_text(name);
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Create")
        .click();
    f.harness.run();
}

#[test]
fn new_playlist_button_creates_and_opens_an_empty_playlist() {
    let mut f = library();
    tab(&mut f, "Playlists");
    click_new_playlist(&mut f, "Fresh");
    assert!(playlists_dir(&f).join("Fresh.m3u8").exists());
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Playlist("Fresh".into())
    );
    f.harness
        .get_by_label("No tracks yet. Right-click a track and choose Add to playlist.");
}

#[test]
fn new_playlist_dialog_refuses_a_taken_name() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    tab(&mut f, "Playlists");
    click_new_playlist(&mut f, "Mix");
    f.harness.get_by_label_contains("already exists");
    assert_eq!(f.harness.state().nav().current(), &Page::Playlists);
    // The existing playlist is untouched.
    let got = bp_gui::playlists::read(&playlists_dir(&f), "Mix").unwrap();
    assert_eq!(got.len(), 1);
}

#[test]
fn playing_playlist_page_says_changes_apply_next_time() {
    let mut f = library();
    let files = real_files(&f, &["a", "b"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    assert!(matches!(f.last_sent(), Some(PlayerCommand::Play { .. })));
    f.harness.get_by_label(PLAYING_NOW);
    // Another playlist is not the one playing.
    save_playlist(&f, "Other", &files);
    tab(&mut f, "Playlists");
    f.harness
        .get_by_role_and_label(Role::Button, "Other")
        .click();
    f.harness.run();
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
    // Stop ends it.
    open_playlist(&mut f, "Mix");
    f.harness.get_by_label(PLAYING_NOW);
    f.harness.state_mut().send(PlayerCommand::Stop);
    f.harness.run();
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
}

#[test]
fn queue_finished_drops_the_playing_now_line() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    f.harness.get_by_label(PLAYING_NOW);
    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::QueueFinished));
    f.harness.run();
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
}

#[test]
fn playing_an_album_drops_the_playing_now_line() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    f.harness.get_by_label(PLAYING_NOW);
    tab(&mut f, "Albums");
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Button, "Play album")
        .click();
    f.harness.run();
    open_playlist(&mut f, "Mix");
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
}

#[test]
fn plugin_save_of_a_new_name_refreshes_the_playlist_list() {
    let mut f = library();
    tab(&mut f, "Playlists");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Fresh")
            .is_none()
    );
    let so_what = PathBuf::from("/music/Miles Davis/Kind of Blue/So What.flac");
    let result = f
        .harness
        .state_mut()
        .answer_plugin_call(Call::PlaylistsSave {
            name: "Fresh".into(),
            paths: vec![so_what],
        });
    assert!(result.is_ok(), "{result:?}");
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Button, "Fresh");
}

fn rename_open_playlist(f: &mut Fixture, to: &str) {
    let name = match f.harness.state().nav().current() {
        Page::Playlist(name) => name.clone(),
        other => panic!("no playlist open: {other:?}"),
    };
    more(f, &name, "Rename…");
    f.harness.get_by_label("Playlist name").focus();
    f.harness.run();
    f.harness.key_press_modifiers(CTRL, egui::Key::A);
    f.harness.run();
    f.harness.get_by_label("Playlist name").type_text(to);
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Rename")
        .click();
    f.harness.run();
}

#[test]
fn playing_now_follows_a_rename_and_not_a_new_playlist_of_the_old_name() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    rename_open_playlist(&mut f, "Foo");
    f.harness.get_by_label(PLAYING_NOW);
    // A new playlist with the old name is not what is playing.
    save_playlist(&f, "Mix", &files);
    tab(&mut f, "Playlists");
    f.harness.get_by_role_and_label(Role::Button, "Mix").click();
    f.harness.run();
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
}

#[test]
fn playing_now_ends_when_the_playlist_is_deleted() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "Play playlist")
        .click();
    f.harness.run();
    more(&mut f, "Mix", "Delete playlist");
    save_playlist(&f, "Mix", &files);
    tab(&mut f, "Playlists");
    f.harness.get_by_role_and_label(Role::Button, "Mix").click();
    f.harness.run();
    assert!(f.harness.query_by_label(PLAYING_NOW).is_none());
}

#[test]
fn the_playlist_pages_stay_on_the_pixel_grid() {
    // The fluid grid's gaps are fractional at both widths.
    for size in [egui::vec2(1280.0, 800.0), egui::vec2(640.0, 800.0)] {
        let mut f = fixture_sized(tracks(), size, false);
        let files = real_files(&f, &["a", "b", "c"]);
        save_playlist(&f, "Mix", &files);
        save_playlist(&f, "Empty", &[]);
        tab(&mut f, "Playlists");
        assert_on_pixel_grid(&f.harness);
        open_playlist(&mut f, "Mix");
        assert_on_pixel_grid(&f.harness);
    }
}

/// A mosaic of several covers loads each once: the page settles instead of reloading
/// one cover after another.
#[test]
fn a_playlist_page_with_several_covers_settles() {
    let mut f = library();
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(8, 8, image::Rgba([9, 9, 9, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    for album in f.lib.albums(None) {
        f.lib.set_art(album.id, png.get_ref().clone());
    }
    let paths = [
        PathBuf::from("/music/Miles Davis/Kind of Blue/So What.flac"),
        PathBuf::from("/music/Radiohead/Kid A/Everything in Its Right Place.flac"),
        PathBuf::from("/music/Test Artist/Test Tones/Tone 256.dsf"),
    ];
    save_playlist(&f, "Mix", &paths);
    // `run` panics if the page never stops repainting.
    open_playlist(&mut f, "Mix");
    for _ in 0..20 {
        f.harness.run();
        std::thread::sleep(Duration::from_millis(10));
    }
}
