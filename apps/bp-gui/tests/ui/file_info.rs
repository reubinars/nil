//! File info: a read-only dialog from a track's or an album's menu, showing what the
//! library knows about its files.

use super::*;

const KOB: &str = "/music/Miles Davis/Kind of Blue";

/// The value shown beside `label` in the open File info dialog, a read-only text field
/// named by its row; `None` when its row is left out.
fn value(f: &Fixture, label: &str) -> Option<String> {
    let dialog = f.harness.get_by_role_and_label(Role::Dialog, "File info");
    dialog
        .query_by_role_and_label(Role::TextInput, label)
        .map(|n| n.accesskit_node().value().expect("the row has a value"))
}

fn sized(f: &Fixture, title: &str, bytes: u64) {
    f.lib
        .set_file_size(PathBuf::from(format!("{KOB}/{title}.flac")), bytes);
}

#[test]
fn a_tracks_file_info_shows_its_file() {
    let mut f = library();
    // 30 MiB over five minutes.
    sized(&f, "So What", 31_457_280);
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    assert_eq!(value(&f, "Format").as_deref(), Some("FLAC"));
    assert_eq!(
        value(&f, "Resolution").as_deref(),
        Some("16-bit · 44.1 kHz")
    );
    assert_eq!(value(&f, "Bitrate").as_deref(), Some("839 kbps"));
    assert_eq!(value(&f, "Duration").as_deref(), Some("5:00"));
    assert_eq!(value(&f, "Size").as_deref(), Some("30.0 MB"));
    assert_eq!(
        value(&f, "Path").as_deref(),
        Some(format!("{KOB}/So What.flac").as_str())
    );
}

#[test]
fn a_size_the_library_does_not_know_leaves_its_rows_out() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    assert_eq!(value(&f, "Format").as_deref(), Some("FLAC"));
    assert_eq!(value(&f, "Size"), None);
    // The bitrate is worked out from the size.
    assert_eq!(value(&f, "Bitrate"), None);
}

#[test]
fn an_albums_file_info_shows_its_folder() {
    let mut f = library();
    for title in KIND_OF_BLUE {
        sized(&f, title, 31_457_280);
    }
    f.right_click_tile("Kind of Blue");
    f.menu_item("File info");
    assert_eq!(value(&f, "Format").as_deref(), Some("FLAC"));
    assert_eq!(
        value(&f, "Resolution").as_deref(),
        Some("16-bit · 44.1 kHz")
    );
    assert_eq!(value(&f, "Tracks").as_deref(), Some("5"));
    assert_eq!(value(&f, "Duration").as_deref(), Some("25 min"));
    assert_eq!(value(&f, "Size").as_deref(), Some("150 MB"));
    assert_eq!(value(&f, "Folder").as_deref(), Some(KOB));
}

#[test]
fn an_album_with_a_file_of_unknown_size_leaves_size_out() {
    let mut f = library();
    sized(&f, "So What", 31_457_280);
    f.right_click_tile("Kind of Blue");
    f.menu_item("File info");
    assert_eq!(value(&f, "Tracks").as_deref(), Some("5"));
    assert_eq!(value(&f, "Size"), None);
}

#[test]
fn the_path_is_selectable_text() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    let rect = f
        .harness
        .get_by_role_and_label(Role::TextInput, "Path")
        .rect();
    // Drag across the whole path, then copy.
    let from = rect.left_top() + egui::vec2(1.0, 1.0);
    let to = rect.right_bottom() - egui::vec2(1.0, 1.0);
    let press = |f: &mut Fixture, pos, pressed| {
        f.harness
            .input_mut()
            .events
            .push(egui::Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            });
        f.harness.run();
    };
    f.harness.hover_at(from);
    f.harness.run();
    press(&mut f, from, true);
    f.harness.hover_at(to);
    f.harness.run();
    press(&mut f, to, false);
    // The copy is in the frame that sees the event.
    f.harness.input_mut().events.push(egui::Event::Copy);
    f.harness.step();
    let copied: Vec<String> = f
        .harness
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(copied, [format!("{KOB}/So What.flac")]);
}

#[test]
fn close_and_esc_close_file_info() {
    let gone = |f: &Fixture| {
        f.harness
            .query_by_role_and_label(Role::Dialog, "File info")
            .is_none()
    };
    let mut f = library();
    f.right_click_tile("Kind of Blue");
    f.menu_item("File info");
    assert!(!gone(&f));
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(gone(&f));

    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    let dialog = f.harness.get_by_role_and_label(Role::Dialog, "File info");
    let close = dialog.get_by_role_and_label(Role::Button, "Close");
    assert!(close.is_focused(), "Close takes focus");
    close.click();
    f.harness.run();
    assert!(gone(&f));
}

#[test]
fn tab_reaches_each_value() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    let focused = |f: &Fixture| {
        f.harness
            .get_by_role_and_label(Role::Dialog, "File info")
            .query_all_by_role(Role::TextInput)
            .find(|n| n.is_focused())
            .and_then(|n| n.accesskit_node().label())
    };
    let mut reached = Vec::new();
    for _ in 0..8 {
        f.harness.key_press(egui::Key::Tab);
        f.harness.run();
        reached.extend(focused(&f));
    }
    for label in ["Format", "Resolution", "Duration", "Path"] {
        assert!(reached.iter().any(|l| l == label), "{label}: {reached:?}");
    }
}

/// Whether a focus ring is drawn round `rect`.
fn ring_round(f: &Fixture, rect: egui::Rect) -> bool {
    f.harness.output().shapes.iter().any(|c| match &c.shape {
        egui::Shape::Rect(r) => {
            r.stroke.color == bp_gui::theme::FOCUS_RING
                && r.rect.contains_rect(rect)
                && r.rect.area() < rect.expand(8.0).area()
        }
        _ => false,
    })
}

#[test]
fn close_has_focus_but_no_ring_until_the_keyboard_moves_it() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.right_click_track("So What");
    f.menu_item("File info");
    let close = |f: &Fixture| {
        let dialog = f.harness.get_by_role_and_label(Role::Dialog, "File info");
        let close = dialog.get_by_role_and_label(Role::Button, "Close");
        (close.is_focused(), close.rect())
    };
    let (focused, rect) = close(&f);
    assert!(focused, "Close takes focus, for Enter");
    assert!(!ring_round(&f, rect), "no ring on open");

    // Tab round the values back to Close: now it shows its ring.
    for _ in 0..10 {
        f.harness.key_press(egui::Key::Tab);
        f.harness.run();
        if close(&f).0 {
            break;
        }
    }
    let (focused, rect) = close(&f);
    assert!(focused, "Tab comes back to Close");
    assert!(ring_round(&f, rect), "the ring shows after Tab");
}
