//! The menu flyout: its items are menu items, and the arrow keys and Esc drive it and
//! its Add to playlist submenu.

use super::*;
use egui::Key;

/// Opens the menu of the album track `title` from the keyboard.
fn open_by_keyboard(f: &mut Fixture, title: &str) {
    f.harness
        .get_by_role_and_label(Role::ListItem, title)
        .focus();
    f.harness.run();
    f.harness.key_press(Key::Menu);
    f.harness.run();
}

fn press(f: &mut Fixture, key: Key) {
    f.harness.key_press(key);
    f.harness.run();
}

/// The label of the focused menu item.
fn focused(f: &Fixture) -> Option<String> {
    f.harness
        .query_all_by_role(Role::MenuItem)
        .find(|n| n.is_focused())
        .and_then(|n| n.accesskit_node().label())
}

fn menus(f: &Fixture) -> usize {
    f.harness.query_all_by_role(Role::Menu).count()
}

#[test]
fn a_menus_choices_are_menu_items() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("All Blues");
    let items: Vec<String> = f
        .harness
        .get_all_by_role(Role::MenuItem)
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    assert_eq!(
        items,
        [
            "Play",
            "Play next",
            "Add to queue",
            "Add to playlist",
            "Go to artist",
            "File info"
        ]
    );
}

#[test]
fn the_arrow_keys_and_esc_drive_the_menu_and_its_submenu() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    f.open_album("Kind of Blue");
    open_by_keyboard(&mut f, "All Blues");
    assert_eq!(focused(&f).as_deref(), Some("Play"));
    press(&mut f, Key::ArrowDown);
    assert_eq!(focused(&f).as_deref(), Some("Play next"));
    press(&mut f, Key::ArrowUp);
    press(&mut f, Key::ArrowUp);
    // Up from the first item wraps to the last.
    assert_eq!(focused(&f).as_deref(), Some("File info"));
    press(&mut f, Key::ArrowUp);
    press(&mut f, Key::ArrowUp);
    assert_eq!(focused(&f).as_deref(), Some("Add to playlist"));

    // Right opens the submenu on its first item; Left closes it, back on its item.
    press(&mut f, Key::ArrowRight);
    assert_eq!(menus(&f), 2);
    assert_eq!(focused(&f).as_deref(), Some("New playlist…"));
    press(&mut f, Key::ArrowLeft);
    assert_eq!(menus(&f), 1);
    assert_eq!(focused(&f).as_deref(), Some("Add to playlist"));

    // Esc closes only the submenu, then the menu.
    press(&mut f, Key::ArrowRight);
    assert_eq!(menus(&f), 2);
    press(&mut f, Key::Escape);
    assert_eq!(menus(&f), 1);
    assert_eq!(focused(&f).as_deref(), Some("Add to playlist"));
    press(&mut f, Key::Escape);
    assert_eq!(menus(&f), 0);
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
}

#[test]
fn enter_on_a_submenu_item_adds_to_that_playlist() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    f.open_album("Kind of Blue");
    open_by_keyboard(&mut f, "All Blues");
    for _ in 0..3 {
        press(&mut f, Key::ArrowDown);
    }
    press(&mut f, Key::ArrowRight);
    press(&mut f, Key::ArrowDown);
    assert_eq!(focused(&f).as_deref(), Some("Mix"));
    press(&mut f, Key::Enter);
    assert_eq!(menus(&f), 0);
    let got = bp_gui::playlists::read(&playlists_dir(&f), "Mix").unwrap();
    assert_eq!(got.len(), 2);
    f.harness.get_by_label("Added 1 track to Mix");
}

#[test]
fn a_rows_more_options_button_opens_its_menu() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::ListItem, "All Blues")
        .hover();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "More options for All Blues")
        .click();
    f.harness.run();
    assert_eq!(menus(&f), 1);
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
    // The menu acts on that row.
    f.menu_item("Play next");
    assert_eq!(menus(&f), 0);
    let all_blues = album_items(&f, "Kind of Blue").remove(3);
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Insert {
            items: vec![all_blues]
        })
    );
}

#[test]
fn a_focused_more_options_button_opens_its_menu_on_the_first_item() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Button, "More options for All Blues")
        .focus();
    f.harness.run();
    press(&mut f, Key::Enter);
    assert_eq!(menus(&f), 1);
    assert_eq!(focused(&f).as_deref(), Some("Play"));
    press(&mut f, Key::Escape);
    assert_eq!(menus(&f), 0);
}
