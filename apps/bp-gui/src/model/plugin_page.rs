//! A plugin's tab page: its Data from the plugin's panel, and what its track lists do.

use std::collections::HashMap;

use std::time::Duration;

use crate::fmt::minutes;
use crate::plugins::panel::{Element, Panel, PanelTrack};
use crate::state::nav::Page;
use crate::state::size_class::SizeClass;
use crate::views::count;
use crate::views::panel::{PanelData, PanelLayout, PromptLayout, TracksBlock};
use crate::views::track_list::{TrackListAction, TrackRow};

use super::Model;

/// The most covers a tracks block's mosaic shows.
const MOSAIC_COVERS: usize = 4;

impl Model {
    /// The plugin page's Data; `None` when the page shown is not a plugin's, or its
    /// plugin has no panel.
    pub fn plugin_page_data(&mut self) -> Option<PanelData<'_>> {
        let Page::Plugin(id) = self.nav.current() else {
            return None;
        };
        let id = id.clone();
        let arrived = self.result_arrived.as_ref() == Some(&id);
        let scroll_to_result = arrived && self.size_class == SizeClass::Medium;
        let blocks = self
            .panels
            .get(&id)
            .map(|p| tracks_of(&p.elements))
            .unwrap_or_default()
            .into_iter()
            .map(|(items, label)| self.tracks_block(&items, label.as_deref()))
            .collect();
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
        let panel = self.panels.get(&id)?;
        let layout = layout(panel);
        let busy = matches!(layout, PanelLayout::Prompt(_)) && has_progress(&panel.elements);
        Some(PanelData {
            size_class: self.size_class,
            title: self.plugin_label(&id),
            panel,
            layout,
            busy,
            blocks,
            scroll_to_result,
            playing: self
                .now_playing
                .current_item()
                .map(|item| item.path.as_path()),
            albums,
        })
    }

    /// A tracks element's block: its name (its label up to the first " · "), "3 tracks
    /// · 15 min" and the albums of its cover mosaic: up to four, no repeats. A track's
    /// length is the library's, else the plugin's.
    fn tracks_block(&mut self, items: &[PanelTrack], label: Option<&str>) -> TracksBlock {
        let name = label
            .and_then(|l| l.split(" · ").next())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or("Tracks")
            .to_owned();
        let catalog = self.catalog();
        let mut covers = Vec::new();
        let mut secs = 0.0;
        for t in items {
            let known = catalog.get(&t.path);
            secs += known
                .and_then(|k| k.duration_s)
                .or(t.duration_s)
                .unwrap_or(0.0);
            if let Some(k) = known
                && covers.len() < MOSAIC_COVERS
                && !covers.contains(&k.album_id)
            {
                covers.push(k.album_id);
            }
        }
        let mut meta = count(items.len(), "track", "tracks");
        if secs >= 1.0 {
            meta.push_str(&format!(" · {}", minutes(Duration::from_secs_f64(secs))));
        }
        TracksBlock { name, meta, covers }
    }

    /// Applies what a panel's track list, named `name`, reported about its `rows`.
    /// Saving offers the list's name.
    pub(super) fn panel_tracks(
        &mut self,
        action: TrackListAction,
        rows: Vec<TrackRow>,
        name: &str,
    ) {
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
            TrackListAction::SaveAs => self.ask_save("Save as playlist", name, Some(rows)),
        }
    }
}

/// The layout a panel gets: prompt first when its first interactive element (input,
/// button or toggle, rows included) is an input of the panel's own, else a stack.
fn layout(panel: &Panel) -> PanelLayout<'_> {
    let Some(input @ Element::Input { .. }) = first_interactive(&panel.elements) else {
        return PanelLayout::Stack;
    };
    if !panel.elements.iter().any(|e| std::ptr::eq(e, input)) {
        return PanelLayout::Stack;
    }
    let mut p = PromptLayout {
        headings: Vec::new(),
        input,
        pills: Vec::new(),
        status: Vec::new(),
        results: Vec::new(),
        rest: Vec::new(),
    };
    for e in &panel.elements {
        match e {
            _ if std::ptr::eq(e, input) => {}
            Element::Heading { .. } => p.headings.push(e),
            Element::Button { .. } | Element::Toggle { .. } => p.pills.push(e),
            Element::Text { .. } | Element::Progress { .. } => p.status.push(e),
            Element::Tracks { .. } => p.results.push(e),
            Element::Row { children } if !children.is_empty() && children.iter().all(is_pill) => {
                p.pills.extend(children);
            }
            _ => p.rest.push(e),
        }
    }
    PanelLayout::Prompt(p)
}

fn is_pill(e: &Element) -> bool {
    matches!(e, Element::Button { .. } | Element::Toggle { .. })
}

fn first_interactive(elements: &[Element]) -> Option<&Element> {
    elements.iter().find_map(|e| match e {
        Element::Input { .. } | Element::Button { .. } | Element::Toggle { .. } => Some(e),
        Element::Row { children } => first_interactive(children),
        _ => None,
    })
}

/// Every tracks element's items and label, rows included, in order: as the view draws
/// them.
fn tracks_of(elements: &[Element]) -> Vec<(Vec<PanelTrack>, Option<String>)> {
    let mut out = Vec::new();
    for e in elements {
        match e {
            Element::Tracks { items, label } => out.push((items.clone(), label.clone())),
            Element::Row { children } => out.extend(tracks_of(children)),
            _ => {}
        }
    }
    out
}

/// Whether `new` brings a result `old` did not have: its first tracks element lists
/// tracks, and other ones.
pub(super) fn new_result(old: Option<&Panel>, new: &Panel) -> bool {
    let first = |p: &Panel| {
        tracks_of(&p.elements)
            .into_iter()
            .next()
            .map(|(items, _)| items.into_iter().map(|t| t.path).collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let now = first(new);
    !now.is_empty() && old.is_none_or(|o| first(o) != now)
}

fn has_progress(elements: &[Element]) -> bool {
    elements.iter().any(|e| match e {
        Element::Progress { .. } => true,
        Element::Row { children } => has_progress(children),
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use crate::backend::LibrarySource;
    use crate::backend::PlayerCommand;
    use crate::backend::index::ScannedTrack;
    use crate::model::test_support::{Setup, music_file, rescan, scanned_by, setup, setup_with};
    use crate::model::{AppAction, DialogData};
    use crate::plugins::panel::{Element, Panel};
    use crate::state::nav::Page;
    use crate::views::panel::{PanelLayout, TracksBlock};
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

    /// nil-dj 0.3.0's real panel in state `name`, from `tests/fixtures/nil-dj`.
    fn nil_dj(name: &str) -> Panel {
        let path = format!(
            "{}/tests/fixtures/nil-dj/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        crate::plugins::panel::parse(&json).unwrap()
    }

    /// Each element as "kind id-or-text", to compare assignments by.
    fn kinds(elements: &[&Element]) -> Vec<String> {
        elements
            .iter()
            .map(|e| match e {
                Element::Heading { text, .. } => format!("heading {text}"),
                Element::Text { text, .. } => format!("text {text}"),
                Element::Input { id, .. } => format!("input {id}"),
                Element::Button { id, .. } => format!("button {id}"),
                Element::Toggle { id, .. } => format!("toggle {id}"),
                Element::Progress { label, .. } => format!("progress {label}"),
                Element::Tracks { items, .. } => format!("tracks {}", items.len()),
                Element::Row { children } => format!("row {}", children.len()),
                Element::Unsupported { kind } => format!("unsupported {kind}"),
            })
            .collect()
    }

    /// The layout the dj page gets with nil-dj's panel `name`, as kinds per place:
    /// (headings, input, pills, status, results, rest), and whether it is busy.
    fn prompt_of(name: &str) -> ([Vec<String>; 6], bool) {
        let mut s = setup();
        s.model.set_panel("dj".into(), nil_dj(name));
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        let data = s.model.plugin_page_data().expect("the plugin page is open");
        let PanelLayout::Prompt(p) = &data.layout else {
            panic!("{name}: not prompt first");
        };
        (
            [
                kinds(&p.headings),
                kinds(&[p.input]),
                kinds(&p.pills),
                kinds(&p.status),
                kinds(&p.results),
                kinds(&p.rest),
            ],
            data.busy,
        )
    }

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_result_puts_the_prompt_first_and_its_tracks_below() {
        let ([headings, input, pills, status, results, rest], busy) = prompt_of("ready");
        assert!(headings.is_empty());
        assert_eq!(input, v(&["input prompt"]));
        assert_eq!(pills, v(&["button more", "toggle radio"]));
        assert!(status.is_empty());
        assert_eq!(results, v(&["tracks 3"]));
        assert!(rest.is_empty());
        assert!(!busy);
    }

    #[test]
    fn an_empty_dj_page_is_the_prompt_and_its_pills() {
        let ([_, input, pills, status, results, rest], busy) = prompt_of("empty");
        assert_eq!(input, v(&["input prompt"]));
        assert_eq!(pills, v(&["button more", "toggle radio"]));
        assert!(status.is_empty() && results.is_empty() && rest.is_empty());
        assert!(!busy);
    }

    #[test]
    fn while_the_model_loads_its_progress_is_under_the_pills_and_the_page_is_busy() {
        let ([_, input, pills, status, ..], busy) = prompt_of("model-loading");
        assert_eq!(input, v(&["input prompt"]));
        assert_eq!(pills, v(&["button more", "toggle radio"]));
        assert_eq!(status, v(&["progress Loading the sound model…"]));
        assert!(busy);
    }

    #[test]
    fn not_indexed_shows_where_to_index_under_the_pills() {
        let ([_, input, _, status, results, _], busy) = prompt_of("not-indexed");
        assert_eq!(input, v(&["input prompt"]));
        assert_eq!(
            status,
            v(&["text Index your library first: Settings → Plugins → DJ."])
        );
        assert!(results.is_empty());
        // Only a progress says the plugin is busy; a sentence is not a signal.
        assert!(!busy);
    }

    #[test]
    fn no_matches_is_said_under_the_pills_with_no_tracks_block() {
        let ([_, _, _, status, results, _], busy) = prompt_of("no-matches");
        assert_eq!(status, v(&["text No matching tracks."]));
        assert!(results.is_empty());
        assert!(!busy);
    }

    #[test]
    fn a_panel_with_no_input_is_a_stack() {
        let mut s = setup();
        s.model.set_panel("dj".into(), nil_dj("settings"));
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        let data = s.model.plugin_page_data().unwrap();
        assert!(matches!(data.layout, PanelLayout::Stack));
        assert!(!data.busy);
    }

    /// A model whose library holds Kind of Blue's "Blue in Green" and "Flamenco
    /// Sketches" at the paths nil-dj's result lists (a minute each), but not Kid A.
    fn with_kind_of_blue() -> Setup {
        let mut s = setup();
        let tracks = ["Blue in Green", "Flamenco Sketches"]
            .iter()
            .zip(1..)
            .map(|(t, n)| ScannedTrack {
                path: format!("/music/Miles Davis/Kind of Blue/{t}.flac").into(),
                ..scanned_by(&s.dir, "Miles Davis", "Kind of Blue", t, n)
            })
            .collect();
        rescan(&mut s, tracks);
        s
    }

    #[test]
    fn a_tracks_block_is_named_from_its_label_and_counted_and_covered_by_nil() {
        let mut s = with_kind_of_blue();
        let kind_of_blue = s.library.albums(None)[0].id;
        s.model.set_panel("dj".into(), nil_dj("ready"));
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        let data = s.model.plugin_page_data().unwrap();
        assert_eq!(
            data.blocks,
            [TracksBlock {
                name: "rainy evening, slow piano".into(),
                // Two library minutes and Kid A's five from the panel.
                meta: "3 tracks · 7 min".into(),
                covers: vec![kind_of_blue],
            }]
        );
    }

    #[test]
    fn at_medium_a_new_result_scrolls_into_view_once() {
        let mut s = setup();
        s.model.set_window_width(700.0);
        s.model.set_panel("dj".into(), nil_dj("empty"));
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        assert!(!s.model.plugin_page_data().unwrap().scroll_to_result);
        s.model.set_panel("dj".into(), nil_dj("ready"));
        assert!(s.model.plugin_page_data().unwrap().scroll_to_result);
        s.model.end_frame();
        assert!(!s.model.plugin_page_data().unwrap().scroll_to_result);
        // The same result sent again (radio turned on) is not new.
        s.model.set_panel("dj".into(), nil_dj("ready-radio"));
        assert!(!s.model.plugin_page_data().unwrap().scroll_to_result);
    }

    #[test]
    fn at_expanded_or_on_another_page_a_result_does_not_scroll() {
        let mut s = setup();
        s.model.set_window_width(1280.0);
        s.model.set_panel("dj".into(), nil_dj("empty"));
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        s.model.set_panel("dj".into(), nil_dj("ready"));
        assert!(!s.model.plugin_page_data().unwrap().scroll_to_result);
        s.model.end_frame();
        s.model.set_window_width(700.0);
        assert!(!s.model.plugin_page_data().unwrap().scroll_to_result);

        let mut s = setup();
        s.model.set_window_width(700.0);
        s.model.set_panel("dj".into(), nil_dj("empty"));
        s.model.set_panel("dj".into(), nil_dj("ready"));
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        assert!(!s.model.plugin_page_data().unwrap().scroll_to_result);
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
            "Mix".into(),
        ));
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("no Play sent");
        };
        assert_eq!((items.len(), start), (2, 1));
        s.act(AppAction::PanelTracks(
            TrackListAction::QueueAll,
            rows.clone(),
            "Mix".into(),
        ));
        assert!(matches!(s.last_sent(), Some(PlayerCommand::Append { items }) if items.len() == 2));
        s.act(AppAction::PanelTracks(
            TrackListAction::SaveAs,
            rows,
            "Mix".into(),
        ));
        assert!(matches!(
            s.model.dialog_data(),
            Some(DialogData::Name(ask)) if ask.title == "Save as playlist" && ask.name == "Mix"
        ));
    }
}
