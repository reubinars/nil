//! Toasts: one queue for the app's notices and the player's, and the toast that holds
//! the single Undo slot.

use std::time::Duration;

use crate::views::toast::{ToastData, ToastLine};

use super::Model;

/// How long a toast stays up.
pub(crate) const TOAST_TIME: Duration = Duration::from_secs(4);
/// The most toasts up at once; a new one pushes out the oldest.
const MAX_TOASTS: usize = 3;

/// A notice from the app or the player, up for a few seconds.
pub(crate) struct Toast {
    id: u64,
    text: String,
    /// Player-clock time it goes away.
    until: Duration,
}

impl Model {
    /// The toasts' Data: those still up, oldest first.
    pub fn toast_data(&self) -> ToastData<'_> {
        let now = self.clock.now();
        let undo = self.undo.as_ref().and(self.undo_toast);
        let toasts = self
            .toasts
            .iter()
            .filter(|t| t.until > now)
            .map(|t| ToastLine {
                text: &t.text,
                undo: undo == Some(t.id),
            })
            .collect();
        ToastData { toasts }
    }

    /// Shows `text` as a toast for `TOAST_TIME`; with `undo`, its Undo makes the undo
    /// in the slot, and an older toast's Undo goes. A toast with the same text goes,
    /// unless it still offers Undo and this one doesn't; a toast whose undo is spent goes.
    pub(super) fn notify(&mut self, text: String, undo: bool) {
        let now = self.clock.now();
        let spent = self.undo_toast.filter(|_| self.undo.is_none());
        let live_undo = self.undo_toast.filter(|_| self.undo.is_some() && !undo);
        self.toasts.retain(|t| {
            t.until > now && Some(t.id) != spent && (t.text != text || Some(t.id) == live_undo)
        });
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(Toast {
            id,
            text,
            until: now + TOAST_TIME,
        });
        if undo {
            self.undo_toast = Some(id);
        }
        let over = self.toasts.len().saturating_sub(MAX_TOASTS);
        self.toasts.drain(..over);
    }

    /// Takes down the toast whose undo was made.
    pub(super) fn end_undo_toast(&mut self) {
        if let Some(id) = self.undo_toast.take() {
            self.toasts.retain(|t| t.id != id);
        }
    }

    /// How long until the next toast goes, while one is up.
    pub(super) fn next_toast_expiry(&self) -> Option<Duration> {
        let now = self.clock.now();
        self.toasts
            .iter()
            .filter(|t| t.until > now)
            .map(|t| t.until - now)
            .min()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bp_core::UnsupportedReason;
    use bp_engine::Event;

    use crate::backend::PlayerEvent;
    use crate::model::AppAction;
    use crate::model::test_support::{Setup, playing, setup};
    use crate::views::context_menu::{MenuAction, RowAction};
    use crate::views::toast::ToastLine;

    fn texts(s: &Setup) -> Vec<(String, bool)> {
        s.model
            .toast_data()
            .toasts
            .iter()
            .map(|t: &ToastLine| (t.text.to_owned(), t.undo))
            .collect()
    }

    #[test]
    fn the_apps_notice_and_the_players_share_one_queue() {
        let mut s = playing();
        s.model.notify("Saved".into(), false);
        s.player.inject(PlayerEvent::Engine(Event::TrackSkipped {
            index: 1,
            path: PathBuf::from("/music/two.flac"),
            reason: UnsupportedReason::DopDisabled,
        }));
        s.take_events();
        let reason = UnsupportedReason::DopDisabled;
        assert_eq!(
            texts(&s),
            [
                ("Saved".to_owned(), false),
                (format!("Skipped: Two — {reason}"), false)
            ]
        );
    }

    #[test]
    fn only_the_newest_undoable_toast_offers_undo_and_undoing_takes_it_down() {
        let mut s = setup();
        s.save("Mix", &["One", "Two", "Three"]);
        s.open_playlist("Mix");
        s.row(RowAction::Menu(vec![0], MenuAction::Remove));
        s.model.notify("Saved".into(), false);
        s.row(RowAction::Menu(vec![0], MenuAction::Remove));
        let removed = |undo| ("Removed 1 track from Mix".to_owned(), undo);
        assert_eq!(texts(&s), [("Saved".to_owned(), false), removed(true)]);
        s.act(AppAction::Undo);
        assert_eq!(texts(&s), [("Saved".to_owned(), false)]);
        assert_eq!(s.titles(), ["Two", "Three"]);
    }

    #[test]
    fn a_new_toast_pushes_out_the_oldest_past_three_and_replaces_its_twin() {
        let mut s = setup();
        for text in ["a", "b", "c", "b", "d"] {
            s.model.notify(text.into(), false);
        }
        let shown: Vec<String> = texts(&s).into_iter().map(|(t, _)| t).collect();
        assert_eq!(shown, ["c", "b", "d"]);
    }

    #[test]
    fn a_twin_without_undo_leaves_the_undoable_toast_up() {
        let mut s = setup();
        s.save("Mix", &["One", "Two", "Three"]);
        s.open_playlist("Mix");
        s.row(RowAction::Menu(vec![0], MenuAction::Remove));
        s.model.notify("Removed 1 track from Mix".into(), false);
        let removed = |undo| ("Removed 1 track from Mix".to_owned(), undo);
        assert_eq!(texts(&s), [removed(true), removed(false)]);
    }
}
