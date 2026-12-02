//! The bar: its Data from the playing track, the device and the notice, and what its
//! controls do.

use crate::backend::PlayerCommand;
use crate::views::bar::{BarAction, BarData};

use super::Model;

impl Model {
    /// The bar's Data.
    pub fn bar_data(&mut self) -> BarData<'_> {
        let album = self.playing_track_album();
        let spectrum = self.now_playing.index().map(|_| self.spectrum.mini());
        BarData {
            np: &self.now_playing,
            now: self.clock.now(),
            album,
            device: self.selected_name(),
            spectrum,
            notice: self.shown_notice(),
        }
    }

    /// Applies what the bar reported.
    pub(super) fn bar_action(&mut self, action: BarAction) {
        match action {
            BarAction::PlayPause => self.play_pause(),
            BarAction::Previous => self.transport(PlayerCommand::Previous),
            BarAction::Next => self.transport(PlayerCommand::Next),
            BarAction::Seek(position) => self.transport(PlayerCommand::Seek { position }),
            BarAction::OpenNowPlaying => {
                if self.now_playing.index().is_some() {
                    self.now_playing_open = true;
                }
            }
            BarAction::Retry => self.retry(),
            BarAction::Undo => self.undo(),
        }
    }

    /// Sends what plays the track that failed again.
    pub(super) fn retry(&mut self) {
        if let Some(cmd) = self.now_playing.retry_command() {
            self.send(cmd);
        }
    }

    /// The app's notice and whether it offers Undo, while it is up.
    pub(super) fn shown_notice(&self) -> Option<(&str, bool)> {
        let now = self.clock.now();
        self.notice
            .as_ref()
            .filter(|n| n.until > now)
            .map(|n| (n.text.as_str(), n.undo))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::backend::PlayerCommand;
    use crate::model::AppAction;
    use crate::model::test_support::{playing, setup};
    use crate::state::now_playing::NOTICE_TIME;
    use crate::views::bar::BarAction;

    #[test]
    fn the_bar_opens_now_playing_only_while_a_track_is_loaded() {
        let mut s = setup();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        assert!(!s.model.now_playing_open());
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        assert!(s.model.now_playing_open());
    }

    #[test]
    fn the_bars_transport_goes_to_the_player() {
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::Next));
        assert_eq!(s.last_sent(), Some(PlayerCommand::Next));
        let position = Duration::from_secs(30);
        s.act(AppAction::Bar(BarAction::Seek(position)));
        assert_eq!(s.last_sent(), Some(PlayerCommand::Seek { position }));
        s.act(AppAction::Bar(BarAction::PlayPause));
        assert_eq!(s.last_sent(), Some(PlayerCommand::Pause));
    }

    #[test]
    fn the_bar_shows_the_playing_album_and_the_selected_device() {
        let mut s = playing();
        let data = s.model.bar_data();
        assert_eq!(data.album.map(|a| a.title), Some("First".to_owned()));
        let selected = s.model.selected_name().map(str::to_owned);
        assert!(selected.is_some());
        assert_eq!(s.model.bar_data().device, selected.as_deref());
    }

    #[test]
    fn the_bar_shows_the_notice_until_it_goes() {
        let mut s = playing();
        s.model.notify("Saved".into(), true);
        assert_eq!(s.model.bar_data().notice, Some(("Saved", true)));
        s.clock.advance(NOTICE_TIME);
        assert_eq!(s.model.bar_data().notice, None);
    }
}
