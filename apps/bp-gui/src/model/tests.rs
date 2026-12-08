//! The root app model driven through its handler, with no window: behaviour that
//! lives in `model.rs` itself, not in a page, the intents or a frame's `poll` and
//! `end_frame`.

use crate::backend::PlayerCommand;
use crate::model::test_support::{open_album, playing, setup, setup_with};
use crate::model::{AppAction, Effect, Intent, UiFacts};
use crate::plugins::panel::Panel;
use crate::state::nav::Page;
use crate::state::size_class::SizeClass;
use crate::views::settings::SettingsAction;

#[test]
fn going_back_restores_the_scroll_the_page_was_left_at() {
    let mut s = setup();
    s.model.handle(AppAction::Open(Page::Albums), UiFacts::NONE);
    s.model.handle(
        AppAction::Open(Page::Playlists),
        UiFacts {
            page_scroll: 120.0,
            ..UiFacts::NONE
        },
    );
    let effects = s.act(AppAction::Back);
    assert_eq!(effects, [Effect::RestoreScroll(120.0)]);
}

#[test]
fn space_pauses_and_resumes() {
    let mut s = playing();
    s.key(Intent::PlayPause);
    assert_eq!(s.last_sent(), Some(PlayerCommand::Pause));
}

#[test]
fn panel_events_go_to_their_plugin_and_settings_ones_say_so() {
    let mut s = setup();
    s.act(AppAction::PanelEvent {
        plugin: "dj".into(),
        params: serde_json::json!({"id": "go"}),
    });
    s.act(AppAction::Settings(SettingsAction::PanelEvent {
        folder: "dj".into(),
        params: serde_json::json!({"id": "save"}),
    }));
    assert_eq!(
        s.model.unhosted_panel_events(),
        [
            ("dj".to_owned(), serde_json::json!({"id": "go"})),
            (
                "dj".to_owned(),
                serde_json::json!({"id": "save", "place": "settings"})
            ),
        ]
    );
}

#[test]
fn a_window_1007_wide_is_medium_and_1008_wide_is_expanded() {
    let mut s = setup();
    s.model.set_window_width(1007.0);
    assert_eq!(s.model.top_bar_data().size_class, SizeClass::Medium);
    s.model.set_window_width(1008.0);
    assert_eq!(s.model.top_bar_data().size_class, SizeClass::Expanded);
}

#[test]
fn every_views_data_carries_the_size_class() {
    let mut s = setup_with(&["One"]);
    s.model.set_window_width(800.0);
    let medium = SizeClass::Medium;
    assert_eq!(s.model.top_bar_data().size_class, medium);
    assert_eq!(s.model.bar_data().size_class, medium);
    s.act(AppAction::DeviceButton);
    let devices = s.model.device_list_data().expect("the device list is open");
    assert_eq!(devices.size_class, medium);
    let grid = s.model.album_grid_data().expect("Home is a grid");
    assert_eq!(grid.size_class, medium);
    s.act(AppAction::Open(Page::Artists));
    assert_eq!(s.model.artists_data().size_class, medium);
    open_album(&mut s);
    let page = s
        .model
        .album_page_data(None)
        .expect("an album page is open");
    assert_eq!(page.size_class, medium);
    s.act(AppAction::Open(Page::Search("One".into())));
    let search = s.model.search_data().expect("the search page is open");
    assert_eq!(search.size_class, medium);
    s.act(AppAction::Open(Page::Playlists));
    assert_eq!(s.model.playlists_data().size_class, medium);
    s.save("Mix", &["One"]);
    s.act(AppAction::Open(Page::Playlist("Mix".into())));
    let playlist = s.model.playlist_data().expect("a playlist page is open");
    assert_eq!(playlist.size_class, medium);
    s.act(AppAction::Open(Page::Settings));
    assert_eq!(s.model.settings_data().0.size_class, medium);
    s.model.set_panel("dj".into(), Panel { elements: vec![] });
    s.act(AppAction::Open(Page::Plugin("dj".into())));
    let panel = s.model.plugin_page_data().expect("the plugin page is open");
    assert_eq!(panel.size_class, medium);
    s.model.now_playing_open = true;
    let now_playing = s.model.now_playing_data().expect("Now Playing is open");
    assert_eq!(now_playing.size_class, medium);
}
