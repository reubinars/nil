//! The window chrome around the pages: top bar, tabs, history, window buttons and saved
//! prefs.

use super::*;

#[test]
fn top_bar_shows_the_nil_wordmark() {
    let f = library();
    f.harness.get_by_role_and_label(Role::Image, "nil");
}

#[test]
fn gear_opens_settings() {
    let mut f = library();
    f.harness.get_by_label("Settings").click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Settings);
}

#[test]
fn tabs_switch_pages() {
    let mut f = library();
    tab(&mut f, "Artists");
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
    tab(&mut f, "Albums");
    assert_eq!(f.harness.state().nav().current(), &Page::Albums);
    tab(&mut f, "Home");
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
}

fn selected(f: &Fixture, label: &str) -> bool {
    f.harness
        .get_by_role_and_label(Role::Tab, label)
        .accesskit_node()
        .toggled()
        == Some(egui::accesskit::Toggled::True)
}

#[test]
fn every_page_icon_opens_its_page_and_marks_it_selected() {
    let mut f = library();
    assert!(selected(&f, "Home"));
    for (label, page) in [
        ("Albums", Page::Albums),
        ("Artists", Page::Artists),
        ("Playlists", Page::Playlists),
        ("Home", Page::Home),
    ] {
        tab(&mut f, label);
        assert_eq!(f.harness.state().nav().current(), &page);
        assert!(selected(&f, label), "{label} is selected");
        for other in ["Home", "Albums", "Artists", "Playlists"] {
            if other != label {
                assert!(!selected(&f, other), "{other} is not selected on {label}");
            }
        }
    }
}

#[test]
fn back_is_absent_on_home_and_walks_history_elsewhere() {
    let mut f = library();
    assert!(f.harness.query_by_label("Back").is_none());
    tab(&mut f, "Albums");
    tab(&mut f, "Artists");
    f.harness.get_by_label("Back").click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Albums);
    f.harness.get_by_label("Back").click();
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
    f.harness.run();
    assert!(f.harness.query_by_label("Back").is_none());
}

fn mouse_button(f: &mut Fixture, button: PointerButton) {
    let pos = egui::pos2(400.0, 300.0);
    let events = &mut f.harness.input_mut().events;
    for pressed in [true, false] {
        events.push(egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::default(),
        });
    }
    f.harness.run();
}

#[test]
fn alt_arrows_and_mouse_buttons_walk_history() {
    let mut f = library();
    tab(&mut f, "Artists");
    f.harness
        .key_press_modifiers(Modifiers::ALT, egui::Key::ArrowLeft);
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
    f.harness
        .key_press_modifiers(Modifiers::ALT, egui::Key::ArrowRight);
    f.harness.run();
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
    mouse_button(&mut f, PointerButton::Extra1);
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
    mouse_button(&mut f, PointerButton::Extra2);
    assert_eq!(f.harness.state().nav().current(), &Page::Artists);
}

#[test]
fn old_prefs_with_rail_hidden_still_load() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gui.toml");
    std::fs::write(&path, "rail_hidden = true\ndevice = \"x\"\n").unwrap();
    assert_eq!(Prefs::load(&path).device.as_deref(), Some("x"));
}

#[test]
fn prefs_roundtrip_and_bad_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub").join("gui.toml");
    let p = Prefs {
        device: Some("dac-a".into()),
        motion_off: Some(true),
        ..Prefs::default()
    };
    p.save(&path).unwrap();
    assert_eq!(Prefs::load(&path), p);

    assert_eq!(
        Prefs::load(Path::new("/nonexistent/gui.toml")),
        Prefs::default()
    );
    assert_eq!(Prefs::default().device, None);

    std::fs::write(&path, "this is = not [valid toml").unwrap();
    assert_eq!(Prefs::load(&path), Prefs::default());
}

/// Clicks the button labelled `label` and returns the window commands of that frame.
fn window_commands(f: &mut Fixture, label: &str) -> Vec<egui::ViewportCommand> {
    f.harness.get_by_role_and_label(Role::Button, label).click();
    f.harness.step();
    f.harness.output().viewport_output[&egui::ViewportId::ROOT]
        .commands
        .clone()
}

fn set_maximized(f: &mut Fixture, maximized: bool) {
    f.harness
        .input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .maximized = Some(maximized);
    f.harness.run();
}

#[test]
fn window_buttons_minimize_maximize_and_close() {
    let mut f = library();
    let sent = window_commands(&mut f, "Minimize");
    assert!(
        sent.contains(&egui::ViewportCommand::Minimized(true)),
        "{sent:?}"
    );
    let sent = window_commands(&mut f, "Maximize");
    assert!(
        sent.contains(&egui::ViewportCommand::Maximized(true)),
        "{sent:?}"
    );
    let sent = window_commands(&mut f, "Close");
    assert!(sent.contains(&egui::ViewportCommand::Close), "{sent:?}");
}

#[test]
fn maximized_window_shows_restore() {
    let mut f = library();
    set_maximized(&mut f, true);
    assert!(f.harness.query_by_label("Maximize").is_none());
    let sent = window_commands(&mut f, "Restore");
    assert!(
        sent.contains(&egui::ViewportCommand::Maximized(false)),
        "{sent:?}"
    );
}

#[test]
fn now_playing_has_the_window_buttons() {
    let mut f = library();
    open_now_playing(&mut f);
    let sent = window_commands(&mut f, "Minimize");
    assert!(
        sent.contains(&egui::ViewportCommand::Minimized(true)),
        "{sent:?}"
    );
    f.harness.get_by_role_and_label(Role::Button, "Maximize");
    f.harness.get_by_role_and_label(Role::Button, "Close");
}
