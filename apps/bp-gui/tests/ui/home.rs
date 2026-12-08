//! Home: the lead block plays, pauses, skips and seeks; See all opens Albums; the
//! pill is hidden on Home and shown elsewhere.

use super::*;

/// Plays Kind of Blue from "So What", then goes Home.
fn playing_home() -> Fixture {
    let mut f = library();
    f.open_album("Kind of Blue");
    f.double_click_track("So What");
    f.advance(0.4);
    tab(&mut f, "Home");
    assert_eq!(f.harness.state().nav().current(), &Page::Home);
    f
}

fn click(f: &mut Fixture, role: Role, label: &str) {
    f.harness.get_by_role_and_label(role, label).click();
    f.harness.run();
}

#[test]
fn the_lead_shows_the_playing_track() {
    let f = playing_home();
    f.harness.get_by_label("So What");
    f.harness.get_by_label("Miles Davis · Kind of Blue");
    f.harness.get_by_role_and_label(Role::Image, "Spectrum");
    f.harness
        .get_by_label("FLAC 16bit 44.1kHz ▸ DAC A 16bit ▸ Exclusive ▸ Bit-perfect");
}

#[test]
fn the_lead_is_a_region_named_now_playing() {
    let f = playing_home();
    f.harness.get_by_role_and_label(Role::Region, "Now playing");
}

#[test]
fn the_lead_plays_pauses_and_skips() {
    let mut f = playing_home();
    click(&mut f, Role::Button, "Pause");
    assert_eq!(f.last_sent(), Some(PlayerCommand::Pause));
    f.advance(0.1);
    click(&mut f, Role::Button, "Play");
    assert_eq!(f.last_sent(), Some(PlayerCommand::Resume));
    click(&mut f, Role::Button, "Next");
    assert_eq!(f.last_sent(), Some(PlayerCommand::Next));
    click(&mut f, Role::Button, "Previous");
    assert_eq!(f.last_sent(), Some(PlayerCommand::Previous));
}

#[test]
fn the_lead_seeks() {
    let mut f = playing_home();
    click(&mut f, Role::Slider, "Seek");
    assert!(matches!(f.last_sent(), Some(PlayerCommand::Seek { .. })));
}

#[test]
fn the_leads_art_opens_now_playing() {
    let mut f = playing_home();
    click(&mut f, Role::Button, "Open now playing");
    assert!(f.harness.state().now_playing_open());
}

#[test]
fn after_the_queue_ends_play_starts_the_album_played_last() {
    let mut f = playing_home();
    f.player
        .inject(PlayerEvent::Engine(bp_engine::Event::QueueFinished));
    f.harness.run();
    // Nothing to skip to until it plays.
    let next = f.harness.get_by_role_and_label(Role::Button, "Next");
    assert!(next.accesskit_node().is_disabled());
    click(&mut f, Role::Button, "Play");
    assert_eq!(
        f.last_sent(),
        Some(PlayerCommand::Play {
            items: album_items(&f, "Kind of Blue"),
            start: 0
        })
    );
}

#[test]
fn with_no_history_home_has_no_lead() {
    let f = library();
    assert!(
        f.harness
            .query_by_role_and_label(Role::Button, "Play")
            .is_none()
    );
    assert!(
        f.harness
            .query_by_role_and_label(Role::Region, "Now playing")
            .is_none()
    );
    f.harness
        .get_by_role_and_label(Role::Heading, "Recently added");
}

#[test]
fn see_all_opens_albums() {
    let mut f = library();
    click(&mut f, Role::Link, "See all");
    assert_eq!(f.harness.state().nav().current(), &Page::Albums);
}

#[test]
fn the_pill_is_hidden_on_home_and_shown_elsewhere() {
    let mut f = playing_home();
    assert!(
        f.harness
            .query_by_role_and_label(Role::Group, "Now playing")
            .is_none()
    );
    tab(&mut f, "Albums");
    f.harness.get_by_role_and_label(Role::Group, "Now playing");
}

#[test]
fn home_stays_on_the_pixel_grid() {
    // At 1280 px the fluid grid gaps are fractional; Home's page must not end
    // between pixels, with or without the lead block.
    let mut f = library();
    f.harness.run();
    assert_on_pixel_grid(&f.harness);
    let f = playing_home();
    assert_on_pixel_grid(&f.harness);
}
