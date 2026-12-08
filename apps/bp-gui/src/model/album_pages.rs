//! The album grid pages (Home and Albums), the Artists page and the album page:
//! their Data from the model's caches, what they report, and picking up a library
//! change, which resets those caches.

use crate::backend::{Album, ScanStatus, Track};
use crate::state::nav::Page;
use crate::views::album_page::{PageAction, PageData};
use crate::views::albums::{AlbumGridData, TileAction};
use crate::views::artists::ArtistsData;

use super::{Effect, Model, Origin};

/// Albums on the Home page.
const RECENT_ALBUMS: usize = 30;

impl Model {
    /// The album grid's Data, its albums read first if needed; `None` when the page
    /// shown is not a grid of albums.
    pub fn album_grid_data(&mut self) -> Option<AlbumGridData<'_>> {
        let (title, device_ready) = self.prepare_grid()?;
        Some(self.grid_data(title, device_ready))
    }

    /// Reads the grid page's albums if they are not yet read; returns its title and
    /// whether the tile menus can play. `None` off a grid page.
    pub(super) fn prepare_grid(&mut self) -> Option<(String, bool)> {
        let page = self.nav.current().clone();
        if !page.is_album_grid() {
            return None;
        }
        if self.grid_albums.as_ref().is_none_or(|(p, _)| *p != page) {
            let albums = match page {
                Page::Home => self.library.recently_added(RECENT_ALBUMS),
                _ => self.library.albums(None),
            };
            self.grid_albums = Some((page.clone(), albums));
        }
        let title = match page {
            Page::Home => "Recently added".to_owned(),
            _ => "Albums".to_owned(),
        };
        Some((title, self.ready_row_menus()))
    }

    /// The grid page's Data, once [`Model::prepare_grid`] has read its albums.
    pub(super) fn grid_data(&self, title: String, device_ready: bool) -> AlbumGridData<'_> {
        AlbumGridData {
            size_class: self.size_class,
            title,
            show_count: *self.nav.current() != Page::Home,
            albums: self.grid_albums.as_ref().map_or(&[][..], |(_, a)| a),
            playlists: self.menu_playlists(),
            device_ready,
        }
    }

    /// The Artists page's Data, its tiles built first if needed.
    pub fn artists_data(&mut self) -> ArtistsData<'_> {
        ArtistsData {
            size_class: self.size_class,
            tiles: self.artist_tiles(),
        }
    }

    /// The album page's Data, as [`Model::load_album_page`] read it; `None` when the
    /// page shown is not an album, or the library has no such album. `reveal` is the
    /// row the shell scrolls into view.
    pub fn album_page_data(&mut self, reveal: Option<usize>) -> Option<PageData<'_>> {
        let Page::Album { album: id } = *self.nav.current() else {
            return None;
        };
        if self.page.as_ref().is_none_or(|(a, _)| a.id != id) {
            return None;
        }
        let device_ready = self.ready_row_menus();
        let (album, tracks) = self.page.as_ref()?;
        Some(PageData {
            size_class: self.size_class,
            album,
            tracks,
            selection: &self.selection,
            reveal,
            playlists: self.menu_playlists(),
            device_ready,
            playing: self
                .now_playing
                .current_item()
                .map(|item| item.path.as_path()),
            device: self.selected_name().zip(self.selected_caps.as_ref()),
            track_errors: &self.now_playing.track_errors,
            paused: !self.now_playing.is_playing(),
            more: &self.more_by,
        })
    }

    /// Reads the album page shown, its tracks and More by, unless they are read already;
    /// run by the handler and by `poll`, so the page's Data finds them.
    pub(super) fn load_album_page(&mut self) {
        let Page::Album { album: id } = *self.nav.current() else {
            return;
        };
        if self.page.as_ref().is_some_and(|(a, _)| a.id == id) {
            return;
        }
        if let Some(album) = self.library.album(id) {
            self.more_by = self.more_by_artist(&album);
            self.page = Some((album, self.library.tracks(id)));
        }
    }

    /// The other albums by `album`'s artist.
    fn more_by_artist(&self, album: &Album) -> Vec<Album> {
        let mut more = self.library.albums(Some(album.artist_id));
        more.retain(|a| a.id != album.id);
        more
    }

    /// Applies what an album grid tile reported.
    pub(super) fn tile_action(&mut self, action: TileAction) {
        match action {
            TileAction::Open(id) => self.open(Page::Album { album: id }),
            TileAction::Menu(id, action) => self.menu(Origin::AlbumTile(id), vec![0], action),
        }
    }

    /// Applies what the album page reported.
    pub(super) fn album_page_action(&mut self, action: PageAction) {
        let Page::Album { album: id } = *self.nav.current() else {
            return;
        };
        match action {
            PageAction::OpenArtist(artist) => self.open(Page::Artist(artist)),
            PageAction::Row(action) => self.row_action(Origin::Album(id), action),
            PageAction::Play(start) => {
                if let Some((album, tracks)) = self.page.clone() {
                    self.play_album(album, &tracks, start);
                }
            }
            PageAction::Tile(action) => self.tile_action(action),
            PageAction::Shuffle => {
                if let Some((album, tracks)) = self.page.clone() {
                    self.shuffle_album(album, &tracks);
                }
            }
        }
    }

    /// Releases the album page once a grid of albums or an artist page is shown in its
    /// place, as that page's frame would: the page's art goes with it.
    pub(super) fn release_album_page(&mut self) {
        let page = self.nav.current();
        let grid = page.is_album_grid() || matches!(page, Page::Artist(_));
        // The grid is drawn only with a music folder set and Now Playing closed.
        let shown = grid && !self.now_playing_open && !self.no_music_folders();
        if shown && self.page.take().is_some() {
            self.effects.push(Effect::ReleasePageArt);
        }
    }

    /// Picks up library changes: a changed scan status or revision means the index
    /// may have changed, and so does a change made from the UI once no scan is running.
    /// The page caches are reset and the open album page reloads in place.
    pub(super) fn poll_library(&mut self) {
        let status = self.library.scan_status();
        let revision = self.library.revision();
        let scanning = matches!(status, ScanStatus::Scanning { .. });
        if status != self.scan_status
            || revision != self.library_revision
            || (self.library_changed && !scanning)
        {
            // A scan's progress ticks leave the rows as they are; a finished scan, a new
            // revision or a change made from the UI may have changed the list.
            let mut changed = revision != self.library_revision
                || (self.library_changed && !scanning)
                || (matches!(self.scan_status, ScanStatus::Scanning { .. }) && !scanning);
            self.library_revision = revision;
            if !scanning {
                self.library_changed = false;
            }
            if matches!(status, ScanStatus::Done { .. }) {
                let keep = self.library.albums(None).iter().map(|a| a.id).collect();
                self.effects.push(Effect::PruneArt(keep));
            }
            self.scan_status = status;
            self.nav.validate(&*self.library);
            self.grid_albums = None;
            self.artists = None;
            self.search = None;
            self.search_box.forget_suggestions();
            if self.reload_artist_page() {
                changed = true;
            }
            self.forget_open_playlist();
            // Reload the open page in place; if its album vanished, `validate` went
            // to the grid, which releases the page.
            if let Some((album, tracks)) = &mut self.page
                && let Some(fresh) = self.library.album(album.id)
            {
                let reloaded = self.library.tracks(fresh.id);
                let same = |a: &Track, b: &Track| a.id == b.id && a.path == b.path;
                if reloaded.len() != tracks.len()
                    || !reloaded.iter().zip(tracks.iter()).all(|(a, b)| same(a, b))
                {
                    changed = true;
                }
                *tracks = reloaded;
                *album = fresh;
            }
            if let Some(more) = self.page.as_ref().map(|(a, _)| self.more_by_artist(a)) {
                self.more_by = more;
            }
            if changed {
                self.selection.clear();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::backend::{PlayerCommand, ScanStatus};
    use crate::model::test_support::{
        Setup, grid_titles, open_album, page_titles, rescan, scanned, scanned_by, setup_with,
    };
    use crate::model::{AppAction, Effect, Origin};
    use crate::state::nav::Page;
    use crate::state::selection::Click;
    use crate::views::album_page::PageAction;
    use crate::views::albums::TileAction;
    use crate::views::context_menu::RowAction;

    #[test]
    fn a_library_change_refreshes_the_album_grid() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        assert_eq!(grid_titles(&mut s), ["First"]);
        let second = scanned(&s.dir, "Second", "Two", 1);
        rescan(&mut s, vec![second]);
        assert_eq!(grid_titles(&mut s), ["Second"]);
    }

    #[test]
    fn a_library_change_refreshes_the_artists_page() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Artists));
        let names = |s: &mut Setup| -> Vec<String> {
            s.model
                .artists_data()
                .tiles
                .iter()
                .map(|t| t.name.clone())
                .collect()
        };
        assert_eq!(names(&mut s), ["Ada"]);
        let bea = scanned_by(&s.dir, "Bea", "Third", "Three", 1);
        rescan(&mut s, vec![bea]);
        assert_eq!(names(&mut s), ["Bea"]);
    }

    #[test]
    fn a_library_change_reloads_the_open_album_page_in_place() {
        let mut s = setup_with(&["One"]);
        open_album(&mut s);
        assert_eq!(page_titles(&mut s), ["One"]);
        let tracks = vec![
            scanned(&s.dir, "First", "One", 1),
            scanned(&s.dir, "First", "Two", 2),
        ];
        rescan(&mut s, tracks);
        assert!(matches!(s.model.nav().current(), Page::Album { .. }));
        assert_eq!(page_titles(&mut s), ["One", "Two"]);
    }

    #[test]
    fn a_library_change_that_changes_the_album_page_clears_its_selection() {
        let mut s = setup_with(&["One", "Two"]);
        open_album(&mut s);
        page_titles(&mut s);
        let album = s.model.library.albums(None)[0].id;
        s.act(AppAction::Row(
            Origin::Album(album),
            RowAction::Select(0, Click::Plain),
        ));
        assert!(!s.model.selection().is_empty());
        let one = scanned(&s.dir, "First", "One", 1);
        rescan(&mut s, vec![one]);
        assert!(s.model.selection().is_empty());
    }

    #[test]
    fn a_finished_scan_prunes_art_of_albums_gone_from_the_library() {
        let mut s = setup_with(&["One"]);
        s.library
            .set_scan_status(ScanStatus::Scanning { done: 0, total: 1 });
        assert_eq!(s.model.poll(Instant::now()), []);
        s.library
            .set_tracks(vec![scanned(&s.dir, "Second", "Two", 1)]);
        s.library
            .set_scan_status(ScanStatus::Done { unreadable: 0 });
        let effects = s.model.poll(Instant::now());
        let keep = s.model.library.albums(None).iter().map(|a| a.id).collect();
        assert_eq!(effects, [Effect::PruneArt(keep)]);
        assert_eq!(s.model.poll(Instant::now()), []);
    }

    #[test]
    fn a_rescan_that_is_not_done_prunes_no_art() {
        let mut s = setup_with(&["One"]);
        let second = scanned(&s.dir, "Second", "Two", 1);
        assert_eq!(rescan(&mut s, vec![second]), []);
    }

    #[test]
    fn a_grid_shown_in_place_of_the_album_page_releases_its_art() {
        let mut s = setup_with(&["One"]);
        open_album(&mut s);
        page_titles(&mut s);
        s.act(AppAction::Open(Page::Albums));
        assert_eq!(s.model.poll(Instant::now()), [Effect::ReleasePageArt]);
        assert_eq!(s.model.poll(Instant::now()), []);
    }

    #[test]
    fn the_album_page_keeps_its_art_while_now_playing_covers_the_grid() {
        let mut s = setup_with(&["One"]);
        open_album(&mut s);
        page_titles(&mut s);
        s.act(AppAction::Open(Page::Albums));
        s.model.now_playing_open = true;
        assert_eq!(s.model.poll(Instant::now()), []);
        s.model.now_playing_open = false;
        assert_eq!(s.model.poll(Instant::now()), [Effect::ReleasePageArt]);
    }

    #[test]
    fn the_album_page_keeps_its_art_on_a_page_that_is_not_a_grid() {
        let mut s = setup_with(&["One"]);
        open_album(&mut s);
        page_titles(&mut s);
        s.act(AppAction::Open(Page::Settings));
        assert_eq!(s.model.poll(Instant::now()), []);
    }

    #[test]
    fn play_on_the_album_page_plays_the_album_from_that_track() {
        let mut s = setup_with(&["One", "Two"]);
        open_album(&mut s);
        page_titles(&mut s);
        s.act(AppAction::AlbumPage(PageAction::Play(1)));
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("no Play sent");
        };
        let titles: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!((titles, start), (vec!["One", "Two"], 1));
    }

    #[test]
    fn shuffle_on_the_album_page_plays_every_track_once_out_of_album_order() {
        let album = ["One", "Two", "Three", "Four", "Five"];
        for seed in 0..32 {
            let mut s = setup_with(&album);
            s.model.shuffle_seed = seed;
            open_album(&mut s);
            page_titles(&mut s);
            s.act(AppAction::AlbumPage(PageAction::Shuffle));
            let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
                panic!("no Play sent");
            };
            let titles: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
            assert_eq!(start, 0);
            assert_ne!(titles, album, "seed {seed} kept the album's order");
            let mut sorted = titles.clone();
            sorted.sort_unstable();
            let mut expected = album.to_vec();
            expected.sort_unstable();
            assert_eq!(sorted, expected, "seed {seed} lost or doubled a track");
        }
    }

    #[test]
    fn shuffle_orders_differ_between_seeds() {
        let album = ["One", "Two", "Three", "Four", "Five"];
        let order = |seed| {
            let mut s = setup_with(&album);
            s.model.shuffle_seed = seed;
            open_album(&mut s);
            page_titles(&mut s);
            s.act(AppAction::AlbumPage(PageAction::Shuffle));
            let Some(PlayerCommand::Play { items, .. }) = s.last_sent() else {
                panic!("no Play sent");
            };
            items.into_iter().map(|i| i.title).collect::<Vec<_>>()
        };
        assert_ne!(order(1), order(2));
    }

    #[test]
    fn opening_a_grid_tile_opens_its_album() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        let album = s.model.library.albums(None)[0].id;
        s.act(AppAction::AlbumGrid(TileAction::Open(album)));
        assert_eq!(*s.model.nav().current(), Page::Album { album });
    }

    #[test]
    fn the_poll_picks_up_a_finished_scan() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        assert_eq!(grid_titles(&mut s), ["First"]);
        s.library
            .set_scan_status(ScanStatus::Scanning { done: 0, total: 1 });
        s.model.poll(Instant::now());
        s.library
            .set_tracks(vec![scanned(&s.dir, "Second", "Two", 1)]);
        s.library
            .set_scan_status(ScanStatus::Done { unreadable: 0 });
        let effects = s.model.poll(Instant::now());
        assert!(matches!(effects.as_slice(), [Effect::PruneArt(_)]));
        assert_eq!(grid_titles(&mut s), ["Second"]);
    }
}
