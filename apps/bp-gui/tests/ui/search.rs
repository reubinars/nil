//! Search: the field, its results and their menus.

use super::*;

#[test]
fn ctrl_f_focuses_search() {
    let mut f = library();
    f.harness.key_press_modifiers(CTRL, egui::Key::F);
    f.harness.run();
    assert!(f.harness.get_by_label("Search").is_focused());
}

/// Types `text` in the search field without pressing Enter.
fn type_in_search(f: &mut Fixture, text: &str) {
    f.harness.get_by_label("Search").focus();
    f.harness.run();
    f.harness.get_by_label("Search").type_text(text);
    f.harness.run();
}

/// Types `text` in the search field and presses Enter for its results page.
fn type_search(f: &mut Fixture, text: &str) {
    type_in_search(f, text);
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
}

fn suggestion_labels(f: &Fixture) -> Vec<String> {
    f.harness
        .query_all_by_role(Role::ListBoxOption)
        .filter_map(|n| n.accesskit_node().label())
        .collect()
}

#[test]
fn typing_shows_suggestions_and_clearing_hides_them() {
    let mut f = library();
    tab(&mut f, "Artists");
    type_in_search(&mut f, "blue");
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
    f.harness
        .get_by_role_and_label(Role::ListBox, "Suggestions");
    let labels = suggestion_labels(&f);
    assert!(labels.iter().any(|l| l == "Kind of Blue"), "{labels:?}");
    assert!(labels.iter().any(|l| l == "Blue in Green"), "{labels:?}");
    assert_eq!(
        labels.last().map(String::as_str),
        Some("See all results for “blue”")
    );
    for _ in 0..4 {
        f.harness.key_press(egui::Key::Backspace);
        f.harness.run();
    }
    assert!(f.harness.query_by_label("Suggestions").is_none());
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
}

#[test]
fn a_suggestion_is_picked_by_keyboard() {
    let mut f = library();
    let kob = album_id(&f, "Kind of Blue");
    type_in_search(&mut f, "kind");
    f.harness.key_press(egui::Key::ArrowDown);
    f.harness.run();
    let row = f
        .harness
        .get_by_role_and_label(Role::ListBoxOption, "Kind of Blue");
    assert_eq!(row.accesskit_node().is_selected(), Some(true));
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Album { album: kob }
    );
    assert!(f.harness.query_by_label("Suggestions").is_none());
}

#[test]
fn a_suggestion_is_picked_by_click() {
    let mut f = library();
    let kob = album_id(&f, "Kind of Blue");
    type_in_search(&mut f, "kind");
    f.harness
        .get_by_role_and_label(Role::ListBoxOption, "Kind of Blue")
        .click();
    f.harness.run();
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Album { album: kob }
    );
    assert!(f.harness.query_by_label("Suggestions").is_none());
}

#[test]
fn esc_closes_the_suggestions_then_clears_the_field() {
    let mut f = library();
    type_in_search(&mut f, "blue");
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(f.harness.query_by_label("Suggestions").is_none());
    assert_eq!(
        f.harness.get_by_label("Search").value().as_deref(),
        Some("blue")
    );
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert_eq!(
        f.harness.get_by_label("Search").value().as_deref(),
        Some("")
    );
    assert!(f.harness.get_by_label("Search").is_focused());
}

#[test]
fn enter_opens_the_results_on_all_and_the_tabs_switch_them() {
    let mut f = library();
    tab(&mut f, "Artists");
    type_search(&mut f, "blue");
    assert_eq!(
        f.harness.state().nav().current(),
        &Page::Search("blue".into())
    );
    let selected = |f: &Fixture, label: &str| {
        f.harness
            .get_by_role_and_label(Role::Tab, label)
            .accesskit_node()
            .is_selected()
    };
    assert_eq!(selected(&f, "All results"), Some(true));
    assert_eq!(selected(&f, "Track results"), Some(false));
    f.harness.get_by_role_and_label(Role::Heading, "Albums");
    f.harness.get_by_role_and_label(Role::Heading, "Tracks");

    f.harness
        .get_by_role_and_label(Role::Tab, "Track results")
        .click();
    f.harness.run();
    assert_eq!(selected(&f, "Track results"), Some(true));
    assert!(
        f.harness
            .query_by_role_and_label(Role::Heading, "Albums")
            .is_none()
    );
    f.harness
        .get_by_role_and_label(Role::ListItem, "Blue in Green");

    f.harness
        .get_by_role_and_label(Role::Tab, "Album results")
        .click();
    f.harness.run();
    assert!(f.harness.query_by_role(Role::ListItem).is_none());
    f.harness.get_by_label("Kind of Blue");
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
            "Go to artist",
            "File info"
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

/// Every stroked rect painted this frame, nested shapes included.
fn stroked_rects(f: &Fixture) -> Vec<egui::Rect> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            egui::Shape::Rect(r) if r.stroke.width > 0.0 => out.push(r.rect),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Focus shows as the field's brighter fill: no outline around it (the approved
/// mockup has none).
#[test]
fn the_focused_search_field_has_no_outline() {
    let mut f = library();
    type_in_search(&mut f, "blue");
    let field = f.harness.get_by_label("Search");
    assert!(field.is_focused());
    let text = field.rect();
    let around: Vec<_> = stroked_rects(&f)
        .into_iter()
        .filter(|r| r.contains_rect(text))
        .collect();
    assert!(around.is_empty(), "an outline around the field: {around:?}");
}

#[test]
fn clicking_the_lens_opens_the_field_with_the_keyboard_in_it() {
    let mut f = library();
    let field = f.harness.get_by_label("Search").rect();
    // The lens sits just left of the field, 40 px wide.
    let lens = egui::pos2(field.left() - 20.0, field.center().y);
    pointer(&mut f, lens, None);
    pointer(&mut f, lens, Some(true));
    pointer(&mut f, lens, Some(false));
    f.advance(0.5);
    assert!(f.harness.get_by_label("Search").is_focused());
    assert!(f.harness.get_by_label("Search").rect().width() > 100.0);
}
