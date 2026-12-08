//! The album page: its layout in each size class, Play and Shuffle, the artist link and
//! More by this artist.

use super::*;
use bp_gui::backend::QueueItem;

/// The open album's cover and its first track's row.
fn cover_and_first_row(f: &Fixture) -> (egui::Rect, egui::Rect) {
    let cover = f
        .harness
        .get_by_role_and_label(Role::Image, "Cover of Kind of Blue")
        .rect();
    let row = f
        .harness
        .get_by_role_and_label(Role::ListItem, KIND_OF_BLUE[0])
        .rect();
    (cover, row)
}

#[test]
fn at_expanded_the_cover_sits_beside_the_tracks() {
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 800.0), false);
    f.open_album("Kind of Blue");
    let (cover, row) = cover_and_first_row(&f);
    assert!(cover.right() < row.left(), "cover {cover:?}, row {row:?}");
    assert!(row.top() < cover.bottom(), "cover {cover:?}, row {row:?}");
}

#[test]
fn at_medium_the_cover_sits_above_the_tracks() {
    let mut f = fixture_sized(tracks(), egui::vec2(800.0, 800.0), false);
    f.open_album("Kind of Blue");
    let (cover, row) = cover_and_first_row(&f);
    assert!(cover.bottom() < row.top(), "cover {cover:?}, row {row:?}");
}

#[test]
fn shuffle_plays_every_track_once_out_of_the_albums_order() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Button, "Shuffle")
        .click();
    f.harness.run();
    let Some(PlayerCommand::Play { items, start }) = f.last_sent() else {
        panic!("no Play sent");
    };
    let titles = |items: &[QueueItem]| items.iter().map(|i| i.title.clone()).collect::<Vec<_>>();
    let album = titles(&album_items(&f, "Kind of Blue"));
    let played = titles(&items);
    assert_eq!(start, 0);
    assert_ne!(played, album);
    let (mut a, mut b) = (album, played);
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

/// Two albums by Ada and one by Bea, in a window tall enough to show More by.
fn two_by_ada() -> Fixture {
    fixture_sized(
        vec![
            st("Ada", "First", "One", 1),
            st("Ada", "Second", "Two", 1),
            st("Bea", "Third", "Three", 1),
        ],
        super::settings::tall(),
        false,
    )
}

#[test]
fn more_by_this_artist_lists_the_artists_other_albums() {
    let mut f = two_by_ada();
    f.open_album("First");
    f.harness
        .get_by_role_and_label(Role::Heading, "More by Ada");
    assert!(f.harness.query_by_label("Third").is_none());
    f.harness
        .get_by_role_and_label(Role::Button, "Second")
        .click();
    f.harness.run();
    f.harness.get_by_role_and_label(Role::Heading, "Second");
}

#[test]
fn an_artist_with_one_album_has_no_more_by() {
    let mut f = two_by_ada();
    f.open_album("Third");
    assert!(f.harness.query_by_label("More by Bea").is_none());
}

/// Clicks the album's tile and steps until the album page shows its cover; returns the
/// tile's art and the cover on that first frame.
fn click_tile_and_catch_the_cover(f: &mut Fixture, title: &str) -> (egui::Rect, egui::Rect) {
    let tile = f.harness.get_by_role_and_label(Role::Button, title).rect();
    let art = egui::Rect::from_min_size(tile.min, egui::Vec2::splat(tile.width()));
    f.harness.get_by_role_and_label(Role::Button, title).click();
    let cover = format!("Cover of {title}");
    for _ in 0..4 {
        f.harness.step();
        if let Some(node) = f.harness.query_by_role_and_label(Role::Image, &cover) {
            return (art, node.rect());
        }
    }
    panic!("the album page never showed its cover");
}

fn cover_rect(f: &Fixture) -> egui::Rect {
    f.harness
        .get_by_role_and_label(Role::Image, "Cover of Kind of Blue")
        .rect()
}

#[test]
fn opening_an_album_flies_its_cover_from_its_tile_to_the_page() {
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 800.0), false);
    let (art, first) = click_tile_and_catch_the_cover(&mut f, "Kind of Blue");
    assert!(
        (first.min - art.min).length() < 1.0 && (first.width() - art.width()).abs() < 1.0,
        "first frame {first:?}, tile {art:?}"
    );
    f.harness.run();
    let landed = cover_rect(&f);
    assert!(
        (landed.min - art.min).length() > 1.0 && landed.width() > art.width(),
        "landed {landed:?}, tile {art:?}"
    );
}

#[test]
fn with_motion_off_the_cover_is_in_place_at_once() {
    let mut f = fixture_sized(tracks(), egui::vec2(1280.0, 800.0), false);
    bp_gui::theme::set_motion_off(&f.harness.ctx, true);
    let (_, first) = click_tile_and_catch_the_cover(&mut f, "Kind of Blue");
    f.harness.run();
    assert_eq!(first, cover_rect(&f));
}

/// Steps until the album page shows `title`'s cover, and returns where it is.
fn step_to_the_cover(f: &mut Fixture, title: &str) -> egui::Rect {
    let cover = format!("Cover of {title}");
    for _ in 0..4 {
        f.harness.step();
        if let Some(node) = f.harness.query_by_role_and_label(Role::Image, &cover) {
            return node.rect();
        }
    }
    panic!("the album page never showed its cover");
}

#[test]
fn a_cover_flies_only_with_its_tiles_own_opening() {
    let mut f = fixture_at_60_fps(tracks(), egui::vec2(1280.0, 800.0));
    click_tile_and_catch_the_cover(&mut f, "Kind of Blue");
    // Back and straight Forward again, well within the flight's time.
    f.harness
        .get_by_role_and_label(Role::Button, "Back")
        .click();
    f.harness.step();
    f.harness
        .key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowRight);
    let first = step_to_the_cover(&mut f, "Kind of Blue");
    f.harness.run();
    assert_eq!(first, cover_rect(&f));
}
