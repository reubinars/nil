//! Home's lead block: which album leads, its Data, what its controls do, and keeping
//! the track played last for when nothing is playing.

use crate::backend::{Album, PlayerCommand};
use crate::fmt::signal_path;
use crate::state::nav::Page;
use crate::views::home::{HomeAction, HomeData, LeadData};

use super::Model;

impl Model {
    /// Home's Data: the lead block, then Recently added; `None` off Home.
    pub fn home_data(&mut self) -> Option<HomeData<'_>> {
        if *self.nav.current() != Page::Home {
            return None;
        }
        let album = self.lead_album();
        let (title, device_ready) = self.prepare_grid()?;
        Some(HomeData {
            lead: album.map(|(album, loaded)| self.lead_data(album, loaded)),
            grid: self.grid_data(title, device_ready),
        })
    }

    /// The album that leads Home, and whether a track is loaded: the playing track's
    /// album, or the album played last; `None` with no history.
    fn lead_album(&mut self) -> Option<(Album, bool)> {
        if self.now_playing.index().is_some() {
            return self.playing_track_album().map(|album| (album, true));
        }
        let path = self.prefs.last_played.clone()?;
        self.album_of(&path).map(|album| (album, false))
    }

    fn lead_data(&self, album: Album, loaded: bool) -> LeadData<'_> {
        let np = &self.now_playing;
        let signal = np
            .current_item()
            .map(|item| signal_path(np, item, self.selected_name().unwrap_or("No device")));
        LeadData {
            album,
            np,
            loaded,
            signal,
            spectrum: np.index().map(|_| self.spectrum.levels().as_slice()),
        }
    }

    /// Applies what Home reported.
    pub(super) fn home_action(&mut self, action: HomeAction) {
        match action {
            HomeAction::PlayPause if self.now_playing.index().is_none() => self.play_last(),
            HomeAction::PlayPause => self.play_pause(),
            HomeAction::Previous => self.transport(PlayerCommand::Previous),
            HomeAction::Next => self.transport(PlayerCommand::Next),
            HomeAction::Seek(position) => self.transport(PlayerCommand::Seek { position }),
            HomeAction::OpenNowPlaying => {
                if self.now_playing.index().is_some() {
                    self.now_playing_open = true;
                }
            }
            HomeAction::SeeAll => self.open(Page::Albums),
        }
    }

    /// Plays the album played last, from the track played last.
    fn play_last(&mut self) {
        let Some(path) = self.prefs.last_played.clone() else {
            return;
        };
        let Some(album) = self.album_of(&path) else {
            return;
        };
        let tracks = self.library.tracks(album.id);
        let start = tracks.iter().position(|t| t.path == path).unwrap_or(0);
        self.play_album(album, &tracks, start);
    }

    /// Keeps the track that is loaded as the one played last, for Home's lead in this
    /// session and the next.
    pub(super) fn remember_last_played(&mut self) {
        let Some(path) = self.now_playing.current_item().map(|i| &i.path) else {
            return;
        };
        if self.prefs.last_played.as_ref() != Some(path) {
            self.prefs.last_played = Some(path.clone());
            self.save_prefs();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::backend::{PlayerCommand, PlayerEvent};
    use crate::model::AppAction;
    use crate::model::test_support::{music_file, playing, setup_prefs, setup_with};
    use crate::prefs::Prefs;
    use crate::state::nav::Page;
    use crate::views::home::HomeAction;

    /// The lead's album title and whether a track is loaded; `None` with no lead.
    fn lead(s: &mut crate::model::test_support::Setup) -> Option<(String, bool)> {
        let lead = s.model.home_data()?.lead?;
        Some((lead.album.title.clone(), lead.loaded))
    }

    #[test]
    fn the_playing_album_leads_home() {
        let mut s = playing();
        s.act(AppAction::Open(Page::Home));
        assert_eq!(lead(&mut s), Some(("First".to_owned(), true)));
    }

    #[test]
    fn with_no_history_home_has_no_lead() {
        let mut s = setup_with(&["One"]);
        assert_eq!(lead(&mut s), None);
    }

    #[test]
    fn once_the_queue_ends_the_album_played_last_leads() {
        let mut s = playing();
        s.act(AppAction::Open(Page::Home));
        s.model.poll(Instant::now());
        s.player
            .inject(PlayerEvent::Engine(bp_engine::Event::QueueFinished));
        s.model.poll(Instant::now());
        assert_eq!(lead(&mut s), Some(("First".to_owned(), false)));
    }

    #[test]
    fn the_album_played_last_in_an_earlier_session_leads() {
        let mut s = setup_prefs(&["One", "Two"], |dir| Prefs {
            last_played: Some(music_file(dir, "Two")),
            ..Prefs::default()
        });
        assert_eq!(lead(&mut s), Some(("First".to_owned(), false)));
    }

    #[test]
    fn a_track_played_last_that_left_the_library_leaves_no_lead() {
        let mut s = setup_prefs(&["One"], |dir| Prefs {
            last_played: Some(music_file(dir, "Gone")),
            ..Prefs::default()
        });
        assert_eq!(lead(&mut s), None);
    }

    #[test]
    fn the_lead_is_only_on_home() {
        let mut s = playing();
        s.act(AppAction::Open(Page::Albums));
        assert_eq!(lead(&mut s), None);
    }

    #[test]
    fn play_on_the_album_played_last_plays_it_from_that_track() {
        let mut s = setup_prefs(&["One", "Two"], |dir| Prefs {
            last_played: Some(music_file(dir, "Two")),
            ..Prefs::default()
        });
        s.act(AppAction::Home(HomeAction::PlayPause));
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("no Play sent");
        };
        let titles: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!((titles, start), (vec!["One", "Two"], 1));
    }

    #[test]
    fn the_leads_transport_goes_to_the_player() {
        let mut s = playing();
        s.act(AppAction::Home(HomeAction::Next));
        assert_eq!(s.last_sent(), Some(PlayerCommand::Next));
        s.act(AppAction::Home(HomeAction::PlayPause));
        assert_eq!(s.last_sent(), Some(PlayerCommand::Pause));
        s.act(AppAction::Home(HomeAction::OpenNowPlaying));
        assert!(s.model.now_playing_open());
    }

    #[test]
    fn see_all_opens_albums() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Home(HomeAction::SeeAll));
        assert_eq!(*s.model.nav().current(), Page::Albums);
    }

    #[test]
    fn the_track_played_last_is_saved() {
        let mut s = setup_prefs(&["One", "Two"], |_| Prefs::default());
        s.act(AppAction::Open(Page::Albums));
        let album = s.model.library.albums(None)[0].id;
        s.act(AppAction::Open(Page::Album { album }));
        s.model.poll(Instant::now());
        s.act(AppAction::AlbumPage(
            crate::views::album_page::PageAction::Play(1),
        ));
        s.model.poll(Instant::now());
        let saved = Prefs::load(&s.dir.path().join("gui.toml"));
        assert_eq!(saved.last_played, Some(music_file(&s.dir, "Two")));
    }
}
