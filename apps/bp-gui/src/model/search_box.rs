//! The title bar's search field: what it shows, the suggestions flyout under it, and
//! the keys that move through the flyout and open what was picked.

use crate::state::nav::Page;
use crate::state::search::{SearchTab, Suggestion, search, suggestions};
use crate::views::suggestions::SuggestionsData;

use super::{Effect, Model};

/// What the search field holds between frames.
#[derive(Debug, Default)]
pub(crate) struct SearchBox {
    /// What the user typed since the page last changed; `None` while the field shows
    /// the page's query.
    typed: Option<String>,
    /// The suggestions flyout is open.
    open: bool,
    /// The flyout row Up and Down moved to, which Enter opens.
    selected: Option<usize>,
    /// The flyout's rows and the text they were found for.
    suggestions: Option<(String, Vec<Suggestion>)>,
}

impl SearchBox {
    /// The library changed: the suggestions are found again.
    pub(crate) fn forget_suggestions(&mut self) {
        self.suggestions = None;
    }
}

impl Model {
    /// The search field's text: what was typed, else the search page's query.
    pub(crate) fn search_text(&self) -> String {
        match (&self.search_box.typed, self.nav.current()) {
            (Some(typed), _) => typed.clone(),
            (None, Page::Search(query)) => query.clone(),
            (None, _) => String::new(),
        }
    }

    /// The suggestions flyout's Data, found first for the text in the field; `None`
    /// while the flyout is closed.
    pub fn suggestions_data(&mut self) -> Option<SuggestionsData<'_>> {
        if !self.search_box.open {
            return None;
        }
        self.find_suggestions();
        let (query, items) = self.search_box.suggestions.as_ref()?;
        Some(SuggestionsData {
            query,
            items,
            selected: self.search_box.selected,
        })
    }

    /// The flyout's rows for the field's text, found again if the text moved on.
    fn find_suggestions(&mut self) -> &[Suggestion] {
        let text = self.search_text();
        let query = text.trim();
        if self
            .search_box
            .suggestions
            .as_ref()
            .is_none_or(|(q, _)| q != query)
        {
            self.artist_tiles();
            let tiles = self.artists.as_deref().unwrap_or_default();
            let found = search(&*self.library, tiles, query);
            self.search_box.suggestions = Some((query.to_owned(), suggestions(&found)));
        }
        self.search_box
            .suggestions
            .as_ref()
            .map_or(&[], |(_, items)| items.as_slice())
    }

    /// The field's text changed: the flyout opens on it, nothing selected, and closes
    /// once the field is empty.
    pub(super) fn search_typed(&mut self, text: String) {
        self.search_box.open = !text.trim().is_empty();
        self.search_box.typed = Some(text);
        self.search_box.selected = None;
    }

    /// The field got the keyboard: the flyout opens again on the text it holds.
    pub(super) fn search_focused(&mut self) {
        self.search_box.open = !self.search_text().trim().is_empty();
    }

    /// The flyout closed itself: a click outside it and the field.
    pub(super) fn close_suggestions(&mut self) {
        self.search_box.open = false;
        self.search_box.selected = None;
    }

    /// The page changed: the field shows the new page's query, the flyout closed.
    pub(super) fn reset_search_box(&mut self) {
        self.search_box.typed = None;
        self.close_suggestions();
    }

    /// Up (`-1`) or Down (`1`) in the field: the flyout opens, and the selection moves
    /// a row, past either end to no row.
    pub(super) fn move_suggestion(&mut self, step: isize) {
        let n = self.find_suggestions().len();
        self.search_box.open = true;
        if n == 0 {
            return;
        }
        let last = n - 1;
        self.search_box.selected = match self.search_box.selected {
            None if step > 0 => Some(0),
            None => Some(last),
            Some(0) if step < 0 => None,
            Some(i) if i >= last && step > 0 => None,
            Some(i) => Some(i.saturating_add_signed(step)),
        };
    }

    /// Enter in the field: opens the selected row, or with none the results page.
    pub(super) fn search_enter(&mut self) {
        match self.search_box.selected {
            Some(i) => self.pick_suggestion(i),
            None => self.show_results(),
        }
    }

    /// Opens the flyout's row `i`: an artist or album opens its page, a track plays
    /// its album from it, and "See all" opens the results page.
    pub(super) fn pick_suggestion(&mut self, i: usize) {
        let Some(item) = self.find_suggestions().get(i).cloned() else {
            return;
        };
        match item {
            Suggestion::Artist(tile) => self.open(Page::Artist(tile.id)),
            Suggestion::Album(album) => self.open(Page::Album { album: album.id }),
            Suggestion::Track(track, album) => {
                self.reset_search_box();
                let tracks = self.library.tracks(album.id);
                let start = tracks.iter().position(|t| t.id == track.id).unwrap_or(0);
                self.play_album(album, &tracks, start);
            }
            Suggestion::All => self.show_results(),
        }
    }

    /// Opens the results page for the field's text, on its All tab.
    fn show_results(&mut self) {
        let text = self.search_text();
        let query = text.trim();
        if query.is_empty() {
            return;
        }
        self.nav.search(query, self.facts.page_scroll);
        self.effects.push(Effect::RestoreScroll(self.nav.scroll()));
        self.reset_search_box();
        self.search_tab = SearchTab::All;
    }

    /// Esc in the field: closes the flyout, else clears the field. The field keeps
    /// the keyboard.
    pub(super) fn search_esc(&mut self) {
        if self.search_box.open {
            self.close_suggestions();
        } else {
            self.search_box.typed = Some(String::new());
        }
        self.effects.push(Effect::FocusSearch);
    }

    /// Whether the search field takes Esc now: while the flyout is open or the field
    /// holds text.
    pub(super) fn search_takes_esc(&self) -> bool {
        self.search_box.open || !self.search_text().is_empty()
    }

    /// Whether the field takes Up, Down and Enter now: while it holds a query.
    pub(super) fn search_takes_keys(&self) -> bool {
        !self.search_text().trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use crate::backend::PlayerCommand;
    use crate::model::test_support::{Setup, rescan, scanned_by, setup, setup_with};
    use crate::model::{AppAction, Effect, Intent, UiFacts};
    use crate::state::nav::Page;
    use crate::state::search::{SearchTab, Suggestion};
    use crate::state::support::testutil::dsd;
    use crate::views::search::SearchAction;
    use crate::views::top_bar::TopBarAction;

    /// The keyboard is in the search field.
    const IN_SEARCH: UiFacts = UiFacts {
        typing: true,
        search_focused: true,
        ..UiFacts::NONE
    };

    fn type_text(s: &mut Setup, text: &str) {
        s.act(AppAction::TopBar(TopBarAction::QueryChanged(text.into())));
    }

    fn key(s: &mut Setup, intent: Intent) -> Vec<Effect> {
        s.key_with(intent, IN_SEARCH)
    }

    /// The flyout's rows, each as "kind: name"; `None` while it is closed.
    fn flyout(s: &mut Setup) -> Option<Vec<String>> {
        let data = s.model.suggestions_data()?;
        let rows = data
            .items
            .iter()
            .map(|item| match item {
                Suggestion::Artist(t) => format!("artist: {}", t.name),
                Suggestion::Album(a) => format!("album: {}", a.title),
                Suggestion::Track(t, _) => format!("track: {}", t.title),
                Suggestion::All => "all".to_owned(),
            })
            .collect();
        Some(rows)
    }

    fn selected(s: &mut Setup) -> Option<usize> {
        s.model.suggestions_data().and_then(|d| d.selected)
    }

    /// A library of five "Blue" artists, each with a "Blue" album of two "Blue" tracks.
    fn blues() -> Setup {
        let mut s = setup();
        let tracks = (1..=5)
            .flat_map(|n| {
                let artist = format!("Blue {n}");
                let album = format!("Blue Album {n}");
                [
                    scanned_by(&s.dir, &artist, &album, &format!("Blue Track {n}a"), 1),
                    scanned_by(&s.dir, &artist, &album, &format!("Blue Track {n}b"), 2),
                ]
            })
            .collect();
        rescan(&mut s, tracks);
        s
    }

    #[test]
    fn typing_opens_the_flyout_and_stays_on_the_page() {
        let mut s = setup_with(&["One", "Two"]);
        s.act(AppAction::Open(Page::Albums));
        assert_eq!(flyout(&mut s), None);
        type_text(&mut s, "one");
        assert_eq!(*s.model.nav().current(), Page::Albums);
        assert_eq!(s.model.top_bar_data().query, "one");
        assert_eq!(flyout(&mut s).unwrap(), ["track: One", "all"]);
        type_text(&mut s, "  ");
        assert_eq!(flyout(&mut s), None);
    }

    #[test]
    fn suggestions_are_grouped_artists_albums_tracks_and_capped() {
        let mut s = blues();
        type_text(&mut s, "blue");
        assert_eq!(
            flyout(&mut s).unwrap(),
            [
                "artist: Blue 1",
                "artist: Blue 2",
                "artist: Blue 3",
                "album: Blue Album 1",
                "album: Blue Album 2",
                "album: Blue Album 3",
                "track: Blue Track 1a",
                "track: Blue Track 1b",
                "track: Blue Track 2a",
                "track: Blue Track 2b",
                "all",
            ]
        );
    }

    #[test]
    fn suggestions_match_format_terms() {
        let mut s = setup_with(&["One"]);
        let mut deep = scanned_by(&s.dir, "Bea", "Deep", "Low", 1);
        deep.source = dsd(128);
        let one = crate::model::test_support::scanned(&s.dir, "First", "One", 1);
        rescan(&mut s, vec![one, deep]);
        type_text(&mut s, "dsd");
        assert_eq!(
            flyout(&mut s).unwrap(),
            ["album: Deep", "track: Low", "all"]
        );
    }

    #[test]
    fn suggestions_follow_a_library_change() {
        let mut s = setup_with(&["One"]);
        type_text(&mut s, "bea");
        assert_eq!(flyout(&mut s).unwrap(), ["all"]);
        let bea = scanned_by(&s.dir, "Bea", "Third", "Three", 1);
        rescan(&mut s, vec![bea]);
        assert_eq!(flyout(&mut s).unwrap(), ["artist: Bea", "all"]);
    }

    #[test]
    fn up_and_down_move_through_the_suggestions_and_off_either_end() {
        let mut s = setup_with(&["One"]);
        type_text(&mut s, "one");
        // Rows: the track, then "See all".
        assert_eq!(selected(&mut s), None);
        key(&mut s, Intent::Down);
        assert_eq!(selected(&mut s), Some(0));
        key(&mut s, Intent::Down);
        assert_eq!(selected(&mut s), Some(1));
        key(&mut s, Intent::Down);
        assert_eq!(selected(&mut s), None);
        key(&mut s, Intent::Up);
        assert_eq!(selected(&mut s), Some(1));
        key(&mut s, Intent::Up);
        key(&mut s, Intent::Up);
        assert_eq!(selected(&mut s), None);
    }

    #[test]
    fn enter_opens_the_selected_album_and_the_field_follows_the_page() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        type_text(&mut s, "first");
        key(&mut s, Intent::Down);
        key(&mut s, Intent::Enter);
        let album = s.model.library.albums(None)[0].id;
        assert_eq!(*s.model.nav().current(), Page::Album { album });
        assert_eq!(flyout(&mut s), None);
        assert_eq!(s.model.top_bar_data().query, "");
    }

    #[test]
    fn picking_an_artist_opens_its_page() {
        let mut s = setup_with(&["One"]);
        type_text(&mut s, "ada");
        s.act(AppAction::TopBar(TopBarAction::Suggestion(0)));
        let artist = s.model.library.albums(None)[0].artist_id;
        assert_eq!(*s.model.nav().current(), Page::Artist(artist));
    }

    #[test]
    fn picking_a_track_plays_its_album_from_it() {
        let mut s = setup_with(&["One", "Two"]);
        type_text(&mut s, "two");
        s.act(AppAction::TopBar(TopBarAction::Suggestion(0)));
        match s.last_sent() {
            Some(PlayerCommand::Play { items, start }) => {
                assert_eq!((items.len(), start), (2, 1));
            }
            other => panic!("expected Play, got {other:?}"),
        }
        assert_eq!(flyout(&mut s), None);
    }

    #[test]
    fn enter_with_nothing_selected_opens_the_results_page_on_all() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        type_text(&mut s, " one ");
        key(&mut s, Intent::Enter);
        assert_eq!(*s.model.nav().current(), Page::Search("one".into()));
        assert_eq!(flyout(&mut s), None);
        assert_eq!(s.model.top_bar_data().query, "one");
        let data = s.model.search_data().unwrap();
        assert_eq!(data.tab, SearchTab::All);
        // Back leaves the results, and the field empties with them.
        s.act(AppAction::Back);
        assert_eq!(*s.model.nav().current(), Page::Albums);
        assert_eq!(s.model.top_bar_data().query, "");
    }

    #[test]
    fn see_all_opens_the_results_page() {
        let mut s = setup_with(&["One"]);
        type_text(&mut s, "one");
        s.act(AppAction::TopBar(TopBarAction::Suggestion(1)));
        assert_eq!(*s.model.nav().current(), Page::Search("one".into()));
    }

    #[test]
    fn a_results_tab_is_kept_until_the_next_search() {
        let mut s = setup_with(&["One"]);
        type_text(&mut s, "one");
        key(&mut s, Intent::Enter);
        s.act(AppAction::Search(SearchAction::Tab(SearchTab::Albums)));
        assert_eq!(s.model.search_data().unwrap().tab, SearchTab::Albums);
        type_text(&mut s, "first");
        key(&mut s, Intent::Enter);
        assert_eq!(*s.model.nav().current(), Page::Search("first".into()));
        assert_eq!(s.model.search_data().unwrap().tab, SearchTab::All);
    }

    #[test]
    fn select_all_takes_the_tracks_only_on_a_tab_that_shows_them() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Search("one".into())));
        assert!(s.model.takes(&Intent::SelectAll, UiFacts::NONE));
        s.act(AppAction::Search(SearchAction::Tab(SearchTab::Albums)));
        assert!(!s.model.takes(&Intent::SelectAll, UiFacts::NONE));
        s.act(AppAction::Search(SearchAction::Tab(SearchTab::Tracks)));
        assert!(s.model.takes(&Intent::SelectAll, UiFacts::NONE));
    }

    #[test]
    fn esc_in_the_field_closes_the_flyout_then_clears_the_field_then_is_left_to_it() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        type_text(&mut s, "one");
        assert_eq!(key(&mut s, Intent::Esc), [Effect::FocusSearch]);
        assert_eq!(flyout(&mut s), None);
        assert_eq!(s.model.top_bar_data().query, "one");
        assert_eq!(key(&mut s, Intent::Esc), [Effect::FocusSearch]);
        assert_eq!(s.model.top_bar_data().query, "");
        assert_eq!(*s.model.nav().current(), Page::Albums);
        // The field lets go of the keyboard by itself; the page stays.
        assert!(!s.model.takes(&Intent::Esc, IN_SEARCH));
    }

    #[test]
    fn focusing_the_field_again_reopens_its_flyout() {
        let mut s = setup_with(&["One"]);
        type_text(&mut s, "one");
        s.act(AppAction::TopBar(TopBarAction::SuggestionsClosed));
        assert_eq!(flyout(&mut s), None);
        s.act(AppAction::TopBar(TopBarAction::SearchFocused));
        assert!(flyout(&mut s).is_some());
    }

    #[test]
    fn the_search_keys_are_taken_only_in_a_field_with_text() {
        let mut s = setup();
        for intent in [Intent::Up, Intent::Down, Intent::Enter] {
            assert!(!s.model.takes(&intent, UiFacts::NONE), "{intent:?}");
            assert!(!s.model.takes(&intent, IN_SEARCH), "{intent:?}");
        }
        type_text(&mut s, "x");
        for intent in [Intent::Up, Intent::Down, Intent::Enter, Intent::Esc] {
            assert!(s.model.takes(&intent, IN_SEARCH), "{intent:?}");
            // Another text field keeps them.
            let typing = UiFacts {
                typing: true,
                ..UiFacts::NONE
            };
            assert!(!s.model.takes(&intent, typing), "{intent:?}");
        }
    }
}
