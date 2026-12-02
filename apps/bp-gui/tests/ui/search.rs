//! Search: the field, its results and their menus.

use super::*;

#[test]
fn ctrl_f_focuses_search() {
    let mut f = library();
    f.harness.key_press_modifiers(CTRL, egui::Key::F);
    f.harness.run();
    assert!(f.harness.get_by_label("Search").is_focused());
}

fn type_search(f: &mut Fixture, text: &str) {
    f.harness.get_by_label("Search").focus();
    f.harness.run();
    f.harness.get_by_label("Search").type_text(text);
    f.harness.run();
}

#[test]
fn typing_opens_search_and_clearing_returns() {
    let mut f = library();
    tab(&mut f, "Artists");
    type_search(&mut f, "blue");
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Search("blue".into())
    );
    f.harness.get_by_role_and_label(Role::Heading, "Albums");
    f.harness.get_by_role_and_label(Role::Heading, "Tracks");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Heading, "Artists")
            .is_none()
    );
    for _ in 0..4 {
        f.harness.key_press(egui::Key::Backspace);
        f.harness.run();
    }
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
}

#[test]
fn search_field_follows_the_page() {
    let mut f = library();
    type_search(&mut f, "blue");
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    tab(&mut f, "Albums");
    assert_eq!(
        f.harness.get_by_label("Search").value().as_deref(),
        Some("")
    );
    f.harness.get_by_label("Back").click();
    f.harness.run();
    assert_eq!(
        f.harness.get_by_label("Search").value().as_deref(),
        Some("blue")
    );
}

#[test]
fn search_track_click_selects_it() {
    let mut f = library();
    type_search(&mut f, "green");
    f.harness
        .get_by_role_and_label(Role::ListItem, "Blue in Green")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Search("green".into())
    );
    let list = ListId::SearchTracks("green".into());
    assert_eq!(f.harness.state().selection().rows(&list, &[0]), vec![0]);
}

#[test]
fn go_to_album_from_search_selects_the_track() {
    let mut f = library();
    let kob = album_id(&f, "Kind of Blue");
    type_search(&mut f, "green");
    f.right_click_track("Blue in Green");
    f.menu_item("Go to album");
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Album { album: kob }
    );
    // The selection survives the next frames.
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
fn search_track_right_click_shows_go_to_album() {
    let mut f = library();
    type_search(&mut f, "green");
    f.right_click_track("Blue in Green");
    assert_eq!(
        f.menu_labels(),
        [
            "Play",
            "Play next",
            "Add to queue",
            "Add to playlist",
            "Go to album",
            "Go to artist"
        ]
    );
}

#[test]
fn search_track_double_click_plays_its_album_from_it() {
    let mut f = library();
    type_search(&mut f, "green");
    f.double_click_track("Blue in Green");
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(start, 2);
            assert_eq!(items.len(), 5);
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn search_without_hits_says_so() {
    let mut f = library();
    type_search(&mut f, "zzz");
    f.harness.get_by_label("No results for “zzz”");
}

#[test]
fn add_album_to_queue_from_search() {
    let mut f = library();
    type_search(&mut f, "blue");
    f.right_click_tile("Kind of Blue");
    assert_eq!(f.menu_labels(), ALBUM_MENU);
    f.menu_item("Add album to queue");
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Append {
            items: album_items(&f, "Kind of Blue")
        })
    );
}
