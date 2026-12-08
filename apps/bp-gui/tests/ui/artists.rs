//! The Artists wall and an artist's page: opening it from the wall and from each link
//! to it, Play and Shuffle, and its layout at each size class.

use super::*;

fn miles(f: &Fixture) -> bp_gui::backend::ArtistId {
    f.lib
        .artists()
        .into_iter()
        .find(|(_, n)| n == "Miles Davis")
        .unwrap()
        .0
}

fn open_miles_from_the_wall(f: &mut Fixture) {
    tab(f, "Artists");
    f.harness
        .get_by_role_and_label(Role::Button, "Miles Davis")
        .click();
    f.harness.run();
}

#[test]
fn the_wall_opens_an_artist() {
    let mut f = library();
    open_miles_from_the_wall(&mut f);
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
    f.harness
        .get_by_role_and_label(Role::Heading, "Miles Davis");
    f.harness.get_by_role_and_label(Role::Heading, "Albums");
    f.harness.get_by_role_and_label(Role::Heading, "All tracks");
    f.harness
        .get_by_role_and_label(Role::Button, "Kind of Blue");
    for title in KIND_OF_BLUE {
        f.harness.get_by_role_and_label(Role::ListItem, title);
    }
    assert!(
        f.harness
            .query_by_role_and_label(Role::ListItem, "Everything in Its Right Place")
            .is_none()
    );
}

#[test]
fn the_now_playing_artist_link_opens_the_artist() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness
        .get_by_role_and_label(Role::Link, "Miles Davis")
        .click();
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
}

#[test]
fn a_track_menus_go_to_artist_opens_the_artist() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("Go to artist");
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
}

#[test]
fn an_artist_page_rows_go_to_artist_stays_on_the_page() {
    // Tall enough that All tracks is on screen below the shelf.
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 1400.0), false);
    open_miles_from_the_wall(&mut f);
    f.right_click_track("So What");
    f.menu_item("Go to artist");
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
    // Already there: no history entry, so Back returns to the wall.
    f.harness.get_by_label("Back").click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
}

#[test]
fn an_up_next_rows_go_to_artist_leaves_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Go to artist");
    assert!(!f.harness.state().now_playing_open());
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
}

/// Types `text` in the search field and presses Enter for its results page.
fn search_for(f: &mut Fixture, text: &str) {
    f.harness.get_by_label("Search").focus();
    f.harness.run();
    f.harness.get_by_label("Search").type_text(text);
    f.harness.run();
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
}

#[test]
fn a_search_tracks_go_to_artist_opens_the_artist() {
    let mut f = library();
    search_for(&mut f, "green");
    f.right_click_track("Blue in Green");
    f.menu_item("Go to artist");
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
}

#[test]
fn a_search_albums_go_to_artist_opens_the_artist() {
    let mut f = library();
    search_for(&mut f, "blue");
    f.right_click_tile("Kind of Blue");
    f.menu_item("Go to artist");
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles(&f)));
}

#[test]
fn play_artist_plays_every_track_from_the_first() {
    let mut f = library();
    open_miles_from_the_wall(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Play artist")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(start, 0);
            assert_eq!(items, album_items(&f, "Kind of Blue"));
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn shuffle_plays_every_track_once() {
    let mut f = library();
    open_miles_from_the_wall(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Shuffle")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { mut items, start }) => {
            assert_eq!(start, 0);
            let mut want = album_items(&f, "Kind of Blue");
            items.sort_by(|a, b| a.path.cmp(&b.path));
            want.sort_by(|a, b| a.path.cmp(&b.path));
            assert_eq!(items, want);
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn a_track_row_plays_from_itself() {
    // Tall enough that All tracks shows without scrolling.
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 1400.0), false);
    open_miles_from_the_wall(&mut f);
    f.double_click_track("Blue in Green");
    match f.last_sent() {
        Some(PlayerCommand::Play { start, .. }) => assert_eq!(start, 2),
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn all_tracks_show_their_album_only_at_expanded() {
    let mut f = library();
    open_miles_from_the_wall(&mut f);
    f.harness.get_by_role_and_label(Role::Label, "Kind of Blue");

    let mut f = fixture_sized(tracks(), egui::vec2(800.0, 600.0), false);
    f.harness.run();
    open_miles_from_the_wall(&mut f);
    assert!(
        f.harness
            .query_by_role_and_label(Role::Label, "Kind of Blue")
            .is_none()
    );
}

#[test]
fn the_info_sits_beside_the_fan_and_under_it_when_narrow() {
    let heading_left = |f: &Fixture| {
        f.harness
            .get_by_role_and_label(Role::Heading, "Miles Davis")
            .rect()
            .left()
    };
    let play_top = |f: &Fixture| {
        f.harness
            .get_by_role_and_label(Role::Button, "Play artist")
            .rect()
            .top()
    };
    let mut wide = library();
    open_miles_from_the_wall(&mut wide);
    let mut narrow = fixture_sized(tracks(), egui::vec2(640.0, 600.0), false);
    narrow.harness.run();
    open_miles_from_the_wall(&mut narrow);
    // Beside: the heading starts well right of the page's edge; under: at it.
    let fan_side_wide = bp_gui::theme::artist_fan_side(1280.0);
    assert!(
        heading_left(&wide) > fan_side_wide,
        "{}",
        heading_left(&wide)
    );
    let fan_side_narrow = bp_gui::theme::artist_fan_side(640.0);
    assert!(heading_left(&narrow) < fan_side_narrow);
    assert!(play_top(&narrow) > fan_side_narrow);
}
