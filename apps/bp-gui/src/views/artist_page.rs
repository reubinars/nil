//! An artist's page: a fanned stack of their newest covers beside their name, facts,
//! Play and Shuffle; then the Albums shelf, newest first; then All tracks, every track
//! of every album in that order, with an album column at Expanded.

use std::f32::consts::{FRAC_PI_2, PI};
use std::path::Path;

use egui::emath::Rot2;
use egui::epaint::{Mesh, Vertex};
use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui};
use egui::{UiBuilder, WidgetInfo, pos2, vec2};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::{Album, Track};
use crate::fmt::{duration, hours_minutes};
use crate::state::artists::ArtistPage;
use crate::state::selection::{ListId, Selection};
use crate::state::size_class::SizeClass;
use crate::theme::paint_focus_ring;
use crate::theme::{
    ALBUM_ACTION_SPACING, ALBUM_ACTIONS_GAP, ALBUM_META, ALBUM_META_GAP, ALBUM_META_SIZE,
    ALBUM_ROW_HEIGHT, ALBUM_ROW_NUMBER_WIDTH, ALBUM_ROW_PAD_LEFT, ALBUM_ROW_PAD_RIGHT,
    ART_PLACEHOLDER, BORDER_WIDTH, HOVER, LIST_ROW_RADIUS, ROW_COLUMN_GAP, SECTION_TITLE_SIZE,
    SELECTED, TEXT, TEXT_2, TEXT_3, TRACK_ROW_MONO_SIZE, TRACK_ROW_TITLE_SIZE, UNTINTED,
    album_page_top, gap_x, semibold,
};
use crate::theme::{
    ARTIST_ALBUM_COLUMN, ARTIST_ALBUM_COLUMN_SHARE, ARTIST_ALBUM_COLUMN_SIZE, ARTIST_FAN_COVERS,
    ARTIST_FAN_OUTLINE, ARTIST_FAN_RADIUS, ARTIST_FAN_SHADOW, ARTIST_FAN_SHADOW_GROWS,
    ARTIST_FAN_SHADOW_OFFSET, ARTIST_FAN_SHIFT, ARTIST_FAN_SHRINK, ARTIST_FAN_STACK_BELOW,
    ARTIST_FAN_STACK_GAP, ARTIST_FAN_TURN, ARTIST_META_LINE_GAP, ARTIST_SECTION_GAP,
    ARTIST_SECTION_HEADING_GAP, ARTIST_TRACKS_MAX_WIDTH, artist_fan_gap, artist_fan_gap_medium,
    artist_fan_side, artist_shelf_tile,
};
use crate::views::album_page::{DURATION_W, button, playing_bars, title};
use crate::views::albums::{TileAction, TileMenu, tile_widget};
use crate::views::context_menu::{self, MenuPlace, MenuSpec, RowAction, RowWidget};
use crate::views::icons::Icon;
use crate::views::{count, cover_uv, paint_art_rounded, shown_text, text_at, truncated};

/// Points on each of a fanned cover's rounded corners.
const CORNER_POINTS: usize = 8;

pub struct ArtistPageData<'a> {
    pub artist: &'a ArtistPage,
    /// Rows are indices into the artist's tracks.
    pub selection: &'a Selection,
    /// Playlist names for the menu's "Add to playlist".
    pub playlists: &'a [String],
    /// An output device is selected and present.
    pub device_ready: bool,
    /// The track now playing.
    pub playing: Option<&'a Path>,
    /// Playback is paused or stopped: the playing row's bars stand still.
    pub paused: bool,
    /// The window's size class.
    pub size_class: SizeClass,
}

pub enum ArtistAction {
    /// Play every track, newest album first.
    Play,
    /// Play every track once each in a random order.
    Shuffle,
    /// A row of All tracks was clicked, activated or its menu used; rows index the
    /// artist's tracks.
    Row(RowAction),
    /// A tile of the Albums shelf reported this.
    Tile(TileAction),
}

/// The page, scrolled to `restore` if given; returns what was reported and the scroll
/// offset.
pub fn show(
    ui: &mut Ui,
    data: &ArtistPageData,
    art: &mut ArtLoader,
    restore: Option<f32>,
) -> (Option<ArtistAction>, f32) {
    let mut action = None;
    let mut area = egui::ScrollArea::vertical()
        .id_salt("artist_page")
        .auto_shrink([false, false]);
    if let Some(y) = restore {
        area = area.vertical_scroll_offset(y);
    }
    let out = area.show(ui, |ui| {
        let width = ui.available_width();
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(album_page_top(width));
        if let Some(a) = header(ui, data, art, width) {
            action = Some(a);
        }
        section(ui, "Albums");
        if let Some(a) = shelf(ui, data, art) {
            action = Some(ArtistAction::Tile(a));
        }
        section(ui, "All tracks");
        if let Some(a) = tracks(ui, data) {
            action = Some(ArtistAction::Row(a));
        }
        ui.add_space(crate::views::bar::CLEARANCE);
    });
    (action, out.state.clamped_offset().y)
}

/// The fan with the info beside it, its bottom on the fan's; in a narrow window, the
/// info under the fan.
fn header(
    ui: &mut Ui,
    data: &ArtistPageData,
    art: &mut ArtLoader,
    width: f32,
) -> Option<ArtistAction> {
    let window = ui.ctx().content_rect().width();
    let side = artist_fan_side(window);
    if window < ARTIST_FAN_STACK_BELOW {
        let (square, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
        paint_fan(ui, art, square, &data.artist.albums, &data.artist.name);
        ui.add_space(ARTIST_FAN_STACK_GAP);
        return info(ui, data, width);
    }
    let gap = match data.size_class {
        SizeClass::Expanded => artist_fan_gap(window),
        SizeClass::Medium => artist_fan_gap_medium(window),
    };
    let info_w = (width - side - gap).max(0.0);
    // The info's height as last drawn, so its bottom meets the fan's.
    let height_id = egui::Id::unique("artist_info_height");
    let info_h: f32 = ui.data(|d| d.get_temp(height_id)).unwrap_or(side);
    let (row, _) = ui.allocate_exact_size(vec2(width, side.max(info_h)), Sense::hover());
    let square = Rect::from_min_size(pos2(row.left(), row.bottom() - side), vec2(side, side));
    paint_fan(ui, art, square, &data.artist.albums, &data.artist.name);
    let slot = Rect::from_min_size(
        pos2(row.left() + side + gap, row.bottom() - info_h),
        vec2(info_w, info_h),
    );
    let mut child = ui.new_child(UiBuilder::new().max_rect(slot));
    let action = info(&mut child, data, info_w);
    let drawn = child.min_rect().height();
    if (drawn - info_h).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(height_id, drawn));
        ui.ctx().request_discard("the artist info's height changed");
    }
    action
}

/// The name, "1959–1965 · 3 albums", "40 tracks · 3 h 2 min", then Play and Shuffle.
fn info(ui: &mut Ui, data: &ArtistPageData, width: f32) -> Option<ArtistAction> {
    let artist = data.artist;
    let mut action = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    title(ui, &artist.name, width);
    ui.add_space(ALBUM_META_GAP);
    let font = FontId::proportional(ALBUM_META_SIZE);
    let albums = count(artist.albums.len(), "album", "albums");
    let first = match year_span(&artist.albums) {
        Some(span) => format!("{span} · {albums}"),
        None => albums,
    };
    let total = artist.tracks.iter().map(|(t, _)| t.duration).sum();
    let second = format!(
        "{} · {}",
        count(artist.tracks.len(), "track", "tracks"),
        hours_minutes(total)
    );
    ui.label(
        egui::RichText::new(first)
            .font(font.clone())
            .color(ALBUM_META),
    );
    ui.add_space(ARTIST_META_LINE_GAP);
    ui.label(egui::RichText::new(second).font(font).color(ALBUM_META));
    ui.add_space(ALBUM_ACTIONS_GAP);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ALBUM_ACTION_SPACING;
        if button(ui, Icon::Play, "Play", "Play artist", true).clicked() {
            action = Some(ArtistAction::Play);
        }
        if button(ui, Icon::Shuffle, "Shuffle", "Shuffle", false).clicked() {
            action = Some(ArtistAction::Shuffle);
        }
    });
    action
}

/// "1959–1965", or one year when every dated album shares it; `None` with no dates.
fn year_span(albums: &[Album]) -> Option<String> {
    let years = albums.iter().filter_map(|a| a.year);
    let (lo, hi) = (years.clone().min()?, years.max()?);
    Some(if lo == hi {
        lo.to_string()
    } else {
        format!("{lo}–{hi}")
    })
}

/// A section's heading, with the space above it and under it.
fn section(ui: &mut Ui, text: &str) {
    ui.add_space(ARTIST_SECTION_GAP);
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(SECTION_TITLE_SIZE, semibold()),
        TEXT,
    );
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    let shown = shown_text(&galley);
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &shown));
    ui.painter().galley(rect.min, galley, TEXT);
    ui.add_space(ARTIST_SECTION_HEADING_GAP);
}

/// The artist's albums, newest first, in one row that scrolls sideways.
fn shelf(ui: &mut Ui, data: &ArtistPageData, art: &mut ArtLoader) -> Option<TileAction> {
    let window = ui.ctx().content_rect().width();
    let side = artist_shelf_tile(window);
    let menu = TileMenu {
        playlists: data.playlists,
        device_ready: data.device_ready,
    };
    let mut action = None;
    egui::ScrollArea::horizontal()
        .id_salt("artist_shelf")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap_x(window);
                for album in &data.artist.albums {
                    if let Some(a) = tile_widget(ui, album, art, side, menu) {
                        action = Some(a);
                    }
                }
            });
        });
    action
}

/// Every track, newest album first, numbered down the list.
fn tracks(ui: &mut Ui, data: &ArtistPageData) -> Option<RowAction> {
    let mut action = None;
    let list = ListId::Artist(data.artist.id);
    let shown: Vec<usize> = (0..data.artist.tracks.len()).collect();
    let width = ui.available_width().min(ARTIST_TRACKS_MAX_WIDTH);
    for (i, (t, album)) in data.artist.tracks.iter().enumerate() {
        let album = &data.artist.albums[*album].title;
        let selected = data.selection.is_selected(&list, i);
        let resp = track_row(ui, data, i, t, album, width, selected);
        let spec = MenuSpec {
            place: MenuPlace::Track { search: true },
            count: 0,
            playlists: data.playlists,
            exclude: None,
            device_ready: data.device_ready,
        };
        let widget = RowWidget {
            response: &resp,
            title: &t.title,
            more_right: resp.rect.right() - ALBUM_ROW_PAD_RIGHT - DURATION_W,
        };
        if let Some(a) = context_menu::row(ui, widget, &list, &shown, i, data.selection, spec) {
            action = Some(a);
        }
    }
    action
}

/// One row: its number down the list (or the playing bars), the title, the album at
/// Expanded, the length.
fn track_row(
    ui: &mut Ui,
    data: &ArtistPageData,
    i: usize,
    t: &Track,
    album: &str,
    width: f32,
    selected: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ALBUM_ROW_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &t.title));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let playing = data.playing == Some(t.path.as_path());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), SELECTED);
    } else if context_menu::row_hovered(ui, &resp) {
        p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), HOVER);
    }
    let cy = rect.center().y;
    let mono = FontId::monospace(TRACK_ROW_MONO_SIZE);
    let number_centre = pos2(
        rect.left() + ALBUM_ROW_PAD_LEFT + ALBUM_ROW_NUMBER_WIDTH / 2.0,
        cy,
    );
    if playing {
        playing_bars(ui, number_centre, data.paused);
    } else {
        ui.painter().text(
            number_centre,
            Align2::CENTER_CENTER,
            (i + 1).to_string(),
            mono.clone(),
            TEXT_3,
        );
    }
    let x = rect.left() + ALBUM_ROW_PAD_LEFT + ALBUM_ROW_NUMBER_WIDTH;
    let dur_right = rect.right() - ALBUM_ROW_PAD_RIGHT;
    let content = (dur_right - DURATION_W - x).max(0.0);
    let with_album = data.size_class == SizeClass::Expanded;
    let title_share = if with_album {
        1.0 - ARTIST_ALBUM_COLUMN_SHARE
    } else {
        1.0
    };
    let font = if playing {
        FontId::new(TRACK_ROW_TITLE_SIZE, semibold())
    } else {
        FontId::proportional(TRACK_ROW_TITLE_SIZE)
    };
    let title_w = (content * title_share - ROW_COLUMN_GAP).max(0.0);
    let title = truncated(ui, &t.title, font, TEXT, title_w);
    let p = ui.painter();
    p.galley(Pos2::new(x, cy - title.size().y / 2.0), title, TEXT);
    if with_album {
        let album_w = (content * ARTIST_ALBUM_COLUMN_SHARE - ROW_COLUMN_GAP).max(0.0);
        let album = truncated(
            ui,
            album,
            FontId::proportional(ARTIST_ALBUM_COLUMN_SIZE),
            ARTIST_ALBUM_COLUMN,
            album_w,
        );
        let at = Pos2::new(x + content * title_share, cy - album.size().y / 2.0);
        // A child ui keeps the column's label from moving the list's cursor.
        text_at(
            &mut ui.new_child(UiBuilder::new().max_rect(rect)),
            at,
            album,
        );
    }
    ui.painter().text(
        Pos2::new(dur_right, cy),
        Align2::RIGHT_CENTER,
        duration(t.duration),
        mono,
        TEXT_2,
    );
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), rect, LIST_ROW_RADIUS);
    }
    resp
}

/// The artist's newest covers fanned out of `square`, the newest in front and filling
/// it, each one behind it further right, turned and smaller. Decoration only: the
/// name beside it says whose they are.
fn paint_fan(ui: &Ui, art: &mut ArtLoader, square: Rect, albums: &[Album], name: &str) {
    let side = square.width();
    let origin = square.center_bottom();
    // The cover's corners about the middle of its bottom, before it is moved.
    let local = Rect::from_min_max(pos2(-side / 2.0, -side), pos2(side / 2.0, 0.0));
    let shown: Vec<&Album> = albums.iter().take(ARTIST_FAN_COVERS).collect();
    for (j, album) in shown.iter().enumerate().rev() {
        let k = j as f32;
        let scale = 1.0 - k * ARTIST_FAN_SHRINK;
        let turn = Rot2::from_angle((k * ARTIST_FAN_TURN).to_radians());
        let at = origin + vec2(k * ARTIST_FAN_SHIFT * side, 0.0);
        let place = |q: Pos2| at + turn * (q.to_vec2() * scale);
        let p = ui.painter();
        for (grow, color) in ARTIST_FAN_SHADOW_GROWS.into_iter().zip(ARTIST_FAN_SHADOW) {
            let ring = rounded_outline(local.expand(grow), f32::from(ARTIST_FAN_RADIUS) + grow);
            let pts = ring
                .into_iter()
                .map(|q| place(q) + vec2(0.0, ARTIST_FAN_SHADOW_OFFSET))
                .collect();
            p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        let state = art.texture(ui.ctx(), album.id, ArtKind::Thumb);
        let ring = rounded_outline(local, f32::from(ARTIST_FAN_RADIUS));
        if j == 0 {
            // In front, the cover is neither turned nor shrunk.
            paint_art_rounded(p, square, &state, name, ARTIST_FAN_RADIUS);
        } else {
            match &state {
                ArtState::Ready(tex) => {
                    let uv = cover_uv(tex.size_vec2(), local.size());
                    let mut mesh = Mesh::with_texture(tex.id());
                    mesh.vertices.push(Vertex {
                        pos: place(local.center()),
                        uv: uv.center(),
                        color: UNTINTED,
                    });
                    for &q in &ring {
                        let t = (q - local.min) / local.size();
                        mesh.vertices.push(Vertex {
                            pos: place(q),
                            uv: uv.lerp_inside(t),
                            color: UNTINTED,
                        });
                    }
                    let n = ring.len() as u32;
                    for v in 0..n {
                        mesh.add_triangle(0, 1 + v, 1 + (v + 1) % n);
                    }
                    p.add(mesh);
                }
                ArtState::Loading | ArtState::Missing => {
                    let pts = ring.iter().map(|&q| place(q)).collect();
                    p.add(Shape::convex_polygon(pts, ART_PLACEHOLDER, Stroke::NONE));
                }
            }
        }
        let pts = ring.into_iter().map(place).collect();
        p.add(Shape::closed_line(
            pts,
            Stroke::new(BORDER_WIDTH, ARTIST_FAN_OUTLINE),
        ));
    }
}

/// The outline of `rect` with corners rounded to `radius`, clockwise from the top left.
fn rounded_outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    // The corners' centres, clockwise from the top left. The top left's arc starts at
    // half a turn and each next one a quarter turn on; y grows down, so that goes
    // clockwise on screen.
    let centres = [
        pos2(rect.left() + r, rect.top() + r),
        pos2(rect.right() - r, rect.top() + r),
        pos2(rect.right() - r, rect.bottom() - r),
        pos2(rect.left() + r, rect.bottom() - r),
    ];
    let mut pts = Vec::with_capacity(centres.len() * (CORNER_POINTS + 1));
    for (k, centre) in centres.into_iter().enumerate() {
        for s in 0..=CORNER_POINTS {
            let a = PI + FRAC_PI_2 * (k as f32 + s as f32 / CORNER_POINTS as f32);
            pts.push(centre + r * vec2(a.cos(), a.sin()));
        }
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::year_span;
    use crate::backend::{Album, AlbumId, ArtistId};

    fn album(year: Option<u16>) -> Album {
        Album {
            id: AlbumId(0),
            artist_id: ArtistId(0),
            title: String::new(),
            artist: String::new(),
            year,
            duration: std::time::Duration::ZERO,
            format_summary: String::new(),
            added_ns: 0,
        }
    }

    #[test]
    fn the_years_span_the_dated_albums() {
        let albums = [album(Some(1965)), album(None), album(Some(1959))];
        assert_eq!(year_span(&albums).as_deref(), Some("1959–1965"));
        assert_eq!(year_span(&[album(Some(1970))]).as_deref(), Some("1970"));
        assert_eq!(year_span(&[album(None)]), None);
    }
}
