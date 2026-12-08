//! An artist's page: its Data from the albums and tracks read when it opens, Play,
//! Shuffle and its rows.

use crate::backend::{ArtistId, PlayerCommand, Track};
use crate::state::artists::artist_page;
use crate::state::nav::Page;
use crate::views::artist_page::{ArtistAction, ArtistPageData};

use super::{Model, Origin, album_items, shuffle};

impl Model {
    /// The artist page's Data, as [`Model::load_artist_page`] read it; `None` when the
    /// page shown is not an artist, or the library has no such artist.
    pub fn artist_page_data(&mut self) -> Option<ArtistPageData<'_>> {
        let Page::Artist(id) = *self.nav.current() else {
            return None;
        };
        self.artist_page.as_ref().filter(|p| p.id == id)?;
        let device_ready = self.ready_row_menus();
        Some(ArtistPageData {
            artist: self.artist_page.as_ref()?,
            selection: &self.selection,
            playlists: self.menu_playlists(),
            device_ready,
            playing: self
                .now_playing
                .current_item()
                .map(|item| item.path.as_path()),
            paused: !self.now_playing.is_playing(),
            size_class: self.size_class,
        })
    }

    /// Reads the artist page shown, unless it is read already; run by the handler and
    /// by `poll`, so the page's Data finds it.
    pub(super) fn load_artist_page(&mut self) {
        let Page::Artist(id) = *self.nav.current() else {
            return;
        };
        if self.artist_page.as_ref().is_none_or(|p| p.id != id) {
            self.artist_page = artist_page(&*self.library, id);
        }
    }

    /// Reads the open artist page again after a library change; answers whether its
    /// rows changed.
    pub(super) fn reload_artist_page(&mut self) -> bool {
        let Some(old) = self.artist_page.take() else {
            return false;
        };
        let fresh = artist_page(&*self.library, old.id);
        let same =
            |a: &(Track, usize), b: &(Track, usize)| a.0.id == b.0.id && a.0.path == b.0.path;
        let changed = fresh.as_ref().is_none_or(|f| {
            f.tracks.len() != old.tracks.len()
                || !f.tracks.iter().zip(&old.tracks).all(|(a, b)| same(a, b))
        });
        self.artist_page = fresh;
        changed
    }

    /// The open artist page's tracks, if it is artist `id`'s.
    pub(super) fn artist_tracks(&self, id: ArtistId) -> &[(Track, usize)] {
        self.artist_page
            .as_ref()
            .filter(|p| p.id == id)
            .map_or(&[], |p| &p.tracks)
    }

    /// Applies what the artist page reported.
    pub(super) fn artist_page_action(&mut self, action: ArtistAction) {
        let Page::Artist(id) = *self.nav.current() else {
            return;
        };
        match action {
            ArtistAction::Play => self.play_artist_from(0),
            ArtistAction::Shuffle => {
                let items = shuffle::shuffled(self.artist_items(id), &mut self.shuffle_seed);
                self.play_items(items, 0);
            }
            ArtistAction::Row(action) => self.row_action(Origin::Artist(id), action),
            ArtistAction::Tile(action) => self.tile_action(action),
        }
    }

    /// Plays the open artist page's tracks from row `row`.
    pub(super) fn play_artist_from(&mut self, row: usize) {
        let Page::Artist(id) = *self.nav.current() else {
            return;
        };
        let items = self.artist_items(id);
        if row < items.len() {
            self.play_items(items, row);
        }
    }

    fn artist_items(&self, id: ArtistId) -> Vec<crate::backend::QueueItem> {
        let tracks: Vec<Track> = self
            .artist_tracks(id)
            .iter()
            .map(|(t, _)| t.clone())
            .collect();
        album_items(&tracks)
    }

    /// Plays `items` from `start`; they are no one album's.
    fn play_items(&mut self, items: Vec<crate::backend::QueueItem>, start: usize) {
        if items.is_empty() {
            return;
        }
        self.playing_album = None;
        self.send(PlayerCommand::Play { items, start });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::backend::index::ScannedTrack;
    use crate::backend::{ArtistId, PlayerCommand, ScanStatus};
    use crate::model::test_support::{Setup, rescan, scanned_by, setup_with};
    use crate::model::{AppAction, Origin};
    use crate::state::nav::Page;
    use crate::state::selection::Click;
    use crate::views::artist_page::ArtistAction;
    use crate::views::context_menu::{MenuAction, RowAction};

    fn dated(mut t: ScannedTrack, year: u16) -> ScannedTrack {
        t.year = Some(year);
        t
    }

    /// Bea's two albums, "Old" (1990: A1, A2) and "New" (2000: B1), and Ada's "First";
    /// Bea's page open.
    fn bea() -> (Setup, ArtistId) {
        let mut s = setup_with(&["Solo"]);
        let mut tracks = vec![
            dated(scanned_by(&s.dir, "Bea", "Old", "A1", 1), 1990),
            dated(scanned_by(&s.dir, "Bea", "Old", "A2", 2), 1990),
            dated(scanned_by(&s.dir, "Bea", "New", "B1", 1), 2000),
        ];
        tracks.push(scanned_by(&s.dir, "Ada", "First", "Solo", 1));
        rescan(&mut s, tracks);
        let bea = s
            .model
            .artist_tiles()
            .iter()
            .find(|t| t.name == "Bea")
            .unwrap()
            .id;
        s.act(AppAction::Open(Page::Artist(bea)));
        (s, bea)
    }

    fn sent_titles(s: &Setup) -> (Vec<String>, usize) {
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("no Play sent");
        };
        (items.into_iter().map(|i| i.title).collect(), start)
    }

    #[test]
    fn the_artist_page_lists_every_track_newest_album_first() {
        let (mut s, _) = bea();
        let data = s.model.artist_page_data().expect("an artist page is open");
        assert_eq!(data.artist.name, "Bea");
        let titles: Vec<_> = data
            .artist
            .tracks
            .iter()
            .map(|(t, _)| t.title.as_str())
            .collect();
        assert_eq!(titles, ["B1", "A1", "A2"]);
    }

    #[test]
    fn play_plays_every_track_newest_album_first() {
        let (mut s, _) = bea();
        s.act(AppAction::ArtistPage(ArtistAction::Play));
        assert_eq!(
            sent_titles(&s),
            (vec!["B1".into(), "A1".into(), "A2".into()], 0)
        );
    }

    #[test]
    fn activating_a_row_plays_every_track_from_it() {
        let (mut s, _) = bea();
        s.act(AppAction::ArtistPage(ArtistAction::Row(
            RowAction::Activate(2),
        )));
        assert_eq!(
            sent_titles(&s),
            (vec!["B1".into(), "A1".into(), "A2".into()], 2)
        );
    }

    #[test]
    fn shuffle_plays_every_track_once_out_of_order() {
        for seed in 0..16 {
            let (mut s, _) = bea();
            s.model.shuffle_seed = seed;
            s.act(AppAction::ArtistPage(ArtistAction::Shuffle));
            let (mut titles, start) = sent_titles(&s);
            assert_eq!(start, 0);
            assert_ne!(titles, ["B1", "A1", "A2"], "seed {seed} kept the order");
            titles.sort_unstable();
            assert_eq!(
                titles,
                ["A1", "A2", "B1"],
                "seed {seed} lost or doubled a track"
            );
        }
    }

    #[test]
    fn a_row_menu_on_the_artist_page_acts_on_its_tracks() {
        let (mut s, bea) = bea();
        s.act(AppAction::Menu(
            Origin::Artist(bea),
            vec![1, 2],
            MenuAction::Play,
        ));
        assert_eq!(sent_titles(&s), (vec!["A1".into(), "A2".into()], 0));
        s.act(AppAction::Menu(
            Origin::Artist(bea),
            vec![0],
            MenuAction::GoToAlbum,
        ));
        assert!(matches!(s.model.nav().current(), Page::Album { .. }));
    }

    #[test]
    fn a_library_change_reloads_the_artist_page_and_clears_its_selection() {
        let (mut s, bea) = bea();
        s.act(AppAction::Row(
            Origin::Artist(bea),
            RowAction::Select(0, Click::Plain),
        ));
        assert!(!s.model.selection().is_empty());
        // A scan runs and finishes with only "New" left.
        s.library
            .set_scan_status(ScanStatus::Scanning { done: 0, total: 1 });
        s.model.poll(Instant::now());
        let tracks = vec![dated(scanned_by(&s.dir, "Bea", "New", "B1", 1), 2000)];
        rescan(&mut s, tracks);
        let data = s.model.artist_page_data().expect("the artist page stays");
        assert_eq!(data.artist.tracks.len(), 1);
        assert!(s.model.selection().is_empty());
    }
}
