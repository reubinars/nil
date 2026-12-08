//! The Playlists tab: the grid of saved playlists, each a mosaic of its covers, with a
//! New playlist tile; and one playlist's page, laid out as an album's, its rows moved
//! by dragging their handle or with Up and Down on it.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use egui::{
    Align2, Color32, CornerRadius, EventFilter, FontId, Id, Key, Pos2, Rect, Response, Role, Sense,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::AlbumId;
use crate::fmt::duration;
use crate::state::size_class::SizeClass;
use crate::theme::{
    ALBUM_ACTION_SPACING, ALBUM_ACTIONS_GAP, ALBUM_BUTTON_HEIGHT, ALBUM_BUTTON_RADIUS,
    ALBUM_CAPTION_GAP, ALBUM_CAPTION_LINE_GAP, ALBUM_COVER_OUTLINE, ALBUM_COVER_RADIUS,
    ALBUM_COVER_SHADOW, ALBUM_META, ALBUM_META_GAP, ALBUM_META_SIZE, ALBUM_SHUFFLE_HOVER,
    ALBUM_SHUFFLE_OUTLINE, ALBUM_SHUFFLE_PRESSED, ALBUM_SHUFFLE_TEXT, ALBUM_TILE_ARTIST_SIZE,
    ALBUM_TILE_HOVER, ALBUM_TILE_TITLE_SIZE, ART_RADIUS, BORDER_WIDTH, HEADING_GAP, HOVER,
    LIST_ROW_RADIUS, MENU_ROW_RADIUS, MORE_BUTTON_SIZE, ROW_COLUMN_GAP, ROW_INSET, SELECTED, TEXT,
    TEXT_2, TEXT_3, TRACK_ROW_ARTIST_SIZE, TRACK_ROW_MONO_SIZE, TRACK_ROW_TITLE_SIZE,
    paint_focus_ring, semibold,
};
use crate::theme::{
    PLAYLIST_EMPTY_ART, PLAYLIST_GLYPH, PLAYLIST_HANDLE, PLAYLIST_HANDLE_HOVER,
    PLAYLIST_MOSAIC_GAP, PLAYLIST_MOSAIC_GAP_FILL, PLAYLIST_NEW_HOVER, PLAYLIST_NEW_OUTLINE,
    PLAYLIST_NEW_PLUS, PLAYLIST_NOTE_GAP, PLAYLIST_NOTE_SIZE, PLAYLIST_ROW_HEIGHT,
    PLAYLIST_ROW_LINE_GAP, PLAYLIST_ROW_THUMB, PLAYLIST_ROW_THUMB_GAP, PLAYLIST_ROW_THUMB_RADIUS,
};
use crate::views::album_page::{button, cover_and_rows, title};
use crate::views::albums::{self, GridSizes};
use crate::views::context_menu::{self, RowAction, RowWidget};
use crate::views::icons::Icon;
use crate::views::track_list::{RowDrag, RowSelect, TrackRow};
use crate::views::{bar, count, heading, paint_art_rounded, paint_mosaic_cells, shadow, truncated};

/// The line between a mosaic's covers.
/// The note on an empty playlist's art: its height as a share of the art's side; from
/// the art's centre as shares of that height, its head's centre and radius, the stem's
/// top and the flag's end; and its stroke, as a share of the height.
const NOTE_SCALE: f32 = 0.3;
const NOTE_HEAD: Vec2 = vec2(-0.12, 0.32);
const NOTE_HEAD_RADIUS: f32 = 0.16;
const NOTE_TOP: f32 = -0.45;
const NOTE_FLAG: Vec2 = vec2(0.3, 0.18);
const NOTE_STROKE: f32 = 0.07;
/// The New playlist tile's plus: half its arm as a share of the art's side, and its
/// stroke.
const PLUS_ARM: f32 = 0.09;
const PLUS_STROKE: f32 = 2.0;
/// A row's handle: its width at the row's left, and its two columns of three dots.
const HANDLE_W: f32 = 24.0;
const HANDLE_DOT_RADIUS: f32 = 1.5;
const HANDLE_DOT_PITCH: f32 = 5.0;
const HANDLE_DOTS: [(f32, f32); 6] = [
    (-0.5, -1.0),
    (0.5, -1.0),
    (-0.5, 0.0),
    (0.5, 0.0),
    (-0.5, 1.0),
    (0.5, 1.0),
];
const DURATION_W: f32 = 60.0;
/// The title and artist's share of the width they split with the album.
const LINES_SHARE: f32 = 0.6;

pub enum PlaylistsAction {
    Open(String),
    New,
}

/// A saved playlist as its tile shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistTile {
    pub name: String,
    /// "12 tracks · 48 min", or "No tracks yet".
    pub meta: String,
    /// Up to four albums of its first rows, no repeats, for the cover mosaic.
    pub covers: Vec<AlbumId>,
}

/// What the Playlists list shows.
pub struct PlaylistsData<'a> {
    /// The saved playlists, by name.
    pub tiles: &'a [PlaylistTile],
    /// The window's size class.
    pub size_class: SizeClass,
}

/// The playlists as a grid of tiles after the New playlist tile; returns what was
/// clicked.
pub fn list_page(
    ui: &mut Ui,
    data: &PlaylistsData<'_>,
    art: &mut ArtLoader,
) -> Option<PlaylistsAction> {
    let tiles = data.tiles;
    heading(
        ui,
        "Playlists",
        Some(&count(tiles.len(), "playlist", "playlists")),
    );
    ui.add_space(HEADING_GAP);
    if tiles.is_empty() {
        ui.label(
            egui::RichText::new("No playlists yet. Save the queue from Now playing.").color(TEXT_2),
        );
        ui.add_space(HEADING_GAP);
    }
    let sizes = GridSizes::fluid(ui.ctx().content_rect().width());
    let count = tiles.len() + 1;
    let (reported, _) = albums::grid(
        ui,
        "playlists_grid",
        count,
        albums::CAPTION,
        sizes,
        None,
        |ui, i, side| match i.checked_sub(1) {
            None => new_tile(ui, side).clicked().then_some(PlaylistsAction::New),
            Some(k) => {
                let tile = &tiles[k];
                playlist_tile(ui, tile, art, side)
                    .clicked()
                    .then(|| PlaylistsAction::Open(tile.name.clone()))
            }
        },
    );
    reported
}

/// A playlist's tile: its mosaic, its name and its length.
fn playlist_tile(ui: &mut Ui, tile: &PlaylistTile, art: &mut ArtLoader, side: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(side, side + albums::CAPTION), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &tile.name));
    if ui.is_rect_visible(rect) {
        let art_rect = Rect::from_min_size(rect.min, Vec2::splat(side));
        let states: Vec<ArtState> = tile
            .covers
            .iter()
            .map(|&id| art.texture(ui.ctx(), id, ArtKind::Thumb))
            .collect();
        let p = ui.painter();
        shadow(p, art_rect, ART_RADIUS);
        paint_mosaic(p, art_rect, &states, ART_RADIUS);
        if resp.hovered() {
            p.rect_stroke(
                art_rect,
                CornerRadius::same(ART_RADIUS),
                Stroke::new(BORDER_WIDTH, ALBUM_TILE_HOVER),
                StrokeKind::Inside,
            );
        }
        if resp.has_focus() {
            paint_focus_ring(p, art_rect, ART_RADIUS);
        }
        caption(ui, art_rect, &tile.name, &tile.meta);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The New playlist tile: an outlined square with a plus.
fn new_tile(ui: &mut Ui, side: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(side, side + albums::CAPTION), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "New playlist"));
    if ui.is_rect_visible(rect) {
        let art_rect = Rect::from_min_size(rect.min, Vec2::splat(side));
        let radius = CornerRadius::same(ART_RADIUS);
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(art_rect, radius, PLAYLIST_NEW_HOVER);
        }
        p.rect_stroke(
            art_rect,
            radius,
            Stroke::new(BORDER_WIDTH, PLAYLIST_NEW_OUTLINE),
            StrokeKind::Inside,
        );
        let c = art_rect.center();
        let arm = side * PLUS_ARM;
        let stroke = Stroke::new(PLUS_STROKE, PLAYLIST_NEW_PLUS);
        p.line_segment([c - vec2(arm, 0.0), c + vec2(arm, 0.0)], stroke);
        p.line_segment([c - vec2(0.0, arm), c + vec2(0.0, arm)], stroke);
        if resp.has_focus() {
            paint_focus_ring(p, art_rect, ART_RADIUS);
        }
        caption(ui, art_rect, "New playlist", "Empty");
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A tile's two lines under its art.
fn caption(ui: &Ui, art_rect: Rect, name: &str, meta: &str) {
    let w = art_rect.width();
    let name = truncated(
        ui,
        name,
        FontId::new(ALBUM_TILE_TITLE_SIZE, semibold()),
        TEXT,
        w,
    );
    let meta = truncated(
        ui,
        meta,
        FontId::proportional(ALBUM_TILE_ARTIST_SIZE),
        TEXT_2,
        w,
    );
    let y = art_rect.bottom() + ALBUM_CAPTION_GAP;
    let name_h = name.size().y;
    let p = ui.painter();
    p.galley(pos2(art_rect.left(), y), name, TEXT);
    p.galley(
        pos2(art_rect.left(), y + name_h + ALBUM_CAPTION_LINE_GAP),
        meta,
        TEXT_2,
    );
}

/// A playlist's covers in `rect` with `radius` corners, or a note on dark grey when it
/// has none.
fn paint_mosaic(p: &egui::Painter, rect: Rect, states: &[ArtState], radius: u8) {
    if states.is_empty() {
        p.rect_filled(rect, CornerRadius::same(radius), PLAYLIST_EMPTY_ART);
        paint_note(p, rect.center(), rect.width() * NOTE_SCALE);
        return;
    }
    let ground = (PLAYLIST_MOSAIC_GAP, PLAYLIST_MOSAIC_GAP_FILL);
    paint_mosaic_cells(p, rect, states, "", radius, ground);
}

/// A quaver `h` points tall, centred on `c`.
fn paint_note(p: &egui::Painter, c: Pos2, h: f32) {
    let head = c + NOTE_HEAD * h;
    let r = NOTE_HEAD_RADIUS * h;
    p.circle_filled(head, r, PLAYLIST_GLYPH);
    let stroke = Stroke::new(NOTE_STROKE * h, PLAYLIST_GLYPH);
    let stem_x = head.x + r;
    let top = pos2(stem_x, c.y + NOTE_TOP * h);
    p.line_segment([pos2(stem_x, head.y), top], stroke);
    p.line_segment([top, top + NOTE_FLAG * h], stroke);
}

pub enum PlaylistAction {
    Play,
    /// Play every row once in a random order.
    Shuffle,
    Queue,
    Rename,
    Delete,
    /// Play from this row: an index into the rows.
    PlayFrom(usize),
    /// A click or menu choice on a row; rows are file indices.
    Row(RowAction),
}

/// A readable playlist: its rows (those whose file is not found marked missing) and how
/// they are selected.
pub struct PageRows<'a> {
    pub rows: &'a [TrackRow],
    /// The library album of each row, where the library has its file.
    pub albums: &'a [Option<RowAlbum>],
    pub select: RowSelect<'a>,
}

/// The library album a playlist row is from: its art and its title.
#[derive(Debug, Clone, PartialEq)]
pub struct RowAlbum {
    pub id: AlbumId,
    pub title: String,
}

/// What one playlist's page shows.
pub struct PlaylistData<'a> {
    pub name: &'a str,
    /// The albums of the cover mosaic, as on its tile.
    pub covers: &'a [AlbumId],
    /// "12 tracks · 48 min", with how many are not found.
    pub meta: String,
    /// "Edited 3 days ago", when the file's time is known.
    pub edited: Option<String>,
    /// An error message when the file could not be read.
    pub rows: Result<PageRows<'a>, &'a str>,
    /// The file of the track now playing, to mark its row.
    pub playing: Option<&'a Path>,
    /// The play queue was started from this playlist and is still playing.
    pub playing_now: bool,
    /// The window's size class.
    pub size_class: SizeClass,
}

/// One playlist, laid out as an album's page: its mosaic, name, facts, Play, Shuffle
/// and More, and its rows.
pub fn playlist_page(
    ui: &mut Ui,
    data: PlaylistData<'_>,
    art: &mut ArtLoader,
) -> Option<PlaylistAction> {
    let mut action = None;
    egui::ScrollArea::vertical()
        .id_salt("playlist_page")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            action = cover_and_rows(
                ui,
                data.size_class,
                art,
                |ui, art, side| cover(ui, &data, art, side),
                |ui, width| info(ui, &data, width),
                |ui, art| rows(ui, &data, art),
            );
            ui.add_space(bar::CLEARANCE);
        });
    action
}

/// The playlist's mosaic, `side` points square, with the album cover's shadow and
/// outline.
fn cover(ui: &mut Ui, data: &PlaylistData<'_>, art: &mut ArtLoader, side: f32) {
    mosaic_cover(ui, art, data.covers, data.name, side);
}

/// A mosaic of `covers`, `side` points square, with the album cover's shadow and
/// outline, exposed as the cover of `name`.
pub(crate) fn mosaic_cover(
    ui: &mut Ui,
    art: &mut ArtLoader,
    covers: &[AlbumId],
    name: &str,
    side: f32,
) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Cover of {name}")));
    if !ui.is_rect_visible(rect) {
        return;
    }
    // Page art keeps one album at a time, so a mosaic's covers come as thumbnails.
    let kind = if covers.len() == 1 {
        ArtKind::Page
    } else {
        ArtKind::Thumb
    };
    let states: Vec<ArtState> = covers
        .iter()
        .map(|&id| art.texture(ui.ctx(), id, kind))
        .collect();
    let p = ui.painter();
    p.add(ALBUM_COVER_SHADOW.as_shape(rect, CornerRadius::same(ALBUM_COVER_RADIUS)));
    paint_mosaic(p, rect, &states, ALBUM_COVER_RADIUS);
    p.rect_stroke(
        rect,
        CornerRadius::same(ALBUM_COVER_RADIUS),
        Stroke::new(BORDER_WIDTH, ALBUM_COVER_OUTLINE),
        StrokeKind::Outside,
    );
}

/// The name, "12 tracks · 48 min · Edited 3 days ago", the note while it plays, and the
/// buttons.
fn info(ui: &mut Ui, data: &PlaylistData<'_>, width: f32) -> Option<PlaylistAction> {
    let mut action = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    title(ui, data.name, width);
    ui.add_space(ALBUM_META_GAP);
    let facts = match &data.edited {
        Some(edited) => format!("{} · {edited}", data.meta),
        None => data.meta.clone(),
    };
    ui.label(
        egui::RichText::new(facts)
            .size(ALBUM_META_SIZE)
            .color(ALBUM_META),
    );
    if data.playing_now {
        ui.add_space(PLAYLIST_NOTE_GAP);
        ui.label(
            egui::RichText::new("Playing now · changes apply next time you play it.")
                .size(PLAYLIST_NOTE_SIZE)
                .color(TEXT_3),
        );
    }
    ui.add_space(ALBUM_ACTIONS_GAP);
    let readable = data.rows.is_ok();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ALBUM_ACTION_SPACING;
        if readable {
            if button(ui, Icon::Play, "Play", "Play playlist", true).clicked() {
                action = Some(PlaylistAction::Play);
            }
            if button(ui, Icon::Shuffle, "Shuffle", "Shuffle playlist", false).clicked() {
                action = Some(PlaylistAction::Shuffle);
            }
        }
        if let Some(a) = more(ui, data.name, readable) {
            action = Some(a);
        }
    });
    action
}

/// The page's "…" button and its menu: Add to queue, Rename… and Delete playlist, or
/// only Delete when the file could not be read.
fn more(ui: &mut Ui, name: &str, readable: bool) -> Option<PlaylistAction> {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(ALBUM_BUTTON_HEIGHT), Sense::click());
    resp.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, format!("More options for {name}"))
    });
    let radius = CornerRadius::same(ALBUM_BUTTON_RADIUS);
    let fill = if resp.is_pointer_button_down_on() {
        ALBUM_SHUFFLE_PRESSED
    } else if resp.hovered() {
        ALBUM_SHUFFLE_HOVER
    } else {
        Color32::TRANSPARENT
    };
    let p = ui.painter();
    p.rect_filled(rect, radius, fill);
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(BORDER_WIDTH, ALBUM_SHUFFLE_OUTLINE),
        StrokeKind::Inside,
    );
    context_menu::paint_more_dots(p, rect.center(), ALBUM_SHUFFLE_TEXT);
    if resp.has_focus() {
        paint_focus_ring(p, rect, ALBUM_BUTTON_RADIUS);
    }
    let items: &[(&str, MoreItem)] = if readable {
        &[
            ("Add to queue", MoreItem::Queue),
            ("Rename…", MoreItem::Rename),
            ("Delete playlist", MoreItem::Delete),
        ]
    } else {
        &[("Delete playlist", MoreItem::Delete)]
    };
    let labels: Vec<&str> = items.iter().map(|(label, _)| *label).collect();
    let chosen = egui::Popup::menu(&resp)
        .style(context_menu::flyout_style)
        .show(|ui| context_menu::plain(ui, &labels))
        .and_then(|r| r.inner)?;
    Some(match items[chosen].1 {
        MoreItem::Queue => PlaylistAction::Queue,
        MoreItem::Rename => PlaylistAction::Rename,
        MoreItem::Delete => PlaylistAction::Delete,
    })
}

/// What an item of the page's More menu does.
#[derive(Clone, Copy)]
enum MoreItem {
    Queue,
    Rename,
    Delete,
}

/// The rows, or why there are none.
fn rows(ui: &mut Ui, data: &PlaylistData<'_>, art: &mut ArtLoader) -> Option<PlaylistAction> {
    match &data.rows {
        Ok(page) => {
            if page.rows.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "No tracks yet. Right-click a track and choose Add to playlist.",
                    )
                    .color(TEXT_2),
                );
            }
            track_rows(ui, page, data, art)
        }
        Err(e) => {
            ui.label(
                egui::RichText::new(format!("Could not open this playlist: {e}")).color(TEXT_3),
            );
            None
        }
    }
}

/// The rows, each with its handle: dragging a handle moves the selection (or its
/// row), and Up or Down on a focused handle moves its row one place.
fn track_rows(
    ui: &mut Ui,
    page: &PageRows<'_>,
    data: &PlaylistData<'_>,
    art: &mut ArtLoader,
) -> Option<PlaylistAction> {
    let mut action = None;
    let show_album = data.size_class == SizeClass::Expanded;
    ui.push_id("playlist_tracks", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let s = &page.select;
        let mut drag = RowDrag::begin(ui.ctx(), s.drag);
        let mut list_rect = Rect::NOTHING;
        // A handle is known by its file and which of that file's rows it is, so its
        // focus follows the row when it moves.
        let mut seen: HashMap<&Path, usize> = HashMap::new();
        let n = page.rows.len();
        for (k, row) in page.rows.iter().enumerate() {
            let id = s.shown[k];
            let selected = s.selection.is_selected(s.list, id);
            let album = page.albums.get(k).and_then(Option::as_ref);
            let look = RowLook {
                playing: data.playing == Some(row.path.as_path()),
                selected,
                show_album,
            };
            let resp = track_row(ui, row, album, look, art);
            list_rect = list_rect.union(resp.rect);
            let widget = RowWidget {
                response: &resp,
                title: &row.title,
                more_right: resp.rect.right() - ROW_INSET - DURATION_W,
            };
            match context_menu::row(ui, widget, s.list, s.shown, id, s.selection, s.menu) {
                // A track that is not found does not play.
                Some(RowAction::Activate(_)) if row.missing => {}
                Some(RowAction::Activate(_)) => action = Some(PlaylistAction::PlayFrom(k)),
                Some(a) => action = Some(PlaylistAction::Row(a)),
                None => {}
            }
            if !s.drag {
                continue;
            }
            let nth = seen.entry(row.path.as_path()).or_default();
            let handle_id = ui.scope_id().with(("playlist_handle", &row.path, *nth));
            *nth += 1;
            let handle = drag_handle(ui, &resp, handle_id, &row.title);
            let target = || s.selection.target(s.list, s.shown, id);
            if let Some(a) = drag.row(&handle, id, selected, target)
                && action.is_none()
            {
                action = Some(PlaylistAction::Row(a));
            }
            if let Some(gap) = keyboard_move(ui, &handle, k, n) {
                action = Some(PlaylistAction::Row(RowAction::Drop {
                    rows: vec![id],
                    gap,
                }));
            }
        }
        // The floating bar covers the page's bottom.
        if let Some(a) = drag.finish(ui, list_rect, n, PLAYLIST_ROW_HEIGHT, bar::COVERED) {
            action = Some(PlaylistAction::Row(a));
        }
    });
    action
}

/// How a row is drawn.
#[derive(Clone, Copy)]
struct RowLook {
    /// Its track is the one playing.
    playing: bool,
    selected: bool,
    /// The album has a column of its own (Expanded).
    show_album: bool,
}

/// One row: room for its handle, its album's art, title over artist, the album,
/// and the duration.
fn track_row(
    ui: &mut Ui,
    row: &TrackRow,
    album: Option<&RowAlbum>,
    look: RowLook,
    art: &mut ArtLoader,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ui.available_width(), PLAYLIST_ROW_HEIGHT),
        Sense::click(),
    );
    resp.widget_info(|| {
        let label = if row.missing {
            format!("{}, not found", row.title)
        } else {
            row.title.clone()
        };
        WidgetInfo::labeled(Role::ListItem, true, label)
    });
    let resp = if row.missing {
        resp.on_hover_text("File not found")
    } else {
        resp
    };
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    {
        let p = ui.painter();
        if look.selected {
            p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), SELECTED);
        } else if context_menu::row_hovered(ui, &resp) {
            p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), HOVER);
        }
    }
    let cy = rect.center().y;
    let thumb = Rect::from_min_size(
        pos2(
            rect.left() + ROW_INSET + HANDLE_W,
            cy - PLAYLIST_ROW_THUMB / 2.0,
        ),
        Vec2::splat(PLAYLIST_ROW_THUMB),
    );
    let state = match album {
        Some(a) => art.texture(ui.ctx(), a.id, ArtKind::Thumb),
        None => ArtState::Missing,
    };
    let art_title = album.map_or(row.title.as_str(), |a| a.title.as_str());
    paint_art_rounded(
        ui.painter(),
        thumb,
        &state,
        art_title,
        PLAYLIST_ROW_THUMB_RADIUS,
    );

    let (title_color, line_color) = if row.missing {
        (TEXT_3, TEXT_3)
    } else {
        (TEXT, TEXT_2)
    };
    let x = thumb.right() + PLAYLIST_ROW_THUMB_GAP;
    let dur_right = rect.right() - ROW_INSET;
    // Clear of the "…" button left of the duration.
    let room = (dur_right - DURATION_W - MORE_BUTTON_SIZE - ROW_COLUMN_GAP - x).max(0.0);
    let lines_w = if look.show_album {
        room * LINES_SHARE
    } else {
        room
    };
    let font = if look.playing {
        FontId::new(TRACK_ROW_TITLE_SIZE, semibold())
    } else {
        FontId::proportional(TRACK_ROW_TITLE_SIZE)
    };
    let title = truncated(ui, &row.title, font, title_color, lines_w);
    let small = FontId::proportional(TRACK_ROW_ARTIST_SIZE);
    let artist = truncated(ui, &row.artist, small.clone(), line_color, lines_w);
    let album_line = (look.show_album).then_some(album).flatten().map(|a| {
        let w = (room - lines_w - ROW_COLUMN_GAP).max(0.0);
        truncated(ui, &a.title, small, line_color, w)
    });
    let p = ui.painter();
    let title_h = title.size().y;
    p.galley(
        pos2(x, cy - PLAYLIST_ROW_LINE_GAP - title_h),
        title,
        title_color,
    );
    p.galley(pos2(x, cy + PLAYLIST_ROW_LINE_GAP), artist, line_color);
    if let Some(g) = album_line {
        let h = g.size().y;
        p.galley(
            pos2(x + lines_w + ROW_COLUMN_GAP, cy - h / 2.0),
            g,
            line_color,
        );
    }
    if let Some(s) = row.duration_s {
        p.text(
            pos2(dur_right, cy),
            Align2::RIGHT_CENTER,
            duration(Duration::from_secs_f64(s)),
            FontId::monospace(TRACK_ROW_MONO_SIZE),
            line_color,
        );
    }
    resp
}

/// A row's handle at its left, shown while the row is hovered or the handle has focus
/// or is held.
fn drag_handle(ui: &mut Ui, row: &Response, id: Id, title: &str) -> Response {
    let rect = Rect::from_min_size(
        pos2(row.rect.left() + ROW_INSET, row.rect.top()),
        vec2(HANDLE_W, row.rect.height()),
    );
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    resp.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            format!("Move {title}. Use Up and Down to move"),
        )
    });
    let shown = resp.has_focus() || resp.dragged() || ui.rect_contains_pointer(row.rect);
    if shown && ui.is_rect_visible(rect) {
        let color = if resp.hovered() || resp.dragged() {
            PLAYLIST_HANDLE_HOVER
        } else {
            PLAYLIST_HANDLE
        };
        let p = ui.painter();
        let c = rect.center();
        for (dx, dy) in HANDLE_DOTS {
            p.circle_filled(
                c + vec2(dx, dy) * HANDLE_DOT_PITCH,
                HANDLE_DOT_RADIUS,
                color,
            );
        }
        if resp.has_focus() {
            paint_focus_ring(p, rect, MENU_ROW_RADIUS);
        }
    }
    resp.on_hover_text("Drag to reorder")
        .on_hover_cursor(egui::CursorIcon::Grab)
}

/// Up or Down on the focused handle of row `k` of `n`: the gap that moves the row one
/// place. While the handle has focus the arrows move its row, not the focus.
fn keyboard_move(ui: &Ui, handle: &Response, k: usize, n: usize) -> Option<usize> {
    if !handle.has_focus() {
        return None;
    }
    let filter = EventFilter {
        vertical_arrows: true,
        ..Default::default()
    };
    ui.memory_mut(|m| m.set_focus_lock_filter(handle.id, filter));
    let (up, down) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
    if up && k > 0 {
        Some(k - 1)
    } else if down && k + 1 < n {
        Some(k + 2)
    } else {
        None
    }
}
