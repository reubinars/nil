//! The top bar: its Data from the history and the plugin panels, and what its
//! buttons, tabs and search field do.

use crate::state::nav::{Page, Tab};
use crate::views::top_bar::{TopBarAction, TopBarData};

use super::{Effect, Model};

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
            can_back: self.nav.can_back(),
            can_forward: self.nav.can_forward(),
            settings_open: *self.nav.current() == Page::Settings,
            query: match self.nav.current() {
                Page::Search(query) => query.clone(),
                _ => String::new(),
            },
        }
    }

    /// Applies what the top bar reported.
    pub(super) fn top_bar_action(&mut self, action: TopBarAction) {
        match action {
            TopBarAction::Back => self.back(),
            TopBarAction::Forward => self.forward(),
            TopBarAction::Tab(tab) => self.open(match tab {
                Tab::Home => Page::Home,
                Tab::Albums => Page::Albums,
                Tab::Artists => Page::Artists,
                Tab::Playlists => Page::Playlists,
                Tab::Plugin(id) => Page::Plugin(id),
            }),
            TopBarAction::QueryChanged(query) => {
                self.nav.search(query.trim(), self.facts.page_scroll);
                self.effects.push(Effect::RestoreScroll(self.nav.scroll()));
            }
            TopBarAction::Settings => self.open(Page::Settings),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::test_support::{setup, setup_with};
    use crate::model::{AppAction, Effect};
    use crate::plugins::panel::Panel;
    use crate::state::nav::{Page, Tab};
    use crate::views::top_bar::TopBarAction;

    #[test]
    fn a_query_typed_in_the_top_bar_opens_its_search_and_clearing_it_goes_back() {
        let mut s = setup_with(&["One"]);
        s.act(AppAction::Open(Page::Albums));
        let effects = s.act(AppAction::TopBar(TopBarAction::QueryChanged(
            " One ".into(),
        )));
        assert_eq!(*s.model.nav().current(), Page::Search("One".into()));
        assert_eq!(effects, [Effect::RestoreScroll(0.0)]);
        assert_eq!(s.model.top_bar_data().query, "One");
        s.act(AppAction::TopBar(TopBarAction::QueryChanged(String::new())));
        assert_eq!(*s.model.nav().current(), Page::Albums);
        assert_eq!(s.model.top_bar_data().query, "");
    }

    #[test]
    fn the_top_bars_tabs_and_gear_open_their_pages() {
        let mut s = setup();
        s.act(AppAction::TopBar(TopBarAction::Tab(Tab::Playlists)));
        assert_eq!(*s.model.nav().current(), Page::Playlists);
        let data = s.model.top_bar_data();
        assert_eq!(data.tab, Some(Tab::Playlists));
        assert!(data.can_back && !data.can_forward && !data.settings_open);
        s.act(AppAction::TopBar(TopBarAction::Settings));
        assert!(s.model.top_bar_data().settings_open);
        s.act(AppAction::TopBar(TopBarAction::Back));
        assert_eq!(*s.model.nav().current(), Page::Playlists);
        s.act(AppAction::TopBar(TopBarAction::Forward));
        assert_eq!(*s.model.nav().current(), Page::Settings);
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
