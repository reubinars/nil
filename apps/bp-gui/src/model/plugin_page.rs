//! A plugin's tab page: its Data from the plugin's panel, and what its track lists do.

use std::collections::HashMap;

use crate::plugins::panel::Panel;
use crate::state::nav::Page;
use crate::views::panel::PanelData;
use crate::views::track_list::{TrackListAction, TrackRow};

use super::Model;

impl Model {
    /// The plugin page's Data; `None` when the page shown is not a plugin's, or its
    /// plugin has no panel.
    pub fn plugin_page_data(&mut self) -> Option<PanelData<'_>> {
        let Page::Plugin(id) = self.nav.current() else {
            return None;
        };
        let id = id.clone();
        let paths = self
            .panels
            .get(&id)
            .map(Panel::track_paths)
            .unwrap_or_default();
        let mut albums = HashMap::new();
        for path in paths {
            if let Some(album) = self.album_of(&path) {
                albums.insert(path, album);
            }
        }
        Some(PanelData {
            title: self.plugin_label(&id),
            panel: self.panels.get(&id)?,
            playing: self
                .now_playing
                .current_item()
                .map(|item| item.path.as_path()),
            albums,
        })
    }

    /// Applies what a panel's track list reported about its `rows`.
    pub(super) fn panel_tracks(&mut self, action: TrackListAction, rows: Vec<TrackRow>) {
        match action {
            TrackListAction::PlayAll => {
                self.play_rows(&rows, 0);
            }
            TrackListAction::PlayFrom(i) => {
                self.play_rows(&rows, i);
            }
            TrackListAction::QueueAll => self.queue_rows(&rows),
            // Panel lists have no selection or menu.
            TrackListAction::Row(_) => {}
            TrackListAction::SaveAs => self.ask_save("Save as playlist", Some(rows)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::backend::PlayerCommand;
    use crate::model::test_support::{Setup, music_file, setup, setup_with};
    use crate::model::{AppAction, DialogData};
    use crate::plugins::panel::Panel;
    use crate::state::nav::Page;
    use crate::views::track_list::{TrackListAction, TrackRow};

    /// Panel list rows for the library tracks titled `titles`.
    fn panel_rows(s: &Setup, titles: &[&str]) -> Vec<TrackRow> {
        titles
            .iter()
            .map(|t| TrackRow {
                path: music_file(&s.dir, t),
                title: (*t).to_owned(),
                artist: "Ada".into(),
                duration_s: Some(60.0),
                missing: false,
            })
            .collect()
    }

    #[test]
    fn the_plugin_page_shows_its_panel_under_the_plugins_label() {
        let mut s = setup();
        let panel = Panel { elements: vec![] };
        s.model.set_panel("dj".into(), panel.clone());
        assert!(s.model.plugin_page_data().is_none());
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        let data = s.model.plugin_page_data().expect("the plugin page is open");
        assert_eq!(data.title, "dj");
        assert_eq!(*data.panel, panel);
        assert!(data.playing.is_none());
    }

    #[test]
    fn panel_track_lists_play_queue_and_save_their_rows() {
        let mut s = setup_with(&["One", "Two"]);
        let rows = panel_rows(&s, &["One", "Two"]);
        s.act(AppAction::PanelTracks(
            TrackListAction::PlayFrom(1),
            rows.clone(),
        ));
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("no Play sent");
        };
        assert_eq!((items.len(), start), (2, 1));
        s.act(AppAction::PanelTracks(
            TrackListAction::QueueAll,
            rows.clone(),
        ));
        assert!(matches!(s.last_sent(), Some(PlayerCommand::Append { items }) if items.len() == 2));
        s.act(AppAction::PanelTracks(TrackListAction::SaveAs, rows));
        assert!(matches!(
            s.model.dialog_data(),
            Some(DialogData::Name(ask)) if ask.title == "Save as playlist"
        ));
    }
}
