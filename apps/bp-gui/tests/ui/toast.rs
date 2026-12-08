//! Toasts: the app's and the player's notices in one style, and Undo on a toast.

use super::*;

/// The toasts' texts, oldest first: each toast is a status line.
fn toasts(f: &Fixture) -> Vec<String> {
    f.harness
        .query_all_by(|n| n.role() == Role::Status)
        .filter_map(|n| n.accesskit_node().label())
        .collect()
}

#[test]
fn a_notice_from_the_app_and_one_from_the_player_are_both_toasts() {
    let mut f = library();
    mix_with_one_file(&f);
    f.open_album("Test Tones");
    f.right_click_track("Tone 256");
    f.menu_item("Add to playlist");
    f.menu_item("Mix");
    f.double_click_track("Tone 256");
    f.advance(0.4);
    let shown = toasts(&f);
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert_eq!(shown[0], "Added 1 track to Mix");
    assert!(
        shown[1].starts_with("Skipped: Tone 256 — DSD256 exceeds the device maximum"),
        "{shown:?}"
    );
    f.advance(5.0);
    assert!(toasts(&f).is_empty());
}

#[test]
fn undo_on_a_toast_puts_the_removed_track_back() {
    let mut f = library();
    open_now_playing(&mut f);
    f.right_click_track("Blue in Green");
    f.menu_item("Remove from queue");
    f.harness.run();
    assert_eq!(toasts(&f), ["Removed 1 track"]);
    f.harness
        .get_by_role_and_label(Role::Button, "Undo")
        .click();
    f.harness.run();
    assert_eq!(queue_titles(&f), KIND_OF_BLUE);
    assert!(toasts(&f).is_empty());
}
