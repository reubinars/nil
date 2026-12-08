//! The search page: matching artists, albums and tracks under the All, Tracks, Albums
//! and Artists tabs; on All each section is shown when it has hits.

use egui::vec2;
use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Response, Role, Sense, Ui, WidgetInfo};

use crate::art::ArtLoader;
use crate::backend::{AlbumId, ArtistId, Track};
use crate::fmt::{duration, short_format};
use crate::state::search::{SearchResults, SearchTab};
use crate::state::selection::{ListId, Selection};
use crate::state::size_class::SizeClass;
use crate::theme::{
    ALBUM_TILE_GAP, SEARCH_ALBUM_ROW_GAP, SEARCH_SECTION_ABOVE, SEARCH_SECTION_BELOW,
};
use crate::theme::{
    HOVER, LIST_ROW_RADIUS, NO_RESULTS_SIZE, SEARCH_ROW_MONO_SIZE, SEARCH_ROW_SECONDARY_SIZE,
    SEARCH_ROW_TITLE_SIZE, SECTION_TITLE_SIZE, SELECTED, TEXT, TEXT_2, TEXT_3, semibold,
};
use crate::theme::{ROW_COLUMN_GAP, ROW_INSET, RULE_WIDTH, SEARCH_ROW_LINE_GAP};
use crate::theme::{
    SEARCH_TAB_ABOVE, SEARCH_TAB_BELOW, SEARCH_TAB_COUNT_GAP, SEARCH_TAB_COUNT_SIZE,
    SEARCH_TAB_CURRENT, SEARCH_TAB_GAP, SEARCH_TAB_HEIGHT, SEARCH_TAB_LABEL_SIZE, SEARCH_TAB_LINE,
    SEARCH_TAB_LINE_RADIUS, SEARCH_TAB_PADDING, STROKE, paint_focus_ring,
};
use crate::views::albums::{TileAction, TileMenu, layout, tile_widget};
use crate::views::context_menu::{self, MenuAction, MenuPlace, MenuSpec, RowAction, RowWidget};
use crate::views::{artists, heading, truncated};

const ROW_HEIGHT: f32 = 48.0;
const FORMAT_W: f32 = 110.0;
const DURATION_W: f32 = 60.0;
/// The space above the no-results message is the page's height over this: a third.
const NO_RESULTS_PARTS: f32 = 3.0;

pub enum SearchAction {
    Artist(ArtistId),
    Album(AlbumId),
    /// An album tile's menu was used.
    AlbumMenu(AlbumId, MenuAction),
    /// A track row was clicked, activated or its menu used; rows index `tracks`.
    Row(RowAction),
    /// A results tab was chosen.
    Tab(SearchTab),
}

/// What the search page draws: the results, and what the rows' selection and menus need.
pub struct SearchData<'a> {
    pub results: &'a SearchResults,
    pub selection: &'a Selection,
    pub playlists: &'a [String],
    pub device_ready: bool,
    /// The results tab shown.
    pub tab: SearchTab,
    /// The window's size class.
    pub size_class: SizeClass,
}

pub fn show(ui: &mut Ui, rows: &SearchData, art: &mut ArtLoader) -> Option<SearchAction> {
    let r = rows.results;
    let mut action = None;
    if r.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() / NO_RESULTS_PARTS).max(0.0));
            ui.label(
                egui::RichText::new(format!("No results for “{}”", r.query))
                    .size(NO_RESULTS_SIZE)
                    .color(TEXT_2),
            );
        });
        return None;
    }
    egui::ScrollArea::vertical()
        .id_salt("search")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            heading(ui, &format!("“{}”", r.query), None);
            if let Some(tab) = tabs(ui, r, rows.tab) {
                action = Some(SearchAction::Tab(tab));
            }
            let tab = rows.tab;
            let all = tab == SearchTab::All;
            // A tab of one kind names its section, so the section has no title.
            let titled = |ui: &mut Ui, title: &str| {
                if all {
                    section(ui, title);
                }
            };
            if !all {
                ui.add_space(SEARCH_TAB_BELOW);
                if count(r, tab) == 0 {
                    ui.label(
                        egui::RichText::new(format!(
                            "No {} for “{}”",
                            tab.label().to_lowercase(),
                            r.query
                        ))
                        .color(TEXT_2),
                    );
                }
            }
            if !r.artists.is_empty() && (all || tab == SearchTab::Artists) {
                titled(ui, "Artists");
                if let Some(id) = artists::row(ui, &r.artists, art) {
                    action = Some(SearchAction::Artist(id));
                }
            }
            if !r.albums.is_empty() && (all || tab == SearchTab::Albums) {
                titled(ui, "Albums");
                let (cols, side) = layout(ui.available_width());
                for row in r.albums.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = ALBUM_TILE_GAP;
                        for album in row {
                            let menu = TileMenu {
                                playlists: rows.playlists,
                                device_ready: rows.device_ready,
                            };
                            match tile_widget(ui, album, art, side, menu) {
                                Some(TileAction::Open(id)) => {
                                    action = Some(SearchAction::Album(id))
                                }
                                Some(TileAction::Menu(id, a)) => {
                                    action = Some(SearchAction::AlbumMenu(id, a));
                                }
                                None => {}
                            }
                        }
                    });
                    ui.add_space(SEARCH_ALBUM_ROW_GAP);
                }
            }
            if !r.tracks.is_empty() && (all || tab == SearchTab::Tracks) {
                titled(ui, "Tracks");
                ui.spacing_mut().item_spacing.y = 0.0;
                let list = ListId::SearchTracks(r.query.clone());
                let shown: Vec<usize> = (0..r.tracks.len()).collect();
                for (i, (t, album)) in r.tracks.iter().enumerate() {
                    let selected = rows.selection.is_selected(&list, i);
                    let resp = track_row(ui, t, &album.artist, &album.title, selected);
                    let spec = MenuSpec {
                        place: MenuPlace::Track { search: true },
                        count: 0,
                        playlists: rows.playlists,
                        exclude: None,
                        device_ready: rows.device_ready,
                    };
                    let widget = RowWidget {
                        response: &resp,
                        title: &t.title,
                        more_right: resp.rect.right() - ROW_INSET - DURATION_W - FORMAT_W,
                    };
                    if let Some(a) =
                        context_menu::row(ui, widget, &list, &shown, i, rows.selection, spec)
                    {
                        action = Some(SearchAction::Row(a));
                    }
                }
            }
            ui.add_space(crate::views::bar::CLEARANCE);
        });
    action
}

/// How many results `tab` shows.
fn count(r: &SearchResults, tab: SearchTab) -> usize {
    match tab {
        SearchTab::All => r.artists.len() + r.albums.len() + r.tracks.len(),
        SearchTab::Tracks => r.tracks.len(),
        SearchTab::Albums => r.albums.len(),
        SearchTab::Artists => r.artists.len(),
    }
}

/// A tab's name for screen readers, apart from the title bar's Albums and Artists.
fn spoken(tab: SearchTab) -> &'static str {
    match tab {
        SearchTab::All => "All results",
        SearchTab::Tracks => "Track results",
        SearchTab::Albums => "Album results",
        SearchTab::Artists => "Artist results",
    }
}

/// The results tabs, each with its count, the current one underlined; returns the tab
/// clicked.
fn tabs(ui: &mut Ui, r: &SearchResults, current: SearchTab) -> Option<SearchTab> {
    ui.add_space(SEARCH_TAB_ABOVE);
    let (strip, list) = ui.allocate_exact_size(
        vec2(ui.available_width(), SEARCH_TAB_HEIGHT),
        Sense::hover(),
    );
    list.widget_info(|| WidgetInfo::labeled(Role::TabList, true, "Results"));
    let rule = Rect::from_min_max(
        Pos2::new(strip.left(), strip.bottom() - RULE_WIDTH),
        strip.max,
    );
    ui.painter().rect_filled(rule, 0.0, STROKE);
    let mut picked = None;
    let mut x = strip.left();
    for tab in SearchTab::ALL {
        let on = tab == current;
        let font = if on {
            FontId::new(SEARCH_TAB_LABEL_SIZE, semibold())
        } else {
            FontId::proportional(SEARCH_TAB_LABEL_SIZE)
        };
        let p = ui.painter();
        let label = p.layout_no_wrap(tab.label().to_owned(), font, TEXT);
        let n = count(r, tab).to_string();
        let num = p.layout_no_wrap(n, FontId::proportional(SEARCH_TAB_COUNT_SIZE), TEXT_3);
        let width = SEARCH_TAB_PADDING * 2.0 + label.size().x + SEARCH_TAB_COUNT_GAP + num.size().x;
        let rect = Rect::from_min_size(Pos2::new(x, strip.top()), vec2(width, strip.height()));
        x = rect.right() + SEARCH_TAB_GAP;
        let resp = ui.interact(
            rect,
            ui.scope_id().with(("search_tab", tab.label())),
            Sense::click(),
        );
        resp.widget_info(|| WidgetInfo::labeled(Role::Tab, true, spoken(tab)));
        // A tab is selected, not toggled, which is what `WidgetInfo::selected` gives.
        ui.ctx()
            .accesskit_node_builder(resp.id, |b| b.set_selected(on));
        if resp.clicked() && !on {
            picked = Some(tab);
        }
        let p = ui.painter();
        let color = if on || resp.hovered() { TEXT } else { TEXT_2 };
        let cy = rect.center().y;
        let lx = rect.left() + SEARCH_TAB_PADDING;
        p.galley(
            Pos2::new(lx, cy - label.size().y / 2.0),
            label.clone(),
            color,
        );
        let nx = lx + label.size().x + SEARCH_TAB_COUNT_GAP;
        p.galley(Pos2::new(nx, cy - num.size().y / 2.0), num, TEXT_3);
        if on {
            let line = Rect::from_min_max(
                Pos2::new(
                    rect.left() + SEARCH_TAB_PADDING,
                    rect.bottom() - SEARCH_TAB_LINE,
                ),
                Pos2::new(rect.right() - SEARCH_TAB_PADDING, rect.bottom()),
            );
            p.rect_filled(line, SEARCH_TAB_LINE_RADIUS, SEARCH_TAB_CURRENT);
        }
        if resp.has_focus() {
            paint_focus_ring(p, rect, LIST_ROW_RADIUS);
        }
    }
    picked
}

/// A section title, 22 px semibold.
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(SEARCH_SECTION_ABOVE);
    let galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        FontId::new(SECTION_TITLE_SIZE, semibold()),
        TEXT,
    );
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, title));
    ui.painter().galley(rect.min, galley, TEXT);
    ui.add_space(SEARCH_SECTION_BELOW);
}

/// Title over "artist · album", then format and length.
fn track_row(ui: &mut Ui, t: &Track, artist: &str, album: &str, selected: bool) -> Response {
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &t.title));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    if selected {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), SELECTED);
    } else if context_menu::row_hovered(ui, &resp) {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), HOVER);
    }
    let dur_right = rect.right() - ROW_INSET;
    let fmt_left = dur_right - DURATION_W - FORMAT_W;
    let x = rect.left() + ROW_INSET;
    let width = (fmt_left - x - ROW_COLUMN_GAP).max(0.0);
    let title = truncated(
        ui,
        &t.title,
        FontId::proportional(SEARCH_ROW_TITLE_SIZE),
        TEXT,
        width,
    );
    let sub = truncated(
        ui,
        &format!("{artist} · {album}"),
        FontId::proportional(SEARCH_ROW_SECONDARY_SIZE),
        TEXT_2,
        width,
    );
    let cy = rect.center().y;
    let p = ui.painter();
    p.galley(Pos2::new(x, cy - title.size().y), title, TEXT);
    p.galley(Pos2::new(x, cy + SEARCH_ROW_LINE_GAP), sub, TEXT_2);
    let mono = FontId::monospace(SEARCH_ROW_MONO_SIZE);
    p.text(
        Pos2::new(fmt_left, cy),
        Align2::LEFT_CENTER,
        short_format(&t.source),
        mono.clone(),
        TEXT_3,
    );
    p.text(
        Pos2::new(dur_right, cy),
        Align2::RIGHT_CENTER,
        duration(t.duration),
        mono,
        TEXT_2,
    );
    resp
}
