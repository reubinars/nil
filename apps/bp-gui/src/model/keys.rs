//! The keyboard's intents: which ones the model takes, given what is on screen, and
//! what each one does. The shell reads a key only once [`Model::takes`] says so, so a
//! key the model leaves is still there for the widget or popup that wants it.

use std::time::Duration;

use super::{Effect, Model, Origin, UiFacts};
use crate::backend::PlayerCommand;
use crate::state::nav::Page;
use crate::state::play_queue::QueueEdit;
use crate::state::search::SearchTab;
use crate::state::selection::ListId;

/// A key press turned into what the user means, or named for its key where that
/// depends on the screen (Esc, Delete, Backspace); the model decides what it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Intent {
    /// Ctrl+F; the only one taken while typing.
    FocusSearch,
    /// Alt+Left or the mouse's back button.
    Back,
    /// Alt+Right or the mouse's forward button.
    Forward,
    /// Ctrl+A.
    SelectAll,
    /// Ctrl+Z.
    Undo,
    /// Space.
    PlayPause,
    /// Ctrl+Left.
    Previous,
    /// Ctrl+Right.
    Next,
    /// Left: seek back by this much.
    SeekBack(Duration),
    /// Right: seek forward by this much.
    SeekForward(Duration),
    Esc,
    Delete,
    Backspace,
    /// Up, Down and Enter: taken only in the search field, for its suggestions.
    Up,
    Down,
    Enter,
}

impl Model {
    /// Whether the model acts on `intent` now. A modal owns every key; while typing
    /// only Ctrl+F is taken. An open popup closes itself on Esc and keeps Backspace, a
    /// focused widget keeps the arrows, and Delete waits for a menu or a drag to end.
    pub fn takes(&self, intent: &Intent, facts: UiFacts) -> bool {
        if self.dialog.is_some() || facts.modal_open {
            return false;
        }
        if *intent == Intent::FocusSearch {
            return true;
        }
        if facts.search_focused {
            return match intent {
                Intent::Esc => self.search_takes_esc(),
                Intent::Up | Intent::Down | Intent::Enter => self.search_takes_keys(),
                _ => false,
            };
        }
        if facts.typing {
            return false;
        }
        match intent {
            Intent::SelectAll => self.page_list().is_some(),
            Intent::SeekBack(_) | Intent::SeekForward(_) => !facts.focus_owns_arrows,
            // Esc during a drag is the drag's, even with a menu open.
            Intent::Esc => facts.dragging || !facts.popup_open,
            Intent::Backspace => !facts.popup_open,
            // Delete removes the selected upcoming tracks, unless a menu or a drag is
            // acting on them.
            Intent::Delete => self.now_playing_open && !facts.popup_open && !facts.dragging,
            Intent::Up | Intent::Down | Intent::Enter => false,
            _ => true,
        }
    }

    /// Does what `intent` asks, if the model takes it.
    pub(super) fn key(&mut self, intent: Intent) {
        if !self.takes(&intent, self.facts) {
            return;
        }
        match intent {
            Intent::FocusSearch => self.effects.push(Effect::FocusSearch),
            Intent::Back => self.back(),
            Intent::Forward => self.forward(),
            Intent::SelectAll => {
                if let Some(origin) = self.page_list() {
                    self.select_all(&origin);
                }
            }
            Intent::Undo => self.undo(),
            Intent::PlayPause => self.play_pause(),
            Intent::Previous => self.transport(PlayerCommand::Previous),
            Intent::Next => self.transport(PlayerCommand::Next),
            Intent::SeekBack(by) => {
                let to = self.now_playing.position.saturating_sub(by);
                self.transport(PlayerCommand::Seek { position: to });
            }
            Intent::SeekForward(by) => {
                let np = &self.now_playing;
                let total = np
                    .duration
                    .or(np.current_item().map(|i| i.duration))
                    .unwrap_or(Duration::ZERO);
                let to = (np.position + by).min(total);
                self.transport(PlayerCommand::Seek { position: to });
            }
            Intent::Esc if self.facts.search_focused => self.search_esc(),
            Intent::Esc => self.esc(),
            Intent::Delete => {
                let shown: Vec<usize> = (0..self.now_playing.queue().len()).collect();
                let rows = self.selection.rows(&ListId::Queue, &shown);
                if !rows.is_empty() {
                    self.edit_queue(QueueEdit::Remove(rows));
                }
            }
            Intent::Backspace => self.backspace(),
            Intent::Up => self.move_suggestion(-1),
            Intent::Down => self.move_suggestion(1),
            Intent::Enter => self.search_enter(),
        }
    }

    /// Esc during a drag cancels only the drag; the selection stays. Otherwise it closes
    /// the device list first, then clears the selection, then closes Up next where it
    /// covers the stage, then leaves Now Playing, then goes back.
    fn esc(&mut self) {
        if self.facts.dragging {
            self.effects.push(Effect::CancelDrag);
        } else if self.device_list_open {
            self.device_list_open = false;
        } else if !self.selection.is_empty() {
            self.selection.clear();
        } else if self.up_next_covers_the_stage() {
            self.up_next = Some(false);
        } else if self.now_playing_open {
            self.close_now_playing();
        } else {
            self.back();
        }
    }

    /// Backspace always goes back: it closes the device list, or leaves Now Playing,
    /// or goes to the page before. The selection stays.
    fn backspace(&mut self) {
        if self.device_list_open {
            self.device_list_open = false;
        } else if self.now_playing_open {
            self.close_now_playing();
        } else {
            self.back();
        }
    }

    /// The list on screen, for Ctrl+A: the queue in Now Playing, else the page's.
    fn page_list(&self) -> Option<Origin> {
        match self.nav.current() {
            _ if self.now_playing_open => Some(Origin::Queue),
            Page::Album { album } => Some(Origin::Album(*album)),
            Page::Artist(artist) => Some(Origin::Artist(*artist)),
            // The All and Tracks tabs show the tracks.
            Page::Search(_)
                if self.search_tab != SearchTab::Albums
                    && self.search_tab != SearchTab::Artists =>
            {
                Some(Origin::Search)
            }
            Page::Playlist(name) => Some(Origin::Playlist(name.clone())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::backend::PlayerCommand;
    use crate::model::test_support::{playing, setup};
    use crate::model::{AppAction, Effect, Intent, Origin, UiFacts};
    use crate::state::nav::Page;
    use crate::views::playlists::PlaylistAction;

    const DRAGGING: UiFacts = UiFacts {
        dragging: true,
        ..UiFacts::NONE
    };
    const POPUP_OPEN: UiFacts = UiFacts {
        popup_open: true,
        ..UiFacts::NONE
    };
    const TYPING: UiFacts = UiFacts {
        typing: true,
        ..UiFacts::NONE
    };

    #[test]
    fn esc_during_a_drag_cancels_only_the_drag() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        s.select_playlist("Mix");
        s.model.device_list_open = true;
        let effects = s.key_with(Intent::Esc, DRAGGING);
        assert_eq!(effects, [Effect::CancelDrag]);
        assert!(s.model.device_list_open);
        assert!(!s.model.selection().is_empty());
    }

    #[test]
    fn esc_closes_the_device_list_then_clears_the_selection_then_leaves_now_playing_then_goes_back()
    {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.act(AppAction::Open(Page::Playlists));
        s.open_playlist("Mix");
        s.select_playlist("Mix");
        s.model.device_list_open = true;
        s.model.now_playing_open = true;

        s.key(Intent::Esc);
        assert!(!s.model.device_list_open);
        assert!(!s.model.selection().is_empty());
        s.key(Intent::Esc);
        assert!(s.model.selection().is_empty());
        assert!(s.model.now_playing_open());
        s.key(Intent::Esc);
        assert!(!s.model.now_playing_open());
        assert_eq!(*s.model.nav().current(), Page::Playlist("Mix".into()));
        s.key(Intent::Esc);
        assert_eq!(*s.model.nav().current(), Page::Playlists);
    }

    #[test]
    fn esc_and_backspace_are_left_to_an_open_popup() {
        let s = setup();
        assert!(!s.model.takes(&Intent::Esc, POPUP_OPEN));
        assert!(!s.model.takes(&Intent::Backspace, POPUP_OPEN));
        // A drag still takes Esc, even with a menu open.
        let both = UiFacts {
            dragging: true,
            ..POPUP_OPEN
        };
        assert!(s.model.takes(&Intent::Esc, both));
    }

    #[test]
    fn backspace_closes_the_device_list_then_leaves_now_playing_then_goes_back_keeping_the_selection()
     {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.act(AppAction::Open(Page::Playlists));
        s.open_playlist("Mix");
        s.select_playlist("Mix");
        s.model.device_list_open = true;
        s.model.now_playing_open = true;

        s.key(Intent::Backspace);
        assert!(!s.model.device_list_open);
        assert!(s.model.now_playing_open());
        s.key(Intent::Backspace);
        assert!(!s.model.now_playing_open());
        assert!(!s.model.selection().is_empty());
        s.key(Intent::Backspace);
        assert_eq!(*s.model.nav().current(), Page::Playlists);
    }

    #[test]
    fn seeking_forward_stops_at_the_end_of_the_track() {
        let mut s = playing();
        s.model.now_playing.position = Duration::from_secs(55);
        s.key(Intent::SeekForward(Duration::from_secs(10)));
        assert_eq!(
            s.last_sent(),
            Some(PlayerCommand::Seek {
                position: Duration::from_secs(60)
            })
        );
        s.model.now_playing.position = Duration::from_secs(20);
        s.key(Intent::SeekForward(Duration::from_secs(10)));
        assert_eq!(
            s.last_sent(),
            Some(PlayerCommand::Seek {
                position: Duration::from_secs(30)
            })
        );
    }

    #[test]
    fn seeking_back_stops_at_the_start_of_the_track() {
        let mut s = playing();
        s.model.now_playing.position = Duration::from_secs(4);
        s.key(Intent::SeekBack(Duration::from_secs(10)));
        assert_eq!(
            s.last_sent(),
            Some(PlayerCommand::Seek {
                position: Duration::ZERO
            })
        );
    }

    #[test]
    fn seeking_with_nothing_loaded_sends_nothing() {
        let mut s = setup();
        s.key(Intent::SeekForward(Duration::from_secs(10)));
        assert_eq!(s.last_sent(), None);
    }

    #[test]
    fn a_focused_widget_keeps_the_arrows() {
        let s = setup();
        let focused = UiFacts {
            focus_owns_arrows: true,
            ..UiFacts::NONE
        };
        let step = Duration::from_secs(10);
        assert!(!s.model.takes(&Intent::SeekBack(step), focused));
        assert!(!s.model.takes(&Intent::SeekForward(step), focused));
        assert!(s.model.takes(&Intent::Previous, focused));
    }

    #[test]
    fn delete_in_now_playing_removes_the_selected_upcoming_tracks() {
        let mut s = playing();
        s.model.now_playing_open = true;
        s.model.select_all(&Origin::Queue);
        s.key(Intent::Delete);
        s.take_events();
        let titles: Vec<String> = s
            .model
            .now_playing()
            .queue()
            .iter()
            .map(|i| i.title.clone())
            .collect();
        // The playing track stays; the upcoming one goes.
        assert_eq!(titles, ["One"]);
    }

    #[test]
    fn delete_is_taken_only_in_now_playing_with_no_menu_or_drag() {
        let mut s = setup();
        assert!(!s.model.takes(&Intent::Delete, UiFacts::NONE));
        s.model.now_playing_open = true;
        assert!(s.model.takes(&Intent::Delete, UiFacts::NONE));
        assert!(!s.model.takes(&Intent::Delete, POPUP_OPEN));
        assert!(!s.model.takes(&Intent::Delete, DRAGGING));
    }

    #[test]
    fn while_typing_only_the_search_shortcut_is_taken() {
        let mut s = setup();
        s.model.now_playing_open = true;
        for intent in [
            Intent::Back,
            Intent::Forward,
            Intent::SelectAll,
            Intent::Undo,
            Intent::PlayPause,
            Intent::Previous,
            Intent::Next,
            Intent::SeekBack(Duration::from_secs(10)),
            Intent::Esc,
            Intent::Delete,
            Intent::Backspace,
        ] {
            assert!(
                !s.model.takes(&intent, TYPING),
                "{intent:?} taken while typing"
            );
        }
        assert_eq!(
            s.key_with(Intent::FocusSearch, TYPING),
            [Effect::FocusSearch]
        );
    }

    #[test]
    fn an_open_dialog_owns_every_key() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Rename));
        assert!(s.model.dialog_data().is_some());
        assert!(!s.model.takes(&Intent::FocusSearch, UiFacts::NONE));
        assert!(!s.model.takes(&Intent::Esc, UiFacts::NONE));
    }

    #[test]
    fn a_dialog_drawn_by_a_view_owns_every_key() {
        let s = setup();
        let modal = UiFacts {
            modal_open: true,
            ..UiFacts::NONE
        };
        for intent in [
            Intent::FocusSearch,
            Intent::Esc,
            Intent::Backspace,
            Intent::Back,
        ] {
            assert!(!s.model.takes(&intent, modal), "{intent:?} taken");
        }
    }

    #[test]
    fn select_all_is_taken_only_on_a_page_with_a_list() {
        let mut s = setup();
        s.act(AppAction::Open(Page::Albums));
        assert!(!s.model.takes(&Intent::SelectAll, UiFacts::NONE));
        s.save("Mix", &["One", "Two"]);
        s.open_playlist("Mix");
        s.key(Intent::SelectAll);
        assert_eq!(s.selected(), [0, 1]);
    }
}
