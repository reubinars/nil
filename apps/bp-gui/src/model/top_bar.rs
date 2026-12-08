//! The top bar: its Data from the history and the plugin panels, and what its
//! Back button, page icons, search field and Settings do.

use crate::state::nav::{Page, Tab};
use crate::views::top_bar::{TopBarAction, TopBarData};

use super::Model;

impl Model {
    /// The top bar's Data.
    pub fn top_bar_data(&self) -> TopBarData {
        TopBarData {
            tab: self.nav.tab(),
            plugins: self
                .panels
                .keys()
                .map(|id| (id.clone(), self.plugin_label(id)))
                .collect(),
            show_back: *self.nav.current() != Page::Home && self.nav.can_back(),
            settings_open: *self.nav.current() == Page::Settings,
            query: self.search_text(),
            size_class: self.size_class,
        }
    }

    /// Applies what the top bar reported.
    pub(super) fn top_bar_action(&mut self, action: TopBarAction) {
        match action {
            TopBarAction::Back => self.back(),
            TopBarAction::Tab(tab) => self.open(match tab {
                Tab::Home => Page::Home,
                Tab::Albums => Page::Albums,
                Tab::Artists => Page::Artists,
                Tab::Playlists => Page::Playlists,
                Tab::Plugin(id) => Page::Plugin(id),
            }),
            TopBarAction::QueryChanged(query) => self.search_typed(query),
            TopBarAction::SearchFocused => self.search_focused(),
            TopBarAction::SuggestionsClosed => self.close_suggestions(),
            TopBarAction::Suggestion(i) => self.pick_suggestion(i),
            TopBarAction::Settings => self.open(Page::Settings),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::AppAction;
    use crate::model::test_support::setup;
    use crate::plugins::panel::Panel;
    use crate::state::nav::{Page, Tab};
    use crate::views::top_bar::TopBarAction;

    #[test]
    fn the_top_bars_tabs_and_gear_open_their_pages() {
        let mut s = setup();
        s.act(AppAction::TopBar(TopBarAction::Tab(Tab::Playlists)));
        assert_eq!(*s.model.nav().current(), Page::Playlists);
        let data = s.model.top_bar_data();
        assert_eq!(data.tab, Some(Tab::Playlists));
        assert!(!data.settings_open);
        s.act(AppAction::TopBar(TopBarAction::Settings));
        assert!(s.model.top_bar_data().settings_open);
        s.act(AppAction::TopBar(TopBarAction::Back));
        assert_eq!(*s.model.nav().current(), Page::Playlists);
    }

    #[test]
    fn back_shows_only_off_home_with_a_page_to_go_back_to() {
        let mut s = setup();
        assert!(!s.model.top_bar_data().show_back);
        s.act(AppAction::TopBar(TopBarAction::Tab(Tab::Albums)));
        assert!(s.model.top_bar_data().show_back);
        s.act(AppAction::TopBar(TopBarAction::Tab(Tab::Home)));
        assert!(s.model.nav().can_back());
        assert!(!s.model.top_bar_data().show_back);
    }

    #[test]
    fn the_top_bar_has_a_tab_per_plugin_panel() {
        let mut s = setup();
        s.model.set_panel("dj".into(), Panel { elements: vec![] });
        assert_eq!(
            s.model.top_bar_data().plugins,
            [("dj".to_owned(), "dj".to_owned())]
        );
        s.act(AppAction::TopBar(TopBarAction::Tab(Tab::Plugin(
            "dj".into(),
        ))));
        assert_eq!(*s.model.nav().current(), Page::Plugin("dj".into()));
    }
}
