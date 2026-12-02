//! The full-window Now Playing view: whether it shows, its Data, and what it reports.

use std::path::PathBuf;

use crate::backend::{Album, PlayerCommand};
use crate::state::play_queue::QueueEdit;
use crate::state::selection::ListId;
use crate::views::now_playing::{NowPlayingAction, NowPlayingData};

use super::{Model, Origin};

impl Model {
    /// Closes Now Playing once the queue has ended; a fatal error keeps it open to show
    /// Retry. Called by `poll`.
    pub(super) fn close_now_playing_once_ended(&mut self) {
        let np = &self.now_playing;
        if self.now_playing_open && np.index().is_none() && np.fatal.is_none() {
            self.close_now_playing();
        }
    }

    /// Now Playing's Data; `None` while it is closed.
    pub fn now_playing_data(&mut self) -> Option<NowPlayingData<'_>> {
        if !self.now_playing_open {
            return None;
        }
        let album = self.playing_track_album();
        let paths: Vec<PathBuf> = self
            .now_playing
            .queue()
            .iter()
            .map(|i| i.path.clone())
            .collect();
        let row_albums: Vec<Option<Album>> = paths.iter().map(|p| self.album_of(p)).collect();
        let device_ready = self.ready_row_menus();
        let rows: Vec<usize> = (0..self.now_playing.queue().len()).collect();
        let upcoming = self
            .now_playing
            .upcoming_edits(&self.selection.rows(&ListId::Queue, &rows));
        Some(NowPlayingData {
            upcoming,
            notice: self.shown_notice(),
            selection: &self.selection,
            playlists: self.menu_playlists(),
            device_ready,
            np: &self.now_playing,
            album,
            queue_album: self.playing_album.as_ref(),
            row_albums,
            device: self.selected_name(),
            spectrum: self
                .now_playing
                .index()
                .map(|_| self.spectrum.levels().as_slice()),
        })
    }

    /// Applies what Now Playing reported.
    pub(super) fn now_playing_action(&mut self, action: NowPlayingAction) {
        match action {
            NowPlayingAction::Close => self.close_now_playing(),
            NowPlayingAction::PlayPause => self.play_pause(),
            NowPlayingAction::Previous => self.transport(PlayerCommand::Previous),
            NowPlayingAction::Next => self.transport(PlayerCommand::Next),
            NowPlayingAction::Seek(position) => {
                self.transport(PlayerCommand::Seek { position });
            }
            NowPlayingAction::Row(action) => self.row_action(Origin::Queue, action),
            NowPlayingAction::Undo => self.undo(),
            NowPlayingAction::ClearUpcoming => self.edit_queue(QueueEdit::Clear),
            NowPlayingAction::Retry => self.retry(),
            NowPlayingAction::SaveQueue => self.ask_save("Save queue as playlist", None),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::backend::{PlayerCommand, PlayerEvent};
    use crate::model::test_support::playing;
    use crate::model::{AppAction, DialogData};
    use crate::views::bar::BarAction;
    use crate::views::name_dialog::DialogEvent;
    use crate::views::now_playing::NowPlayingAction;

    #[test]
    fn now_playing_has_no_data_while_closed() {
        let mut s = playing();
        assert!(s.model.now_playing_data().is_none());
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        assert!(s.model.now_playing_data().is_some());
    }

    #[test]
    fn now_playing_closes_once_the_queue_has_ended() {
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.player
            .inject(PlayerEvent::Engine(bp_engine::Event::QueueFinished));
        s.model.poll(Instant::now());
        assert!(!s.model.now_playing_open());
        assert!(s.model.now_playing_data().is_none());
    }

    #[test]
    fn now_playing_shows_each_queued_tracks_album() {
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        let data = s.model.now_playing_data().unwrap();
        let albums: Vec<Option<String>> = data
            .row_albums
            .iter()
            .map(|a| a.as_ref().map(|a| a.title.clone()))
            .collect();
        assert_eq!(albums, [Some("First".to_owned()), Some("First".to_owned())]);
        assert_eq!(data.album.map(|a| a.title), Some("First".to_owned()));
    }

    #[test]
    fn now_playing_actions_go_through_the_handler() {
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.act(AppAction::NowPlaying(NowPlayingAction::Next));
        assert_eq!(s.last_sent(), Some(PlayerCommand::Next));
        s.act(AppAction::NowPlaying(NowPlayingAction::SaveQueue));
        assert!(matches!(
            s.model.dialog_data(),
            Some(DialogData::Name(ask)) if ask.title == "Save queue as playlist"
        ));
        s.act(AppAction::NameDialog(DialogEvent::Cancel));
        s.act(AppAction::NowPlaying(NowPlayingAction::Close));
        assert!(!s.model.now_playing_open());
    }

    #[test]
    fn clear_upcoming_in_now_playing_sends_a_queue_edit() {
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.act(AppAction::NowPlaying(NowPlayingAction::ClearUpcoming));
        assert!(matches!(
            s.last_sent(),
            Some(PlayerCommand::Rearrange { .. })
        ));
    }
}
