//! The bar (the player pill): its Data from the playing track and the device, and what its controls do.

use crate::backend::PlayerCommand;
use crate::views::bar::{BarAction, BarData};

use super::Model;

impl Model {
    /// The bar's Data.
    pub fn bar_data(&mut self) -> BarData<'_> {
        let album = self.playing_track_album();
        BarData {
            size_class: self.size_class,
            np: &self.now_playing,
            album,
            device: self.selected_name(),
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
        }
    }

    /// Sends what plays the track that failed again.
    pub(super) fn retry(&mut self) {
        if let Some(cmd) = self.now_playing.retry_command() {
            self.send(cmd);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::backend::PlayerCommand;
    use crate::model::AppAction;
    use crate::model::test_support::{playing, setup};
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
}
