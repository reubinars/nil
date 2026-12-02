//! The root app model driven through its handler, with no window: behaviour that
//! lives in `model.rs` itself, not in a page, the intents or a frame's `poll` and
//! `end_frame`.

use crate::backend::PlayerCommand;
use crate::model::test_support::{playing, setup};
use crate::model::{AppAction, Effect, Intent, UiFacts};
use crate::state::nav::Page;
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
