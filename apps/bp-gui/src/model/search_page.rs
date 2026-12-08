//! The search page: its Data from the model's search cache, filled for the query shown
//! and refilled once the query or the library changes, and what the page reports.

use crate::state::nav::Page;
use crate::state::search::search;
use crate::views::search::{SearchAction, SearchData};

use super::{Model, Origin};

impl Model {
    /// The search page's Data, its results found first if the query shown has none
    /// yet; `None` when the page shown is not a search.
    pub fn search_data(&mut self) -> Option<SearchData<'_>> {
        let Page::Search(query) = self.nav.current() else {
            return None;
        };
        if self.search.as_ref().is_none_or(|r| r.query != *query) {
            let query = query.clone();
            self.artist_tiles();
            let tiles = self.artists.as_deref().unwrap_or_default();
            self.search = Some(search(&*self.library, tiles, &query));
        }
        let device_ready = self.ready_row_menus();
        Some(SearchData {
            size_class: self.size_class,
            results: self.search.as_ref()?,
            selection: &self.selection,
            playlists: self.menu_playlists(),
            device_ready,
            tab: self.search_tab,
        })
    }

    /// Applies what the search page reported.
    pub(super) fn search_action(&mut self, action: SearchAction) {
        match action {
            SearchAction::Artist(id) => self.open(Page::Artist(id)),
            SearchAction::Album(album) => self.open(Page::Album { album }),
            SearchAction::AlbumMenu(id, action) => {
                self.menu(Origin::AlbumTile(id), vec![0], action);
            }
            SearchAction::Row(action) => self.row_action(Origin::Search, action),
            SearchAction::Tab(tab) => self.search_tab = tab,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::AppAction;
    use crate::model::test_support::{Setup, rescan, scanned, scanned_by, setup_with};
    use crate::state::nav::Page;
    use crate::views::search::SearchAction;

    /// The track titles the search page's Data gives.
    fn search_titles(s: &mut Setup) -> Vec<String> {
        let data = s.model.search_data().expect("the search page is open");
        data.results
            .tracks
            .iter()
            .map(|(t, _)| t.title.clone())
            .collect()
    }

    #[test]
    fn the_search_page_shows_what_matches_the_query() {
        let mut s = setup_with(&["One", "Two"]);
        s.act(AppAction::Open(Page::Search("one".into())));
        assert_eq!(search_titles(&mut s), ["One"]);
    }

    #[test]
    fn a_new_query_refreshes_the_search_results() {
        let mut s = setup_with(&["One", "Two"]);
        s.act(AppAction::Open(Page::Search("one".into())));
        assert_eq!(search_titles(&mut s), ["One"]);
        s.act(AppAction::Open(Page::Search("two".into())));
        assert_eq!(search_titles(&mut s), ["Two"]);
    }

    #[test]
    fn a_library_change_refreshes_the_search_results() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Search("one".into())));
        assert_eq!(search_titles(&mut s), ["One"]);
        let tracks = vec![
            scanned(&s.dir, "First", "One", 1),
            scanned(&s.dir, "First", "Someone", 2),
        ];
        rescan(&mut s, tracks);
        assert_eq!(search_titles(&mut s), ["One", "Someone"]);
    }

    #[test]
    fn search_finds_an_artist_new_to_the_library() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Artists));
        s.model.artists_data();
        s.act(AppAction::Open(Page::Search("bea".into())));
        let artists = |s: &mut Setup| -> Vec<String> {
            let data = s.model.search_data().expect("the search page is open");
            data.results
                .artists
                .iter()
                .map(|t| t.name.clone())
                .collect()
        };
        assert!(artists(&mut s).is_empty());
        let bea = scanned_by(&s.dir, "Bea", "Third", "Three", 1);
        rescan(&mut s, vec![bea]);
        assert_eq!(artists(&mut s), ["Bea"]);
    }

    #[test]
    fn the_search_page_has_no_data_on_another_page() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        assert!(s.model.search_data().is_none());
    }

    #[test]
    fn opening_a_search_hit_opens_its_album_or_artist() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Search("first".into())));
        s.model.search_data();
        let album = s.model.library.albums(None)[0].id;
        s.act(AppAction::Search(SearchAction::Album(album)));
        assert_eq!(*s.model.nav().current(), Page::Album { album });
        let artist = s.model.library.album(album).unwrap().artist_id;
        s.act(AppAction::Search(SearchAction::Artist(artist)));
        assert_eq!(*s.model.nav().current(), Page::Artist(artist));
    }
}
