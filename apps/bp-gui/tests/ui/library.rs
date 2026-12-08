//! Library pages: first run, scanning, the album grid, the Home, Albums and Artists pages, album pages and the album tile menu.

use super::*;

#[test]
fn first_run_shows_add_folder_and_adds_it() {
    let mut f = fixture(Vec::new(), Some(PathBuf::from("/music")));
    f.harness.get_by_label("Add music folder").click();
    f.harness.run();
    assert_eq!(f.lib.folders(), vec![PathBuf::from("/music")]);
    assert!(f.harness.query_by_label("Add music folder").is_none());
}

#[test]
fn first_run_add_refreshes_the_grid_without_a_status_change() {
    // The scan finished between frames: the status went Done -> Done.
    let mut f = fixture_with(Vec::new(), Vec::new(), Some(PathBuf::from("/music")));
    f.harness.run();
    f.lib.set_tracks(tracks());
    f.harness.get_by_label("Add music folder").click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Kind of Blue");
}

#[test]
fn first_run_add_does_not_refresh_every_frame_while_scanning() {
    let mut f = fixture_with(Vec::new(), Vec::new(), Some(PathBuf::from("/music")));
    f.harness.run();
    f.lib
        .set_scan_status(ScanStatus::Scanning { done: 0, total: 10 });
    f.harness.get_by_label("Add music folder").click();
    f.harness.run_steps(2);
    let reads = f.lib.artist_reads();
    f.harness.run_steps(10);
    assert_eq!(
        f.lib.artist_reads(),
        reads,
        "no refresh without a status change"
    );
    // The scan ends: one refresh picks up the new index.
    f.lib.set_tracks(tracks());
    f.lib.set_scan_status(ScanStatus::Done { unreadable: 0 });
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Kind of Blue");
}

#[test]
fn first_run_cancelled_pick_adds_nothing() {
    let mut f = fixture(Vec::new(), None);
    f.harness.get_by_label("Add music folder").click();
    f.harness.run();
    assert!(f.lib.folders().is_empty());
    f.harness.get_by_label("Add music folder");
}

#[test]
fn grid_shows_all_albums_without_selection() {
    let f = library();
    f.harness
        .get_by_role_and_label(Role::Button, "Kind of Blue");
    f.harness.get_by_role_and_label(Role::Button, "Kid A");
    assert!(f.harness.query_by_label("Add music folder").is_none());
}

#[test]
fn albums_page_shows_heading_count_and_format_tags() {
    let mut f = library();
    tab(&mut f, "Albums");
    f.harness.get_by_label("Albums 3 albums");
    f.harness.get_by_label("16/44.1");
    f.harness.get_by_label("Mixed");
}

#[test]
fn artists_page_opens_an_artist() {
    let mut f = library();
    let miles = f
        .lib
        .artists()
        .into_iter()
        .find(|(_, n)| n == "Miles Davis")
        .unwrap()
        .0;
    tab(&mut f, "Artists");
    f.harness.get_by_label("Artists 3 artists");
    f.harness
        .get_by_role_and_label(Role::Button, "Miles Davis")
        .click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles));
    f.harness
        .get_by_role_and_label(Role::Heading, "Miles Davis");
    f.harness.get_by_label("1 album");
    f.harness
        .get_by_role_and_label(Role::Button, "Kind of Blue");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Kid A")
            .is_none()
    );
}

#[test]
fn long_artist_heading_stays_in_the_window_with_its_count_visible() {
    let artist =
        "Wiener Philharmoniker, Herbert von Karajan, Anne-Sophie Mutter, Mstislav Rostropovich";
    let mut f = fixture_sized(
        vec![st(artist, "Triple Concerto", "Allegro", 1)],
        egui::vec2(900.0, 600.0),
        false,
    );
    f.harness.run();
    tab(&mut f, "Artists");
    f.harness
        .get_by_role_and_label(Role::Button, artist)
        .click();
    f.harness.run();
    let heading = f.harness.get_by(|n| {
        n.role() == Role::Heading && n.label().is_some_and(|l| l.starts_with("Wiener"))
    });
    let r = heading.accesskit_node().bounding_box().unwrap();
    assert!(r.x1 <= 900.0, "{r:?}");
    f.harness.get_by_label("1 album");
}

#[test]
fn clicking_tile_opens_album_page() {
    let mut f = library();
    let kob = f
        .lib
        .albums(None)
        .into_iter()
        .find(|a| a.title == "Kind of Blue")
        .unwrap()
        .id;
    f.harness
        .get_by_role_and_label(Role::Button, "Kind of Blue")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Album { album: kob }
    );
}

#[test]
fn pages_run_under_the_floating_bar() {
    let many: Vec<_> = (1..=24)
        .map(|i| st(&format!("Artist {i:02}"), &format!("Album {i:02}"), "t", 1))
        .collect();
    let mut f = fixture_with(many, vec![PathBuf::from("/music")], None);
    f.harness.run();
    tab(&mut f, "Albums");
    f.open_album("Album 01");
    f.double_click_track("t");
    f.advance(0.4);
    f.harness.get_by_label("Back").click();
    f.harness.run();
    let bar = pill(&f);
    assert_eq!(
        bar.bottom(),
        780.0,
        "the pill floats over the window's foot"
    );
    // The grid is drawn down to the window bottom, under the bar, not cut off above it.
    let page_clip_bottom = f
        .harness
        .output()
        .shapes
        .iter()
        .filter(|c| match &c.shape {
            egui::Shape::Text(t) => t.galley.text().starts_with("Album "),
            _ => false,
        })
        .map(|c| c.clip_rect.bottom())
        .fold(0.0f32, f32::max);
    assert_eq!(page_clip_bottom, 800.0, "the page runs under the pill");
    // Scrolled to the end, the last row clears the controls.
    for _ in 0..10 {
        wheel(&mut f, egui::pos2(640.0, 300.0), -2000.0);
    }
    let last = f
        .harness
        .get_by_role_and_label(Role::Button, "Album 24")
        .rect();
    assert!(
        last.bottom() <= bar.top(),
        "last tile {last:?} under the pill {bar:?}"
    );
}

#[test]
fn grid_starts_at_the_top_and_fills_the_row() {
    let f = library();
    let tile = f
        .harness
        .get_by_role_and_label(Role::Button, "Kind of Blue")
        .rect();
    // Under the 56 px top bar, the page margin and the heading.
    assert!(tile.top() < 200.0, "first tile starts at {}", tile.top());
    assert!(f.harness.query_by_label("Tile size").is_none());
}

#[test]
fn album_tiles_and_their_gaps_follow_the_window_width() {
    use bp_gui::theme::{gap_x, tile_size};
    for width in [720.0, 1280.0, 1800.0] {
        let f = fixture_sized(tracks(), egui::vec2(width, 800.0), false);
        let mut tiles: Vec<egui::Rect> = ["Kind of Blue", "Kid A", "Test Tones"]
            .iter()
            .map(|t| f.harness.get_by_role_and_label(Role::Button, t).rect())
            .collect();
        tiles.sort_by(|a, b| a.left().total_cmp(&b.left()));
        let side = tiles[0].width();
        assert!(
            side >= tile_size(width).floor(),
            "at {width}: tile {side} < {}",
            tile_size(width)
        );
        assert!(
            side < 2.0 * tile_size(width),
            "at {width}: tile {side} should be one column's share"
        );
        let gap = tiles[1].left() - tiles[0].right();
        assert!(
            (gap - gap_x(width)).abs() < 1.0,
            "at {width}: gap {gap} != {}",
            gap_x(width)
        );
    }
}

#[test]
fn home_is_the_start_page_and_lists_newest_albums_first() {
    let mut tracks = tracks();
    for t in &mut tracks {
        t.modified_ns = match t.album.as_deref() {
            Some("Kid A") => 300,
            Some("Test Tones") => 200,
            _ => 100,
        };
    }
    let mut f = fixture_with(tracks, vec![PathBuf::from("/music")], None);
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
    f.harness.get_by_label("Recently added");
    let order: Vec<f32> = ["Kid A", "Test Tones", "Kind of Blue"]
        .iter()
        .map(|t| {
            f.harness
                .get_by_role_and_label(Role::Button, t)
                .rect()
                .left()
        })
        .collect();
    assert!(order.is_sorted(), "{order:?}");
    f.open_album("Kid A");
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
}

#[test]
fn ticks_only_while_scanning() {
    // No albums, so no art loads ask for repaints.
    let mut f = fixture_with(Vec::new(), vec![PathBuf::from("/music")], None);
    f.harness.step();
    assert!(repaint_delay(&f.harness) > Duration::from_secs(1));
    f.lib
        .set_scan_status(ScanStatus::Scanning { done: 1, total: 9 });
    f.harness.step();
    assert!(repaint_delay(&f.harness) <= Duration::from_millis(250));
    f.lib.set_scan_status(ScanStatus::Done { unreadable: 0 });
    f.harness.step();
    f.harness.step();
    assert!(repaint_delay(&f.harness) > Duration::from_secs(1));
}

#[test]
fn rescan_refreshes_the_grid() {
    let mut f = library();
    f.lib.set_tracks(vec![st(
        "Bill Evans",
        "Sunday at the Village Vanguard",
        "Gloria's Step",
        1,
    )]);
    f.lib.set_scan_status(ScanStatus::Idle);
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Sunday at the Village Vanguard");
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Kind of Blue")
            .is_none()
    );
}

#[test]
fn finished_scan_retries_missing_art() {
    let mut f = library();
    let kob = f
        .lib
        .albums(None)
        .into_iter()
        .find(|a| a.title == "Kind of Blue")
        .unwrap()
        .id;
    let thumb = f
        .dir
        .path()
        .join("thumbs")
        .join(format!("{:016x}.png", kob.0));
    // Let the first (missing) art loads finish.
    for _ in 0..20 {
        f.harness.run();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!thumb.exists());
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(8, 8, image::Rgba([9, 9, 9, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    f.lib.set_art(kob, png.into_inner());
    f.lib
        .set_scan_status(ScanStatus::Scanning { done: 0, total: 1 });
    f.harness.run();
    f.lib.set_scan_status(ScanStatus::Done { unreadable: 0 });
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !thumb.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "art never re-requested"
        );
        f.harness.run();
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn album_header_play_button_plays_from_the_first_track() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Button, "Play album")
        .click();
    f.harness.run();
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(start, 0);
            assert_eq!(items.len(), 5);
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn album_header_artist_link_opens_the_artist() {
    let mut f = library();
    let miles = f
        .lib
        .artists()
        .into_iter()
        .find(|(_, n)| n == "Miles Davis")
        .unwrap()
        .0;
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Link, "Miles Davis")
        .click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Artist(miles));
}

#[test]
fn album_header_shows_facts() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Heading, "Kind of Blue");
    f.harness.get_by_label("5 tracks");
    f.harness.get_by_label("25 min");
    f.harness.get_by_label("FLAC 16/44.1");
}

#[test]
fn long_cjk_title_does_not_widen_the_page() {
    let album = "長".repeat(200);
    let artist = "あ".repeat(120);
    let mut f = fixture_sized(
        vec![st(&artist, &album, "曲", 1)],
        egui::vec2(1280.0, 800.0),
        true,
    );
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, &album)
        .click();
    f.harness.run();
    let width = 1280.0;
    // Physical bounds; the harness draws at 1 pixel per point.
    for node in f.harness.root().children_recursive() {
        let Some(r) = node.accesskit_node().bounding_box() else {
            continue;
        };
        assert!(r.x1 <= width + 0.5, "{node:?} reaches {}", r.x1);
    }
}

#[test]
fn esc_returns_to_grid_at_same_scroll() {
    let many: Vec<_> = (0..40)
        .map(|i| st("Artist", &format!("Album {i:02}"), "t", 1))
        .collect();
    let mut f = fixture_with(many, vec![PathBuf::from("/music")], None);
    for _ in 0..4 {
        f.harness
            .get_all_by(|n| {
                n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Album"))
            })
            .next()
            .unwrap()
            .scroll_down();
        f.harness.run();
    }
    let before = f
        .harness
        .get_by_role_and_label(Role::Button, "Album 14")
        .rect();
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Album 00")
            .is_none(),
        "the grid scrolled"
    );
    f.open_album("Album 14");
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Home | Page::Albums | Page::Artist(_)
    ));
    let after = f
        .harness
        .get_by_role_and_label(Role::Button, "Album 14")
        .rect();
    assert_eq!(before, after);

    // The Back button and Backspace leave the page too.
    f.open_album("Album 14");
    f.harness.get_by_label("Back").click();
    f.harness.run();
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Home | Page::Albums | Page::Artist(_)
    ));
    f.open_album("Album 14");
    f.harness.key_press(egui::Key::Backspace);
    f.harness.run();
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Home | Page::Albums | Page::Artist(_)
    ));
}

#[test]
fn album_tile_right_click_shows_the_album_menu() {
    let mut f = library();
    f.right_click_tile("Kind of Blue");
    assert_eq!(f.menu_labels(), ALBUM_MENU);
    let mut f = library();
    tab(&mut f, "Albums");
    f.right_click_tile("Kind of Blue");
    assert_eq!(f.menu_labels(), ALBUM_MENU);
    // The tile did not open, and nothing was selected.
    assert_eq!(f.harness.state().nav().current(), &Page::Albums);
}

#[test]
fn play_album_from_the_tile_plays_it_in_order() {
    let mut f = library();
    f.right_click_tile("Kind of Blue");
    f.menu_item("Play album");
    let all = album_items(&f, "Kind of Blue");
    match f.last_sent() {
        Some(PlayerCommand::Play { items, start }) => {
            assert_eq!(items, all);
            assert_eq!(start, 0);
        }
        other => panic!("expected Play, got {other:?}"),
    }
}

#[test]
fn album_tile_go_to_artist_opens_the_artist() {
    let mut f = library();
    f.right_click_tile("Kind of Blue");
    f.menu_item("Go to artist");
    assert!(matches!(f.harness.state().nav().current(), Page::Artist(_)));
}

#[test]
fn album_tile_click_still_opens_it() {
    let mut f = library();
    tab(&mut f, "Albums");
    let kob = album_id(&f, "Kind of Blue");
    f.open_album("Kind of Blue");
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Album { album: kob }
    );
}
