//! The album page: the cover with the album's title, artist, facts, Play and Shuffle
//! beside the tracks at Expanded and above them at Medium, then More by the artist.
//! The whole page scrolls; at Expanded the cover and its info stay in view while the
//! tracks scroll past.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::{Album, ArtistId, DeviceCaps, Track};
use crate::fmt::{duration, minutes, short_format};
use crate::state::selection::{ListId, Selection};
use crate::state::size_class::SizeClass;
use crate::state::support::track_support;
use crate::theme::{
    ALBUM_ACTION_SPACING, ALBUM_ACTIONS_GAP, ALBUM_BUTTON_HEIGHT, ALBUM_BUTTON_ICON,
    ALBUM_BUTTON_ICON_GAP, ALBUM_BUTTON_PAD_LEFT, ALBUM_BUTTON_PAD_RIGHT, ALBUM_BUTTON_RADIUS,
    ALBUM_BUTTON_SIZE, ALBUM_BY, ALBUM_BY_GAP, ALBUM_BY_HOVER, ALBUM_BY_SIZE, ALBUM_COVER_OUTLINE,
    ALBUM_COVER_RADIUS, ALBUM_COVER_SHADOW, ALBUM_FORMAT_SIZE, ALBUM_MEDIUM_COVER_GAP,
    ALBUM_MEDIUM_TRACKS_GAP, ALBUM_META, ALBUM_META_GAP, ALBUM_META_LINE_GAP, ALBUM_META_SIZE,
    ALBUM_META_SPACING, ALBUM_MORE_GAP, ALBUM_MORE_HEADING_GAP, ALBUM_PLAY_FILL, ALBUM_PLAY_HOVER,
    ALBUM_PLAY_PRESSED, ALBUM_PLAY_TEXT, ALBUM_ROW_HEIGHT, ALBUM_ROW_NUMBER_WIDTH,
    ALBUM_ROW_PAD_LEFT, ALBUM_ROW_PAD_RIGHT, ALBUM_SHUFFLE_HOVER, ALBUM_SHUFFLE_OUTLINE,
    ALBUM_SHUFFLE_PRESSED, ALBUM_SHUFFLE_TEXT, ALBUM_STICKY_TOP, ALBUM_TITLE_GAP,
    ALBUM_TRACKS_MAX_WIDTH, PLAYING_BAR, PLAYING_BAR_GAP, PLAYING_BAR_PERIODS, PLAYING_BAR_RADIUS,
    PLAYING_BAR_WIDTH, album_columns_gap, album_cover_side, album_medium_cover_side,
    album_page_top, playing_bar_scale,
};
use crate::theme::{
    ALBUM_DISC_GAP, ALBUM_DISC_LABEL_GAP, ALBUM_FIRST_DISC_GAP, FORMAT_CHIP_PADDING,
    ROW_COLUMN_GAP, motion_off, paint_focus_ring,
};
use crate::theme::{
    ART_RADIUS, FORMAT_CHIP_OUTLINE, HOVER, LIST_ROW_RADIUS, SECTION_TITLE_SIZE, SELECTED,
    TAG_RADIUS, TEXT, TEXT_2, TEXT_3, TRACK_ROW_MONO_SIZE, TRACK_ROW_TITLE_SIZE, bold, semibold,
    title_size,
};
use crate::theme::{BORDER_WIDTH, TEXT_LINE_WIDTH};
use crate::views::albums::{GridSizes, TileAction, TileMenu, layout_with, tile_widget};
use crate::views::context_menu::{self, MenuPlace, MenuSpec, RowAction, RowWidget};
use crate::views::cover_flight::{self, Landing};
use crate::views::icons::{self, Icon};
use crate::views::{paint_art_rounded, shown_text, text_at, truncated};

/// The warning icon, from its centre: the triangle's corners, the exclamation mark's
/// bar and the dot under it.
const WARNING_TRIANGLE: [Vec2; 3] = [vec2(0.0, -6.0), vec2(6.5, 5.0), vec2(-6.5, 5.0)];
const WARNING_STROKE: f32 = 1.2;
const WARNING_BAR: [Vec2; 2] = [vec2(0.0, -2.5), vec2(0.0, 1.0)];
const WARNING_DOT: Vec2 = vec2(0.0, 3.0);
/// The dot under the exclamation mark in the warning icon.
const MARK_DOT_RADIUS: f32 = 0.8;
/// The warning icon's centre, from where a title would start.
const WARNING_X: f32 = 6.0;
const ICON_W: f32 = 18.0;
const FORMAT_W: f32 = 110.0;
pub(crate) const DURATION_W: f32 = 60.0;
/// The title's lines at most, before it is cut with an ellipsis.
const TITLE_ROWS: usize = 3;
/// The playing row's bars at their tallest.
const BARS_HEIGHT: f32 = 14.0;
/// How often the bars are redrawn while they move.
const BARS_FRAME: Duration = Duration::from_millis(16);

pub struct PageData<'a> {
    pub album: &'a Album,
    /// Disc, then track order.
    pub tracks: &'a [Track],
    /// Rows are track indices into `tracks`.
    pub selection: &'a Selection,
    /// Scroll this track index into view (once, on arriving from search).
    pub reveal: Option<usize>,
    /// Playlist names for the menu's "Add to playlist".
    pub playlists: &'a [String],
    /// An output device is selected and present.
    pub device_ready: bool,
    /// The track now playing.
    pub playing: Option<&'a Path>,
    /// Playback is paused or stopped: the playing row's bars stand still.
    pub paused: bool,
    /// The selected device's name and capabilities; with none, no track is marked
    /// unsupported.
    pub device: Option<(&'a str, &'a DeviceCaps)>,
    pub track_errors: &'a HashMap<PathBuf, String>,
    /// The artist's other albums, for More by.
    pub more: &'a [Album],
    /// The window's size class.
    pub size_class: SizeClass,
}

pub enum PageAction {
    /// A track row was clicked, activated or its menu used; rows are track indices.
    Row(RowAction),
    /// Play the album from this track index.
    Play(usize),
    /// Play the album's tracks once each in a random order.
    Shuffle,
    OpenArtist(ArtistId),
    /// A tile in More by reported this.
    Tile(TileAction),
}

pub fn show(ui: &mut Ui, data: &PageData, art: &mut ArtLoader) -> Option<PageAction> {
    let mut action = None;
    egui::ScrollArea::vertical()
        .id_salt("album_page")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let reported = cover_and_rows(
                ui,
                data.size_class,
                art,
                |ui, art, side| {
                    cover(ui, data, art, side);
                },
                |ui, width| info(ui, data, width),
                |ui, _| tracklist(ui, data),
            );
            action = action.take().or(reported);
            if let Some(a) = more_by(ui, data, art) {
                action = Some(a);
            }
            ui.add_space(crate::views::bar::CLEARANCE);
        });
    action
}

/// The top of a page laid out like an album's, inside its scroll area: the cover
/// (`cover` draws it at the side it is given) with the info under it, beside the rows at
/// Expanded, and with the info beside it, above the rows at Medium. Returns what the
/// rows reported, else what the info did.
pub(crate) fn cover_and_rows<T>(
    ui: &mut Ui,
    size_class: SizeClass,
    art: &mut ArtLoader,
    cover: impl FnOnce(&mut Ui, &mut ArtLoader, f32),
    info: impl FnOnce(&mut Ui, f32) -> Option<T>,
    rows: impl FnOnce(&mut Ui, &mut ArtLoader) -> Option<T>,
) -> Option<T> {
    let width = ui.available_width();
    ui.add_space(album_page_top(width));
    match size_class {
        SizeClass::Expanded => expanded(ui, art, width, cover, info, rows),
        SizeClass::Medium => medium(ui, art, width, cover, info, rows),
    }
}

/// The cover and its info at the left, staying in view while the rows beside them
/// scroll, until the rows' end comes up.
fn expanded<T>(
    ui: &mut Ui,
    art: &mut ArtLoader,
    width: f32,
    cover: impl FnOnce(&mut Ui, &mut ArtLoader, f32),
    info: impl FnOnce(&mut Ui, f32) -> Option<T>,
    rows: impl FnOnce(&mut Ui, &mut ArtLoader) -> Option<T>,
) -> Option<T> {
    let side = album_cover_side(width);
    let gap = album_columns_gap(width);
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    // Last frame's heights: the aside stops where the taller column ends.
    let id = ui.scope_id().with("album_columns");
    let (aside_h, tracks_h): (f32, f32) = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let sticky = top.max(ui.clip_rect().top() + ALBUM_STICKY_TOP);
    let y = sticky.min(top + (tracks_h - aside_h).max(0.0));
    let aside = Rect::from_min_size(pos2(left, y), vec2(side, f32::INFINITY));
    let mut aside_ui = ui.new_child(UiBuilder::new().max_rect(aside));
    cover(&mut aside_ui, art, side);
    aside_ui.add_space(ALBUM_TITLE_GAP);
    let mut action = info(&mut aside_ui, side);
    let aside_h = aside_ui.min_rect().height();
    let tracks_w = (width - side - gap).clamp(0.0, ALBUM_TRACKS_MAX_WIDTH);
    let column = Rect::from_min_size(pos2(left + side + gap, top), vec2(tracks_w, f32::INFINITY));
    let mut tracks_ui = ui.new_child(UiBuilder::new().max_rect(column));
    if let Some(a) = rows(&mut tracks_ui, art) {
        action = Some(a);
    }
    let tracks_h = tracks_ui.min_rect().height();
    ui.data_mut(|d| d.insert_temp(id, (aside_h, tracks_h)));
    let used = Rect::from_min_size(pos2(left, top), vec2(width, aside_h.max(tracks_h)));
    ui.advance_cursor_after_rect(used);
    action
}

/// The cover with its info beside it, its foot level with the cover's, over the rows.
fn medium<T>(
    ui: &mut Ui,
    art: &mut ArtLoader,
    width: f32,
    cover: impl FnOnce(&mut Ui, &mut ArtLoader, f32),
    info: impl FnOnce(&mut Ui, f32) -> Option<T>,
    rows: impl FnOnce(&mut Ui, &mut ArtLoader) -> Option<T>,
) -> Option<T> {
    let side = album_medium_cover_side(width);
    let mut action = None;
    let id = ui.scope_id().with("album_info");
    let info_h: f32 = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    ui.horizontal_top(|ui| {
        cover(ui, art, side);
        ui.add_space(ALBUM_MEDIUM_COVER_GAP);
        let info_w = ui.available_width();
        ui.vertical(|ui| {
            ui.set_width(info_w);
            ui.add_space((side - info_h).max(0.0));
            let top = ui.cursor().top();
            action = info(ui, info_w);
            let h = ui.cursor().top() - top;
            ui.data_mut(|d| d.insert_temp(id, h));
        });
    });
    ui.add_space(ALBUM_MEDIUM_TRACKS_GAP);
    if let Some(a) = rows(ui, art) {
        action = Some(a);
    }
    action
}

/// The album's cover, `side` points square, with its shadow and outline; on the
/// page's first frames after a tile opened it, it flies there from the tile.
fn cover(ui: &mut Ui, data: &PageData, art: &mut ArtLoader, side: f32) -> Rect {
    let album = data.album;
    let label = || WidgetInfo::labeled(Role::Image, true, format!("Cover of {}", album.title));
    let (slot, resp) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let state = art.texture(ui.ctx(), album.id, ArtKind::Page);
    if let Some((at, _)) = cover_flight::flying(ui.ctx(), Landing::AlbumPage, album.id, slot) {
        // The slot stays empty until the cover lands; the cover is drawn over the page.
        let flyer = ui.interact(at, ui.scope_id().with("cover_flyer"), Sense::hover());
        flyer.widget_info(label);
        let layer = egui::LayerId::new(egui::Order::Foreground, flyer.id);
        paint_cover(&ui.ctx().layer_painter(layer), at, &state, &album.title);
    } else {
        resp.widget_info(label);
        if ui.is_rect_visible(slot) {
            paint_cover(ui.painter(), slot, &state, &album.title);
        }
    }
    slot
}

fn paint_cover(p: &egui::Painter, rect: Rect, state: &ArtState, title: &str) {
    p.add(ALBUM_COVER_SHADOW.as_shape(rect, CornerRadius::same(ALBUM_COVER_RADIUS)));
    paint_art_rounded(p, rect, state, title, ART_RADIUS);
    p.rect_stroke(
        rect,
        CornerRadius::same(ALBUM_COVER_RADIUS),
        Stroke::new(BORDER_WIDTH, ALBUM_COVER_OUTLINE),
        StrokeKind::Outside,
    );
}

/// The title, the artist, the facts and format, then Play and Shuffle, `width` wide.
fn info(ui: &mut Ui, data: &PageData, width: f32) -> Option<PageAction> {
    let album = data.album;
    let mut action = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    title(ui, &album.title, width);
    ui.add_space(ALBUM_BY_GAP);
    if link(ui, &album.artist, width).clicked() {
        action = Some(PageAction::OpenArtist(album.artist_id));
    }
    ui.add_space(ALBUM_META_GAP);
    facts(ui, data);
    ui.add_space(ALBUM_META_LINE_GAP);
    format_chip(ui, &album.format_summary);
    ui.add_space(ALBUM_ACTIONS_GAP);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ALBUM_ACTION_SPACING;
        if button(ui, Icon::Play, "Play", "Play album", true).clicked() {
            action = Some(PageAction::Play(0));
        }
        if button(ui, Icon::Shuffle, "Shuffle", "Shuffle", false).clicked() {
            action = Some(PageAction::Shuffle);
        }
    });
    action
}

/// A page's title in bold, wrapped to `width` and cut after a few lines.
pub(crate) fn title(ui: &mut Ui, text: &str, width: f32) {
    let font = FontId::new(title_size(ui.ctx().content_rect().width()), bold());
    let mut job = LayoutJob::simple(text.to_owned(), font, TEXT, width);
    job.wrap = TextWrapping {
        max_width: width,
        max_rows: TITLE_ROWS,
        break_anywhere: false,
        overflow_character: Some('…'),
    };
    let galley = ui.painter().layout_job(job);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    let shown = shown_text(&galley);
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &shown));
    ui.painter().galley(rect.min, galley, TEXT);
}

/// The artist's name, lighter under the pointer, opening the artist.
fn link(ui: &mut Ui, text: &str, width: f32) -> Response {
    let font = FontId::proportional(ALBUM_BY_SIZE);
    let galley = truncated(ui, text, font, ALBUM_BY, width);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, text));
    let color = if resp.hovered() || resp.has_focus() {
        ALBUM_BY_HOVER
    } else {
        ALBUM_BY
    };
    ui.painter()
        .galley_with_override_text_color(rect.min, galley, color);
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), rect, TAG_RADIUS);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// "1959 · 5 tracks · 25 min".
fn facts(ui: &mut Ui, data: &PageData) {
    let album = data.album;
    let font = FontId::proportional(ALBUM_META_SIZE);
    let text = |ui: &mut Ui, s: &str| {
        ui.label(egui::RichText::new(s).font(font.clone()).color(ALBUM_META));
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ALBUM_META_SPACING;
        if let Some(y) = album.year {
            text(ui, &y.to_string());
            text(ui, "·");
        }
        text(
            ui,
            &crate::views::count(data.tracks.len(), "track", "tracks"),
        );
        text(ui, "·");
        text(ui, &minutes(album.duration));
    });
}

/// The album's format in an outlined chip.
fn format_chip(ui: &mut Ui, format: &str) {
    let chip = ui.painter().layout_no_wrap(
        format.to_owned(),
        FontId::monospace(ALBUM_FORMAT_SIZE),
        ALBUM_META,
    );
    let size = chip.size() + 2.0 * FORMAT_CHIP_PADDING;
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(TAG_RADIUS),
        Stroke::new(BORDER_WIDTH, FORMAT_CHIP_OUTLINE),
        StrokeKind::Inside,
    );
    text_at(
        &mut ui.new_child(UiBuilder::new().max_rect(rect)),
        rect.min + FORMAT_CHIP_PADDING,
        chip,
    );
}

/// Play (white) or Shuffle (outlined): an icon and a word, exposed as `label`.
pub(crate) fn button(ui: &mut Ui, icon: Icon, word: &str, label: &str, primary: bool) -> Response {
    button_with(ui, Some(icon), word, label, primary)
}

/// As [`button`], with no icon when `icon` is `None`: the word is then centred.
pub(crate) fn button_with(
    ui: &mut Ui,
    icon: Option<Icon>,
    word: &str,
    label: &str,
    primary: bool,
) -> Response {
    let text_color = if primary {
        ALBUM_PLAY_TEXT
    } else {
        ALBUM_SHUFFLE_TEXT
    };
    let galley = ui.painter().layout_no_wrap(
        word.to_owned(),
        FontId::new(ALBUM_BUTTON_SIZE, semibold()),
        text_color,
    );
    // With no icon the word sits evenly between the right-hand padding on both sides.
    let (lead, icon_w) = match icon {
        Some(_) => (
            ALBUM_BUTTON_PAD_LEFT,
            ALBUM_BUTTON_ICON + ALBUM_BUTTON_ICON_GAP,
        ),
        None => (ALBUM_BUTTON_PAD_RIGHT, 0.0),
    };
    let width = lead + icon_w + galley.size().x + ALBUM_BUTTON_PAD_RIGHT;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ALBUM_BUTTON_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let held = resp.is_pointer_button_down_on();
    let fill = match (primary, held, resp.hovered()) {
        (true, true, _) => ALBUM_PLAY_PRESSED,
        (true, _, true) => ALBUM_PLAY_HOVER,
        (true, _, _) => ALBUM_PLAY_FILL,
        (false, true, _) => ALBUM_SHUFFLE_PRESSED,
        (false, _, true) => ALBUM_SHUFFLE_HOVER,
        (false, _, _) => Color32::TRANSPARENT,
    };
    let radius = CornerRadius::same(ALBUM_BUTTON_RADIUS);
    let p = ui.painter();
    p.rect_filled(rect, radius, fill);
    if !primary {
        p.rect_stroke(
            rect,
            radius,
            Stroke::new(BORDER_WIDTH, ALBUM_SHUFFLE_OUTLINE),
            StrokeKind::Inside,
        );
    }
    if let Some(icon) = icon {
        let icon_rect = Rect::from_min_size(
            pos2(
                rect.left() + ALBUM_BUTTON_PAD_LEFT,
                rect.center().y - ALBUM_BUTTON_ICON / 2.0,
            ),
            Vec2::splat(ALBUM_BUTTON_ICON),
        );
        icons::paint(ui, icon_rect, icon, primary, text_color);
    }
    let text_pos = pos2(
        rect.left() + lead + icon_w,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(text_pos, galley, text_color);
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), rect, ALBUM_BUTTON_RADIUS);
    }
    resp
}

/// "More by" the artist and their other albums' tiles; nothing when there are none.
fn more_by(ui: &mut Ui, data: &PageData, art: &mut ArtLoader) -> Option<PageAction> {
    if data.more.is_empty() {
        return None;
    }
    ui.add_space(ALBUM_MORE_GAP);
    let heading = ui.painter().layout_no_wrap(
        format!("More by {}", data.album.artist),
        FontId::new(SECTION_TITLE_SIZE, semibold()),
        TEXT,
    );
    let (rect, resp) = ui.allocate_exact_size(heading.size(), Sense::hover());
    let shown = shown_text(&heading);
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &shown));
    ui.painter().galley(rect.min, heading, TEXT);
    ui.add_space(ALBUM_MORE_HEADING_GAP);
    let sizes = GridSizes::fluid(ui.ctx().content_rect().width());
    let (cols, side) = layout_with(ui.available_width(), sizes);
    let menu = TileMenu {
        playlists: data.playlists,
        device_ready: data.device_ready,
    };
    let mut action = None;
    ui.spacing_mut().item_spacing = vec2(sizes.gap_x, sizes.gap_y);
    for row in data.more.chunks(cols) {
        ui.horizontal(|ui| {
            for album in row {
                if let Some(a) = tile_widget(ui, album, art, side, menu) {
                    action = Some(PageAction::Tile(a));
                }
            }
        });
    }
    action
}

fn tracklist(ui: &mut Ui, data: &PageData) -> Option<PageAction> {
    let mut action = None;
    let multi_disc = data
        .tracks
        .first()
        .is_some_and(|first| data.tracks.iter().any(|t| t.disc != first.disc));
    ui.spacing_mut().item_spacing.y = 0.0;
    let list = ListId::Album(data.album.id);
    let shown: Vec<usize> = (0..data.tracks.len()).collect();
    let mut disc = None;
    for (i, t) in data.tracks.iter().enumerate() {
        if multi_disc && disc != Some(t.disc) {
            disc = Some(t.disc);
            ui.add_space(if i == 0 {
                ALBUM_FIRST_DISC_GAP
            } else {
                ALBUM_DISC_GAP
            });
            ui.label(
                egui::RichText::new(format!("Disc {}", t.disc))
                    .family(semibold())
                    .color(TEXT_2),
            );
            ui.add_space(ALBUM_DISC_LABEL_GAP);
        }
        let selected = data.selection.is_selected(&list, i);
        let resp = track_row(ui, data, t, selected);
        if data.reveal == Some(i) {
            resp.scroll_to_me(Some(Align::Center));
        }
        let spec = MenuSpec {
            place: MenuPlace::Track { search: false },
            count: 0,
            playlists: data.playlists,
            exclude: None,
            device_ready: data.device_ready,
        };
        let widget = RowWidget {
            response: &resp,
            title: &t.title,
            more_right: resp.rect.right() - ALBUM_ROW_PAD_RIGHT - DURATION_W - FORMAT_W,
        };
        if let Some(a) = context_menu::row(ui, widget, &list, &shown, i, data.selection, spec) {
            action = Some(PageAction::Row(a));
        }
    }
    action
}

fn track_row(ui: &mut Ui, data: &PageData, t: &Track, selected: bool) -> Response {
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), ALBUM_ROW_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &t.title));
    let unsupported = data
        .device
        .and_then(|(name, caps)| Some((name, track_support(&t.source, caps).err()?)));
    let error = data.track_errors.get(&t.path);
    let hover: Vec<String> = error
        .cloned()
        .into_iter()
        .chain(
            unsupported
                .as_ref()
                .map(|(name, reason)| format!("{name}: {reason}")),
        )
        .collect();
    let resp = if hover.is_empty() {
        resp
    } else {
        resp.on_hover_text(hover.join("\n"))
    };
    if !ui.is_rect_visible(rect) {
        return resp;
    }

    let playing = data.playing == Some(t.path.as_path());
    {
        let p = ui.painter();
        if selected {
            p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), SELECTED);
        } else if context_menu::row_hovered(ui, &resp) {
            p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), HOVER);
        }
    }
    let cy = rect.center().y;
    let mono = FontId::monospace(TRACK_ROW_MONO_SIZE);
    let number_centre = pos2(
        rect.left() + ALBUM_ROW_PAD_LEFT + ALBUM_ROW_NUMBER_WIDTH / 2.0,
        cy,
    );
    if playing {
        playing_bars(ui, number_centre, data.paused);
    } else if t.number > 0 {
        ui.painter().text(
            number_centre,
            Align2::CENTER_CENTER,
            t.number.to_string(),
            mono.clone(),
            TEXT_3,
        );
    }

    let p = ui.painter();
    let (title_color, format_color) = if unsupported.is_some() {
        (TEXT_3, TEXT_3)
    } else {
        (TEXT, TEXT_2)
    };
    let mut x = rect.left() + ALBUM_ROW_PAD_LEFT + ALBUM_ROW_NUMBER_WIDTH;
    if error.is_some() {
        paint_warning(p, Pos2::new(x + WARNING_X, cy));
        x += ICON_W;
    }
    let dur_right = rect.right() - ALBUM_ROW_PAD_RIGHT;
    let fmt_left = dur_right - DURATION_W - FORMAT_W;
    let title_w = (fmt_left - x - ROW_COLUMN_GAP).max(0.0);
    let font = if playing {
        FontId::new(TRACK_ROW_TITLE_SIZE, semibold())
    } else {
        FontId::proportional(TRACK_ROW_TITLE_SIZE)
    };
    let title = truncated(ui, &t.title, font, title_color, title_w);
    p.galley(Pos2::new(x, cy - title.size().y / 2.0), title, title_color);

    let format = truncated(
        ui,
        &short_format(&t.source),
        mono.clone(),
        format_color,
        FORMAT_W,
    );
    let fpos = Pos2::new(fmt_left, cy - format.size().y / 2.0);
    let format_w = format.size().x;
    p.galley(fpos, format, format_color);
    if unsupported.is_some() {
        p.line_segment(
            [Pos2::new(fpos.x, cy), Pos2::new(fpos.x + format_w, cy)],
            Stroke::new(TEXT_LINE_WIDTH, TEXT_3),
        );
    }
    p.text(
        Pos2::new(dur_right, cy),
        Align2::RIGHT_CENTER,
        duration(t.duration),
        mono,
        TEXT_2,
    );
    resp
}

/// The playing row's three bars, centred on `centre`, rising and falling out of step
/// while the music plays and frozen where they are while it is paused.
pub(crate) fn playing_bars(ui: &Ui, centre: Pos2, paused: bool) {
    let id = Id::unique("playing_bars_clock");
    let now = ui.input(|i| i.time);
    let mut clock: BarClock = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let elapsed = clock.tick(now, !paused) as f32;
    ui.data_mut(|d| d.insert_temp(id, clock));
    let count = PLAYING_BAR_PERIODS.len() as f32;
    let width = count * (PLAYING_BAR_WIDTH + PLAYING_BAR_GAP) - PLAYING_BAR_GAP;
    let bottom = centre.y + BARS_HEIGHT / 2.0;
    let mut x = centre.x - width / 2.0;
    for bar in 0..PLAYING_BAR_PERIODS.len() {
        let h = BARS_HEIGHT * playing_bar_scale(ui.ctx(), bar, elapsed);
        let bar = Rect::from_min_max(pos2(x, bottom - h), pos2(x + PLAYING_BAR_WIDTH, bottom));
        ui.painter()
            .rect_filled(bar, CornerRadius::same(PLAYING_BAR_RADIUS), PLAYING_BAR);
        x += PLAYING_BAR_WIDTH + PLAYING_BAR_GAP;
    }
    if !paused && !motion_off(ui.ctx()) {
        ui.ctx().request_repaint_after(BARS_FRAME);
    }
}

/// The playing row's bars' own clock, in seconds: it runs while the music plays and
/// stands still while it is paused, so paused bars freeze where they are.
#[derive(Clone, Copy, Default)]
struct BarClock {
    elapsed: f64,
    /// When it was last read.
    seen: Option<f64>,
}

impl BarClock {
    /// The clock at `now`, having run since it was last read if `running`.
    fn tick(&mut self, now: f64, running: bool) -> f64 {
        if running && let Some(seen) = self.seen {
            self.elapsed += now - seen;
        }
        self.seen = Some(now);
        self.elapsed
    }
}

/// A small outlined warning triangle with an exclamation mark, centered on `c`.
fn paint_warning(p: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(WARNING_STROKE, TEXT);
    let pts = WARNING_TRIANGLE.iter().map(|&v| c + v).collect();
    p.add(Shape::closed_line(pts, stroke));
    p.line_segment([c + WARNING_BAR[0], c + WARNING_BAR[1]], stroke);
    p.circle_filled(c + WARNING_DOT, MARK_DOT_RADIUS, TEXT);
}

#[cfg(test)]
mod tests {
    use super::BarClock;

    #[test]
    fn the_bar_clock_runs_only_while_playing() {
        let mut clock = BarClock::default();
        assert_eq!(clock.tick(10.0, true), 0.0);
        assert_eq!(clock.tick(11.0, true), 1.0);
        // Paused: the bars freeze where they are.
        assert_eq!(clock.tick(12.0, false), 1.0);
        assert_eq!(clock.tick(15.0, false), 1.0);
        // Playing again: they go on from there.
        assert_eq!(clock.tick(15.5, true), 1.5);
    }
}
