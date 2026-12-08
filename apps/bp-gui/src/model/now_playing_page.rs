//! The full-window Now Playing view: whether it shows, its Data, and what it reports.

use std::path::PathBuf;

use crate::backend::{Album, AlbumId, PlayerCommand};
use crate::state::play_queue::QueueEdit;
use crate::state::selection::ListId;
use crate::state::size_class::SizeClass;
use crate::views::now_playing::{NowPlayingAction, NowPlayingData, UpNextGroups};

use crate::state::nav::Page;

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
        let ids: Vec<Option<AlbumId>> = row_albums
            .iter()
            .map(|a| a.as_ref().map(|a| a.id))
            .collect();
        let up_next = group_up_next(self.now_playing.index(), &ids);
        let device_ready = self.ready_row_menus();
        let rows: Vec<usize> = (0..self.now_playing.queue().len()).collect();
        let upcoming = self
            .now_playing
            .upcoming_edits(&self.selection.rows(&ListId::Queue, &rows));
        Some(NowPlayingData {
            size_class: self.size_class,
            up_next_open: self.up_next_open(),
            up_next,
            upcoming,
            selection: &self.selection,
            playlists: self.menu_playlists(),
            device_ready,
            np: &self.now_playing,
            album,
            row_albums,
            device: self.selected_name(),
            spectrum: self
                .now_playing
                .index()
                .map(|_| self.spectrum.levels().as_slice()),
        })
    }

    /// The queue rows Up next shows, by heading.
    pub(super) fn up_next_groups(&mut self) -> UpNextGroups {
        let paths: Vec<PathBuf> = self
            .now_playing
            .queue()
            .iter()
            .map(|i| i.path.clone())
            .collect();
        let ids: Vec<Option<AlbumId>> = paths
            .iter()
            .map(|p| self.album_of(p).map(|a| a.id))
            .collect();
        group_up_next(self.now_playing.index(), &ids)
    }

    /// Whether Up next shows: as last opened or closed by hand, else open beside the
    /// stage at Expanded and closed at Medium, where it would cover the stage.
    pub(super) fn up_next_open(&self) -> bool {
        self.up_next
            .unwrap_or(self.size_class == SizeClass::Expanded)
    }

    /// Up next covers the stage: open at Medium. Esc closes it first.
    pub(super) fn up_next_covers_the_stage(&self) -> bool {
        self.now_playing_open && self.size_class == SizeClass::Medium && self.up_next_open()
    }

    /// Applies what Now Playing reported.
    pub(super) fn now_playing_action(&mut self, action: NowPlayingAction) {
        match action {
            NowPlayingAction::Close => self.close_now_playing(),
            NowPlayingAction::ToggleUpNext => self.up_next = Some(!self.up_next_open()),
            NowPlayingAction::CloseUpNext => self.up_next = Some(false),
            NowPlayingAction::OpenArtist(artist) => {
                self.close_now_playing();
                self.open(Page::Artist(artist));
            }
            NowPlayingAction::OpenAlbum(album) => {
                self.close_now_playing();
                self.open(Page::Album { album });
            }
            NowPlayingAction::PlayPause => self.play_pause(),
            NowPlayingAction::Previous => self.transport(PlayerCommand::Previous),
            NowPlayingAction::Next => self.transport(PlayerCommand::Next),
            NowPlayingAction::Seek(position) => {
                self.transport(PlayerCommand::Seek { position });
            }
            NowPlayingAction::Row(action) => self.row_action(Origin::Queue, action),
            NowPlayingAction::ClearUpcoming => self.edit_queue(QueueEdit::Clear),
            NowPlayingAction::Retry => self.retry(),
            NowPlayingAction::SaveQueue => self.ask_save("Save queue as playlist", "", None),
        }
    }
}

/// Groups the queue from the playing row `index`, given each row's album: the playing
/// row, the run right after it from the same album, then the rest. With nothing playing,
/// every row is in the rest.
fn group_up_next(index: Option<usize>, albums: &[Option<AlbumId>]) -> UpNextGroups {
    let len = albums.len();
    let Some(now) = index.filter(|&i| i < len) else {
        return UpNextGroups {
            now: None,
            next_from: 0..0,
            rest: 0..len,
        };
    };
    let album = albums[now];
    let run = albums[now + 1..]
        .iter()
        .take_while(|a| album.is_some() && **a == album)
        .count();
    let split = now + 1 + run;
    UpNextGroups {
        now: Some(now),
        next_from: now + 1..split,
        rest: split..len,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::backend::{PlayerCommand, PlayerEvent};
    use crate::model::test_support::playing;
    use crate::model::{AppAction, DialogData, Intent};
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

    fn up_next_open(s: &mut crate::model::test_support::Setup) -> bool {
        s.model.now_playing_data().unwrap().up_next_open
    }

    #[test]
    fn up_next_is_open_by_default_at_expanded_and_closed_at_medium() {
        let mut s = playing();
        s.model.set_window_width(1280.0);
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        assert!(up_next_open(&mut s));
        s.model.set_window_width(800.0);
        assert!(!up_next_open(&mut s));
    }

    #[test]
    fn the_up_next_toggle_holds_until_now_playing_closes_or_the_size_class_changes() {
        let mut s = playing();
        s.model.set_window_width(1280.0);
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.act(AppAction::NowPlaying(NowPlayingAction::ToggleUpNext));
        assert!(!up_next_open(&mut s));
        s.model.set_window_width(1100.0);
        assert!(!up_next_open(&mut s), "still Expanded");
        s.model.set_window_width(800.0);
        s.act(AppAction::NowPlaying(NowPlayingAction::ToggleUpNext));
        assert!(up_next_open(&mut s));
        s.model.set_window_width(1280.0);
        s.model.set_window_width(800.0);
        assert!(!up_next_open(&mut s), "the size class changed");
        s.act(AppAction::NowPlaying(NowPlayingAction::ToggleUpNext));
        s.act(AppAction::NowPlaying(NowPlayingAction::Close));
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        assert!(!up_next_open(&mut s), "reopened at the default");
    }

    #[test]
    fn closing_up_next_closes_it_at_either_size_class() {
        let mut s = playing();
        s.model.set_window_width(1280.0);
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.act(AppAction::NowPlaying(NowPlayingAction::CloseUpNext));
        assert!(!up_next_open(&mut s));
    }

    #[test]
    fn esc_at_medium_closes_up_next_before_now_playing() {
        let mut s = playing();
        s.model.set_window_width(800.0);
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.act(AppAction::NowPlaying(NowPlayingAction::ToggleUpNext));
        s.key(Intent::Esc);
        assert!(s.model.now_playing_open());
        assert!(!up_next_open(&mut s));
        s.key(Intent::Esc);
        assert!(!s.model.now_playing_open());
    }

    #[test]
    fn esc_at_expanded_leaves_now_playing_with_up_next_open() {
        let mut s = playing();
        s.model.set_window_width(1280.0);
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.key(Intent::Esc);
        assert!(!s.model.now_playing_open());
    }

    /// Playing "One" from a playlist of First's "One" and "Two", Second's "Three", then
    /// First's "Four".
    fn playing_two_albums() -> crate::model::test_support::Setup {
        use crate::model::test_support::{rescan, scanned, setup};
        use crate::views::playlists::PlaylistAction;
        let mut s = setup();
        let tracks = vec![
            scanned(&s.dir, "First", "One", 1),
            scanned(&s.dir, "First", "Two", 2),
            scanned(&s.dir, "Second", "Three", 1),
            scanned(&s.dir, "First", "Four", 3),
        ];
        rescan(&mut s, tracks);
        s.save("Mix", &["One", "Two", "Three", "Four"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Play));
        s.take_events();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s
    }

    #[test]
    fn up_next_groups_the_playing_track_the_rest_of_its_album_then_the_rest() {
        let mut s = playing_two_albums();
        let data = s.model.now_playing_data().unwrap();
        let groups = data.up_next;
        assert_eq!(groups.now, Some(0));
        assert_eq!(groups.next_from, 1..2, "Four comes after another album");
        assert_eq!(groups.rest, 2..4);
    }

    #[test]
    fn up_next_leaves_out_the_tracks_already_played() {
        use crate::views::context_menu::RowAction;
        let mut s = playing_two_albums();
        s.act(AppAction::NowPlaying(NowPlayingAction::Row(
            RowAction::Activate(2),
        )));
        s.take_events();
        let groups = s.model.now_playing_data().unwrap().up_next;
        assert_eq!(groups.now, Some(2));
        assert_eq!(groups.next_from, 3..3, "Three is Second's last");
        assert_eq!(groups.rest, 3..4);
        assert_eq!(groups.rows(), 2..4);
    }

    #[test]
    fn ctrl_a_in_now_playing_selects_the_rows_up_next_shows() {
        use crate::state::selection::ListId;
        use crate::views::context_menu::RowAction;
        let mut s = playing_two_albums();
        s.act(AppAction::NowPlaying(NowPlayingAction::Row(
            RowAction::Activate(2),
        )));
        s.take_events();
        s.key(Intent::SelectAll);
        let all: Vec<usize> = (0..4).collect();
        assert_eq!(s.model.selection.rows(&ListId::Queue, &all), [2, 3]);
    }

    #[test]
    fn the_artist_and_album_links_leave_now_playing_for_their_page() {
        use crate::state::nav::Page;
        let mut s = playing();
        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        let album = s.model.now_playing_data().unwrap().album.unwrap();
        s.act(AppAction::NowPlaying(NowPlayingAction::OpenAlbum(album.id)));
        assert!(!s.model.now_playing_open());
        assert_eq!(s.model.nav.current(), &Page::Album { album: album.id });

        s.act(AppAction::Bar(BarAction::OpenNowPlaying));
        s.act(AppAction::NowPlaying(NowPlayingAction::OpenArtist(
            album.artist_id,
        )));
        assert!(!s.model.now_playing_open());
        assert_eq!(s.model.nav.current(), &Page::Artist(album.artist_id));
    }
}
