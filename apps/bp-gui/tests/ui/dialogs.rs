//! The shared dialog style: every dialog is a labelled dialog over a dimmed window,
//! and Esc closes it without acting.

use super::*;

/// Whether the dialog titled `title` is open, as a dialog.
fn dialog_open(f: &Fixture, title: &str) -> bool {
    f.harness
        .query_by_role_and_label(Role::Dialog, title)
        .is_some()
}

/// Presses Esc and checks the dialog titled `title` is gone.
fn esc_closes(f: &mut Fixture, title: &str) {
    assert!(dialog_open(f, title), "{title} is open");
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(!dialog_open(f, title), "{title} closed");
}

#[test]
fn new_playlist_dialog_closes_with_esc() {
    let mut f = library();
    tab(&mut f, "Playlists");
    f.harness
        .get_by_role_and_label(Role::Button, "New playlist")
        .click();
    f.harness.run();
    esc_closes(&mut f, "New playlist");
    assert_eq!(f.harness.state().nav().current(), &Page::Playlists);
    assert!(
        bp_gui::playlists::list(&playlists_dir(&f))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn rename_dialog_closes_with_esc() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "More options for Mix")
        .click();
    f.harness.run();
    f.menu_item("Rename…");
    esc_closes(&mut f, "Rename playlist");
    assert!(playlists_dir(&f).join("Mix.m3u8").exists());
}

#[test]
fn save_dialog_and_its_replace_prompt_close_with_esc() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Late", &files);
    open_now_playing(&mut f);
    let open = |f: &mut Fixture| {
        f.harness
            .get_by_role_and_label(Role::Button, "Save queue as playlist…")
            .click();
        f.harness.run();
    };
    open(&mut f);
    esc_closes(&mut f, "Save queue as playlist");
    open(&mut f);
    f.harness.get_by_label("Playlist name").type_text("Late");
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Save")
        .click();
    f.harness.run();
    f.harness.get_by_label("Replace \"Late\"?");
    esc_closes(&mut f, "Save queue as playlist");
}

#[test]
fn dop_dialog_closes_with_esc_and_sends_nothing() {
    let mut f = library();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    let off = f.last_sent();
    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    esc_closes(&mut f, "Turn on DoP for DAC A?");
    assert_eq!(f.last_sent(), off);
}

#[test]
fn plugin_dialog_closes_with_esc() {
    let mut f = fixture_with_plugin_sized(&[], super::settings::tall());
    super::settings::open_settings_at(&mut f, "Plugins");
    let switch = format!("Enable {PLUGIN}");
    f.harness.get_by_label(&switch).click();
    f.harness.run();
    f.harness.get_by_label(&switch).click();
    f.harness.run();
    esc_closes(&mut f, "Turn on p?");
    assert_eq!(
        f.harness.get_by_label(&switch).accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False)
    );
}

#[test]
fn a_dialog_opens_with_its_field_or_its_action_focused() {
    let mut f = library();
    tab(&mut f, "Playlists");
    f.harness
        .get_by_role_and_label(Role::Button, "New playlist")
        .click();
    f.harness.run();
    assert!(f.harness.get_by_label("Playlist name").is_focused());
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();

    f.harness.get_by_label("Settings").click();
    f.harness.run();
    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    f.harness.get_by_label("DSD over PCM (DoP)").click();
    f.harness.run();
    assert!(
        f.harness
            .get_by_role_and_label(Role::Button, "Turn on")
            .is_focused()
    );
}

#[test]
fn a_click_on_the_dimmed_window_keeps_the_dialog_open() {
    let mut f = library();
    tab(&mut f, "Playlists");
    f.harness
        .get_by_role_and_label(Role::Button, "New playlist")
        .click();
    f.harness.run();
    let corner = egui::pos2(4.0, 4.0);
    f.harness.event(egui::Event::PointerMoved(corner));
    for pressed in [true, false] {
        f.harness.event(egui::Event::PointerButton {
            pos: corner,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        f.harness.run();
    }
    assert!(dialog_open(&f, "New playlist"));
}

/// The replace prompt overwrites a playlist, so it too opens on Cancel.
#[test]
fn enter_on_a_just_opened_replace_prompt_keeps_the_old_playlist() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Late", &files);
    let file = playlists_dir(&f).join("Late.m3u8");
    let before = std::fs::read(&file).unwrap();
    open_now_playing(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Save queue as playlist…")
        .click();
    f.harness.run();
    f.harness.get_by_label("Playlist name").type_text("Late");
    f.harness.run();
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
    f.harness.get_by_label("Replace \"Late\"?");
    assert!(
        f.harness
            .get_by_role_and_label(Role::Button, "Cancel")
            .is_focused()
    );
    f.harness.key_press(egui::Key::Enter);
    f.harness.run();
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

/// The footer band hugs its buttons: a little space above and below them, less than
/// the space at its sides.
#[test]
fn the_footer_band_hugs_its_buttons() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "More options for Mix")
        .click();
    f.harness.run();
    f.menu_item("Rename…");
    let dialog = f
        .harness
        .get_by_role_and_label(Role::Dialog, "Rename playlist");
    let button = dialog.get_by_role_and_label(Role::Button, "Cancel").rect();
    let band = f
        .harness
        .output()
        .shapes
        .iter()
        .find_map(|c| match &c.shape {
            egui::Shape::Rect(r) if r.fill == bp_gui::theme::DIALOG_FOOTER => Some(r.rect),
            _ => None,
        })
        .expect("the footer band");
    let pad = bp_gui::theme::DIALOG_FOOTER_PADDING;
    assert_eq!(button.top() - band.top(), pad, "above the buttons");
    assert_eq!(band.bottom() - button.bottom(), pad, "below the buttons");
    assert!(pad < f32::from(bp_gui::theme::DIALOG_MARGIN.left));
}

/// Focus shows as the field's brighter fill, as the search field's does: no line under it.
#[test]
fn the_focused_rename_field_has_no_underline() {
    let mut f = library();
    let files = real_files(&f, &["a"]);
    save_playlist(&f, "Mix", &files);
    open_playlist(&mut f, "Mix");
    f.harness
        .get_by_role_and_label(Role::Button, "More options for Mix")
        .click();
    f.harness.run();
    f.menu_item("Rename…");
    let field = f.harness.get_by_label("Playlist name");
    assert!(field.is_focused());
    let text = field.rect();
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            // A thin bar: a line drawn as a filled rect.
            egui::Shape::Rect(r) if r.fill.a() > 0 && r.rect.height() <= 3.0 => out.push(r.rect),
            _ => {}
        }
    }
    let mut bars = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut bars);
    }
    let under: Vec<_> = bars
        .into_iter()
        .filter(|r| {
            r.left() <= text.left()
                && r.right() >= text.right()
                && r.top() >= text.center().y
                && r.top() <= text.bottom() + 12.0
        })
        .collect();
    assert!(under.is_empty(), "a line under the field: {under:?}");
}
