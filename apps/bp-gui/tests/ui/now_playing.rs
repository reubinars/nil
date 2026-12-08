//! The Now Playing page: opening and closing it, Up next, its links, its errors and its
//! spectrum.

use super::*;

#[test]
fn bar_cover_opens_now_playing_and_esc_closes() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    // Esc closed the view only; the album page is still there.
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
}

#[test]
fn close_button_closes_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness
        .get_by_role_and_label(Role::Button, "Close now playing")
        .click();
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
}

#[test]
fn backspace_still_closes_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.click_track_with("Blue in Green", Modifiers::NONE);
    f.harness.key_press(egui::Key::Backspace);
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    assert!(rearranges(&f).is_empty());
}

#[test]
fn cannot_open_now_playing_without_a_queue() {
    let f = library();
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Open now playing")
            .is_none()
    );
}

#[test]
fn queue_finished_closes_now_playing() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::QueueFinished));
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
}

#[test]
fn fatal_error_in_now_playing_shows_retry() {
    let mut f = library();
    open_now_playing(&mut f);
    f.player.inject(PlayerEvent::Engine(bp_engine::Event::Error(
        EngineError::NoDevice,
    )));
    f.harness.run();
    assert!(f.harness.state().now_playing_open());
    f.harness.get_by_label_contains("no audio device available");
    f.harness
        .get_by_role_and_label(Role::Button, "Retry")
        .click();
    f.harness.run();
    assert!(matches!(f.last_sent(), Some(PlayerCommand::Play { .. })));
}

#[test]
fn min_window_keeps_controls_and_queue() {
    let mut f = fixture_sized(tracks(), egui::vec2(900.0, 600.0), false);
    f.harness.run();
    open_now_playing(&mut f);
    // Up next starts closed at this width.
    up_next_button(&mut f).click();
    f.harness.run();
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
    for (role, label) in [
        (Role::Button, "Pause"),
        (Role::Button, "Next"),
        (Role::ListItem, "So What"),
    ] {
        let r = f.harness.get_by_role_and_label(role, label).rect();
        assert!(window.contains_rect(r), "{label} at {r:?}");
    }
}

fn up_next_button(f: &mut Fixture) -> egui_kittest::Node<'_> {
    f.harness.get_by_role_and_label(Role::Button, "Up next")
}

fn up_next_shown(f: &Fixture) -> bool {
    f.harness
        .query_by_role_and_label(Role::ListItem, "Blue in Green")
        .is_some()
}

/// Now Playing at Medium (900 px wide), with Up next open over the stage.
fn medium_with_up_next() -> Fixture {
    let mut f = fixture_sized(tracks(), egui::vec2(900.0, 600.0), false);
    f.harness.run();
    open_now_playing(&mut f);
    assert!(!up_next_shown(&f), "closed at first at Medium");
    up_next_button(&mut f).click();
    f.harness.run();
    assert!(up_next_shown(&f));
    f
}

#[test]
fn up_next_is_open_beside_the_stage_when_wide_and_toggles() {
    let mut f = library();
    open_now_playing(&mut f);
    assert!(up_next_shown(&f), "open at first when wide");
    assert!(f.harness.query_by_label("Next from Kind of Blue").is_some());
    // The pill is not there: the stage has the transport.
    assert!(
        f.harness
            .query_by_role_and_label(Role::Group, "Now playing")
            .is_none()
    );
    up_next_button(&mut f).click();
    f.harness.run();
    assert!(!up_next_shown(&f));
    up_next_button(&mut f).click();
    f.harness.run();
    assert!(up_next_shown(&f));
}

#[test]
fn the_up_next_button_toggles_it_over_the_stage() {
    let mut f = medium_with_up_next();
    up_next_button(&mut f).click();
    f.harness.run();
    assert!(!up_next_shown(&f));
    assert!(f.harness.state().now_playing_open());
}

/// Now Playing at Medium at 60 frames a second, with Up next open and settled.
fn medium_with_up_next_at_60_fps() -> Fixture {
    let mut f = fixture_at_60_fps(tracks(), egui::vec2(900.0, 600.0));
    f.harness.run();
    f.open_album("Kind of Blue");
    f.harness
        .get_by_role_and_label(Role::Button, "Play album")
        .click();
    f.advance(0.4);
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    up_next_button(&mut f).click();
    f.harness.run();
    assert!(up_next_shown(&f));
    f
}

fn up_next_row(f: &Fixture) -> Option<egui_kittest::Node<'_>> {
    f.harness
        .query_by_role_and_label(Role::ListItem, "Blue in Green")
}

#[test]
fn up_next_over_the_stage_slides_out_as_it_closes() {
    let mut f = medium_with_up_next_at_60_fps();
    let open = up_next_row(&f).unwrap().rect();
    up_next_button(&mut f).click();
    // About 70 ms into a 250 ms slide.
    for _ in 0..5 {
        f.harness.step();
    }
    let row = up_next_row(&f).expect("still drawn partway through the close");
    assert!(
        row.rect().left() > open.left() + 1.0,
        "not sliding out: {:?}, open {open:?}",
        row.rect()
    );
    assert!(
        row.accesskit_node().is_disabled(),
        "the closing pane takes no clicks or focus"
    );
    f.harness.run();
    assert!(up_next_row(&f).is_none(), "gone once the slide ends");
    assert!(f.harness.state().now_playing_open());
}

#[test]
fn with_motion_off_up_next_over_the_stage_closes_at_once() {
    let mut f = medium_with_up_next_at_60_fps();
    bp_gui::theme::set_motion_off(&f.harness.ctx, true);
    up_next_button(&mut f).click();
    f.harness.step();
    f.harness.step();
    assert!(up_next_row(&f).is_none());
}

#[test]
fn esc_closes_up_next_over_the_stage_before_now_playing() {
    let mut f = medium_with_up_next();
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(!up_next_shown(&f));
    assert!(f.harness.state().now_playing_open());
    f.harness.key_press(egui::Key::Escape);
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
}

#[test]
fn a_click_on_the_scrim_or_close_closes_up_next() {
    let mut f = medium_with_up_next();
    // Over the stage's left edge, below the window strip: only the scrim is there.
    let at = egui::pos2(40.0, 300.0);
    pointer(&mut f, at, None);
    pointer(&mut f, at, Some(true));
    pointer(&mut f, at, Some(false));
    assert!(!up_next_shown(&f));
    assert!(f.harness.state().now_playing_open());
    up_next_button(&mut f).click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Button, "Close up next")
        .click();
    f.harness.run();
    assert!(!up_next_shown(&f));
}

#[test]
fn tab_stays_in_up_next_and_the_strip_over_the_stage() {
    let mut f = medium_with_up_next();
    // The stage lies left of the pane and below the strip; the pane's first heading
    // marks the pane's left edge.
    let pane_left = f
        .harness
        .get_by_role_and_label(Role::Label, "Now playing")
        .rect()
        .left();
    let strip_bottom = up_next_button(&mut f).rect().bottom();
    // Inset from the window's edges, which resize it from any page.
    let stage = egui::Rect::from_min_max(
        egui::pos2(8.0, strip_bottom),
        egui::pos2(pane_left, 600.0 - 8.0),
    );
    for (dir, modifiers) in [
        ("Tab", egui::Modifiers::NONE),
        ("Shift+Tab", egui::Modifiers::SHIFT),
    ] {
        let (mut pane, mut strip) = (false, false);
        for _ in 0..30 {
            f.harness.key_press_modifiers(modifiers, egui::Key::Tab);
            f.harness.run();
            let ctx = f.harness.ctx.clone();
            let Some(rect) = ctx
                .memory(|m| m.focused())
                .and_then(|id| ctx.read_response(id))
                .map(|r| r.rect)
            else {
                continue;
            };
            assert!(
                !stage.contains(rect.center()),
                "{dir} reached the stage at {rect:?}"
            );
            pane |= rect.left() >= pane_left - 1.0 && rect.top() > strip_bottom;
            strip |= rect.bottom() <= strip_bottom;
        }
        assert!(pane && strip, "{dir}: pane {pane}, strip {strip}");
        assert!(up_next_shown(&f));
    }
}

#[test]
fn the_artist_and_album_links_open_their_pages() {
    let mut f = library();
    open_now_playing(&mut f);
    f.harness
        .get_by_role_and_label(Role::Link, "Miles Davis")
        .click();
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    assert!(matches!(f.harness.state().nav().current(), Page::Artist(_)));
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    f.harness
        .get_by_role_and_label(Role::Link, "Kind of Blue")
        .click();
    f.harness.run();
    assert!(!f.harness.state().now_playing_open());
    assert!(matches!(
        f.harness.state().nav().current(),
        Page::Album { .. }
    ));
}

fn spectrum_shown(f: &Fixture) -> bool {
    f.harness
        .query_by_role_and_label(Role::Image, "Spectrum")
        .is_some()
}

#[test]
fn spectrum_shows_in_now_playing_while_playing() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.5);
    f.advance(0.2);
    assert!(!spectrum_shown(&f), "the pill has none");
    let levels = f.harness.state().spectrum().levels();
    assert!(levels.iter().any(|&l| l > 0.3), "{levels:?}");
    f.harness
        .get_by_role_and_label(Role::Button, "Open now playing")
        .click();
    f.harness.run();
    f.advance(0.2);
    assert!(spectrum_shown(&f), "in the now-playing view");
}

#[test]
fn spectrum_stops_repainting_when_paused() {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.5);
    f.advance(0.2);
    f.harness.step();
    assert!(repaint_delay(&f.harness) <= Duration::from_millis(40));
    f.harness.key_press(egui::Key::Space);
    f.harness.run();
    // The bars fall for under a second of real time.
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(33));
        f.harness.step();
    }
    f.harness.step();
    let d = repaint_delay(&f.harness);
    assert!(d > Duration::from_millis(100), "{d:?}");
}

#[test]
fn no_spectrum_without_a_queue() {
    let f = library();
    assert!(!spectrum_shown(&f));
}
