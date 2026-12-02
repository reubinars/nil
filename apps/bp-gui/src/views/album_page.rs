//! The album page: a header over the blurred cover (art, title, artist, facts, Play), then
//! the tracklist. The whole page scrolls.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::{Album, ArtistId, DeviceCaps, Track};
use crate::fmt::{duration, short_format};
use crate::state::selection::{ListId, Selection};
use crate::state::support::track_support;
use crate::theme::{
    ALBUM_ARTIST_SIZE, ALBUM_FACTS_SIZE, ALBUM_LABEL_SIZE, ALBUM_TITLE_SIZE, ART_RADIUS, BORDER,
    COLUMN_HEADER_SIZE, FORMAT_CHIP_OUTLINE, FORMAT_CHIP_SIZE, HOVER, LIST_ROW_RADIUS,
    PLAY_BUTTON_SIZE, SELECTED, TAG_RADIUS, TEXT, TEXT_2, TEXT_3, TEXT_ON_PRIMARY,
    TRACK_ROW_MONO_SIZE, TRACK_ROW_TITLE_SIZE, UNTINTED, WINDOW, bold, semibold,
};
use crate::theme::{
    ALBUM_COLUMN_HEADER_GAP, ALBUM_DISC_GAP, ALBUM_DISC_LABEL_GAP, ALBUM_FACT_SPACING,
    ALBUM_FIRST_DISC_GAP, ALBUM_HEADER_GAP, ALBUM_HEADER_LINE_SPACING, ALBUM_PLAY_GAP,
};
use crate::theme::{
    ALBUM_PLAY_ICON_GAP, ALBUM_PLAY_PADDING, FORMAT_CHIP_PADDING, ROW_COLUMN_GAP, ROW_INSET,
    TRACK_ROW_NUMBER_GAP,
};
use crate::theme::{BORDER_WIDTH, RULE_WIDTH, TEXT_LINE_WIDTH};
use crate::views::context_menu::{self, MenuPlace, MenuSpec, RowAction};
use crate::views::track_list::white_fill;
use crate::views::{gradient_rect, paint_art_rounded, shadow, text_at, truncated};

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
/// The Play pill's triangle, from the middle of its left edge, and the width it
/// takes before the text's gap.
const PLAY_TRIANGLE: [Vec2; 3] = [vec2(0.0, -7.0), vec2(12.0, 0.0), vec2(0.0, 7.0)];
const PLAY_ICON_W: f32 = 14.0;
/// Where the Play pill's text starts, from its triangle's left edge.
const PLAY_TEXT_X: f32 = PLAY_ICON_W + ALBUM_PLAY_ICON_GAP;
/// The whole of a texture, in its 0…1 coordinates.
const FULL_UV: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
/// The "#  TITLE  FORMAT  TIME" header.
const COLUMN_HEADER_HEIGHT: f32 = 28.0;

const ART: f32 = 260.0;
const BACKDROP_HEIGHT: f32 = 520.0;
const ROW_HEIGHT: f32 = 40.0;
const NUMBER_W: f32 = 44.0;
const ICON_W: f32 = 18.0;
const FORMAT_W: f32 = 110.0;
const DURATION_W: f32 = 60.0;
const PLAY_HEIGHT: f32 = 44.0;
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
    /// The selected device's name and capabilities; with none, no track is marked
    /// unsupported.
    pub device: Option<(&'a str, &'a DeviceCaps)>,
    pub track_errors: &'a HashMap<PathBuf, String>,
}

pub enum PageAction {
    /// A track row was clicked, activated or its menu used; rows are track indices.
    Row(RowAction),
    /// Play the album from this track index.
    Play(usize),
    OpenArtist(ArtistId),
}

pub fn show(ui: &mut Ui, data: &PageData, art: &mut ArtLoader) -> Option<PageAction> {
    let mut action = None;
    // The page margin is outside this ui; the backdrop reaches the panel's edges.
    let panel = ui.clip_rect();
    egui::ScrollArea::vertical()
        .id_salt("album_page")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let top = ui.min_rect().top();
            let backdrop = Rect::from_min_max(
                Pos2::new(panel.left(), top - (top - panel.top()).max(0.0)),
                Pos2::new(panel.right(), top + BACKDROP_HEIGHT),
            );
            if let ArtState::Ready(tex) = art.texture(ui.ctx(), data.album.id, ArtKind::Backdrop) {
                paint_cover(ui, &tex, backdrop);
                let fade = Rect::from_min_max(
                    Pos2::new(backdrop.left(), backdrop.bottom() - BACKDROP_HEIGHT / 2.0),
                    backdrop.right_bottom(),
                );
                gradient_rect(ui.painter(), fade, Color32::TRANSPARENT, WINDOW);
            }
            if let Some(a) = header(ui, data, art) {
                action = Some(a);
            }
            ui.add_space(ALBUM_HEADER_GAP);
            if let Some(a) = tracklist(ui, data) {
                action = Some(a);
            }
            ui.add_space(crate::views::bar::CLEARANCE);
        });
    action
}

/// The backdrop covers `rect`, cropped to fill it.
fn paint_cover(ui: &Ui, tex: &egui::TextureHandle, rect: Rect) {
    let s = tex.size_vec2();
    let scale = (rect.width() / s.x.max(1.0)).max(rect.height() / s.y.max(1.0));
    let img = Rect::from_center_size(rect.center(), s * scale);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .image(tex.id(), img, FULL_UV, UNTINTED);
}

/// Cover, then the album's title, artist, facts and the Play button.
fn header(ui: &mut Ui, data: &PageData, art: &mut ArtLoader) -> Option<PageAction> {
    let mut action = None;
    let album = data.album;
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ART, ART), Sense::hover());
        let state = art.texture(ui.ctx(), album.id, ArtKind::Page);
        shadow(ui.painter(), rect, ART_RADIUS);
        paint_art_rounded(ui.painter(), rect, &state, &album.title, ART_RADIUS);
        ui.add_space(ALBUM_HEADER_GAP);
        let width = ui.available_width();
        ui.allocate_ui_with_layout(vec2(width, ART), Layout::bottom_up(Align::LEFT), |ui| {
            ui.spacing_mut().item_spacing.y = ALBUM_HEADER_LINE_SPACING;
            if play_button(ui).clicked() {
                action = Some(PageAction::Play(0));
            }
            ui.add_space(ALBUM_PLAY_GAP);
            facts(ui, data);
            if link(ui, &album.artist, width).clicked() {
                action = Some(PageAction::OpenArtist(album.artist_id));
            }
            line(
                ui,
                &album.title,
                FontId::new(ALBUM_TITLE_SIZE, bold()),
                TEXT,
                width,
                Role::Heading,
            );
            line(
                ui,
                "ALBUM",
                FontId::new(ALBUM_LABEL_SIZE, semibold()),
                TEXT_2,
                width,
                Role::Label,
            );
        });
    });
    action
}

/// One line of text cut to `width`, exposed with `role`.
fn line(ui: &mut Ui, text: &str, font: FontId, color: Color32, width: f32, role: Role) {
    let galley = truncated(ui, text, font, color, width);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    let shown = crate::views::shown_text(&galley);
    resp.widget_info(|| WidgetInfo::labeled(role, true, &shown));
    ui.painter().galley(rect.min, galley, color);
}

/// The artist name, underlined on hover.
fn link(ui: &mut Ui, text: &str, width: f32) -> Response {
    let galley = truncated(
        ui,
        text,
        FontId::proportional(ALBUM_ARTIST_SIZE),
        TEXT,
        width,
    );
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, text));
    if resp.hovered() {
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            Stroke::new(TEXT_LINE_WIDTH, TEXT),
        );
    }
    ui.painter().galley(rect.min, galley, TEXT);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// "2002 · 13 tracks · 48:46" and the format chip.
fn facts(ui: &mut Ui, data: &PageData) {
    let album = data.album;
    let n = data.tracks.len();
    let mut parts = Vec::new();
    if let Some(y) = album.year {
        parts.push(y.to_string());
    }
    parts.push(crate::views::count(n, "track", "tracks"));
    parts.push(duration(album.duration));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ALBUM_FACT_SPACING;
        let font = FontId::proportional(ALBUM_FACTS_SIZE);
        for (i, part) in parts.iter().enumerate() {
            if i > 0 {
                ui.label(egui::RichText::new("·").font(font.clone()).color(TEXT_2));
            }
            ui.label(egui::RichText::new(part).font(font.clone()).color(TEXT_2));
        }
        ui.label(egui::RichText::new("·").font(font).color(TEXT_2));
        let chip = ui.painter().layout_no_wrap(
            album.format_summary.clone(),
            FontId::monospace(FORMAT_CHIP_SIZE),
            TEXT_2,
        );
        let size = chip.size() + 2.0 * FORMAT_CHIP_PADDING;
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(TAG_RADIUS),
            Stroke::new(BORDER_WIDTH, FORMAT_CHIP_OUTLINE),
            StrokeKind::Inside,
        );
        text_at(ui, rect.min + FORMAT_CHIP_PADDING, chip);
    });
}

/// The white pill that plays the album from its first track.
fn play_button(ui: &mut Ui) -> Response {
    let label = ui.painter().layout_no_wrap(
        "Play".into(),
        FontId::new(PLAY_BUTTON_SIZE, semibold()),
        TEXT_ON_PRIMARY,
    );
    let width = ALBUM_PLAY_PADDING + PLAY_TEXT_X + label.size().x + ALBUM_PLAY_PADDING;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, PLAY_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Play album"));
    let p = ui.painter();
    let fill = white_fill(resp.hovered());
    p.rect_filled(rect, PLAY_HEIGHT / 2.0, fill);
    let cy = rect.center().y;
    let x = rect.left() + ALBUM_PLAY_PADDING;
    let at = Pos2::new(x, cy);
    p.add(Shape::convex_polygon(
        PLAY_TRIANGLE.iter().map(|&v| at + v).collect(),
        TEXT_ON_PRIMARY,
        Stroke::NONE,
    ));
    p.galley(
        Pos2::new(x + PLAY_TEXT_X, cy - label.size().y / 2.0),
        label,
        TEXT_ON_PRIMARY,
    );
    resp
}

fn tracklist(ui: &mut Ui, data: &PageData) -> Option<PageAction> {
    let mut action = None;
    let multi_disc = data
        .tracks
        .first()
        .is_some_and(|first| data.tracks.iter().any(|t| t.disc != first.disc));
    column_header(ui);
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
        if let Some(a) = context_menu::row(&resp, &list, &shown, i, data.selection, spec) {
            action = Some(PageAction::Row(a));
        }
    }
    action
}

/// "#  TITLE  FORMAT  TIME" over a divider.
fn column_header(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), COLUMN_HEADER_HEIGHT),
        Sense::hover(),
    );
    let p = ui.painter();
    let font = FontId::new(COLUMN_HEADER_SIZE, semibold());
    let cy = rect.center().y;
    let dur_right = rect.right() - ROW_INSET;
    let fmt_left = dur_right - DURATION_W - FORMAT_W;
    for (x, align, text) in [
        (
            rect.left() + NUMBER_W - TRACK_ROW_NUMBER_GAP,
            Align2::RIGHT_CENTER,
            "#",
        ),
        (
            rect.left() + NUMBER_W + TRACK_ROW_NUMBER_GAP,
            Align2::LEFT_CENTER,
            "TITLE",
        ),
        (fmt_left, Align2::LEFT_CENTER, "FORMAT"),
        (dur_right, Align2::RIGHT_CENTER, "TIME"),
    ] {
        p.text(Pos2::new(x, cy), align, text, font.clone(), TEXT_3);
    }
    p.hline(
        rect.x_range(),
        rect.bottom() - RULE_WIDTH / 2.0,
        Stroke::new(RULE_WIDTH, BORDER),
    );
    ui.add_space(ALBUM_COLUMN_HEADER_GAP);
}

fn track_row(ui: &mut Ui, data: &PageData, t: &Track, selected: bool) -> Response {
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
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

    let p = ui.painter();
    let playing = data.playing == Some(t.path.as_path());
    if selected {
        p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), SELECTED);
    } else if resp.hovered() || playing {
        p.rect_filled(rect, CornerRadius::same(LIST_ROW_RADIUS), HOVER);
    }
    let cy = rect.center().y;
    let mono = FontId::monospace(TRACK_ROW_MONO_SIZE);
    let number = if playing {
        "▶".to_owned()
    } else if t.number > 0 {
        t.number.to_string()
    } else {
        String::new()
    };
    let num_x = rect.left() + NUMBER_W - TRACK_ROW_NUMBER_GAP;
    p.text(
        Pos2::new(num_x, cy),
        Align2::RIGHT_CENTER,
        number,
        mono.clone(),
        if playing { TEXT } else { TEXT_3 },
    );

    let (title_color, format_color) = if unsupported.is_some() {
        (TEXT_3, TEXT_3)
    } else {
        (TEXT, TEXT_2)
    };
    let mut x = rect.left() + NUMBER_W + TRACK_ROW_NUMBER_GAP;
    if error.is_some() {
        paint_warning(p, Pos2::new(x + WARNING_X, cy));
        x += ICON_W;
    }
    let dur_right = rect.right() - ROW_INSET;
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

/// A small outlined warning triangle with an exclamation mark, centered on `c`.
fn paint_warning(p: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(WARNING_STROKE, TEXT);
    let pts = WARNING_TRIANGLE.iter().map(|&v| c + v).collect();
    p.add(Shape::closed_line(pts, stroke));
    p.line_segment([c + WARNING_BAR[0], c + WARNING_BAR[1]], stroke);
    p.circle_filled(c + WARNING_DOT, MARK_DOT_RADIUS, TEXT);
}
