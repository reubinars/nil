//! egui views. They read state and return actions; `app` applies them.

pub mod album_page;
pub mod albums;
pub mod art_row;
pub mod artist_page;
pub mod artists;
pub mod bar;
pub mod context_menu;
pub mod cover_flight;
pub mod device_list;
pub mod dialog;
pub mod file_info;
pub mod home;
pub mod icons;
pub mod name_dialog;
pub mod now_playing;
pub mod panel;
pub mod playlists;
pub mod search;
pub mod settings;
pub mod spectrum;
pub mod suggestions;
pub mod toast;
pub mod top_bar;
pub mod track_list;
pub mod window_controls;
pub mod wordmark;

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Color32, CornerRadius, FontId, Galley, Painter, Pos2, Rect, Response, Role, Sense, Ui,
    Vec2, WidgetInfo,
};
use egui::{pos2, vec2};

use crate::art::ArtState;
use crate::fmt::initials;
use crate::theme::PAGE_COUNT_GAP;
use crate::theme::SWITCH_LABEL_GAP;
use crate::theme::{
    ART_PLACEHOLDER, PAGE_COUNT_SIZE, SHADOW, SHADOW_GROWS, SHADOW_OFFSET, SWITCH_LABEL_SIZE, TEXT,
    TEXT_2, UNTINTED,
};
use egui::epaint::CornerRadiusF32;

/// A switch's track.
const SWITCH_TRACK: Vec2 = egui::vec2(30.0, 16.0);
/// A switch's knob, and its inset from the track's end.
const KNOB_RADIUS: f32 = 6.0;
const KNOB_INSET: f32 = 2.0;
/// Where a page count's centre sits down the title's height: on its lower third, so
/// the baselines roughly align.
const COUNT_CENTRE: f32 = 0.72;
/// Art initials' font size, as a share of the art's width.
const INITIALS_SCALE: f32 = 0.28;
/// The middle and the far edge of a texture, in its 0…1 coordinates.
const UV_MIDDLE: f32 = 0.5;
const UV_END: f32 = 1.0;

/// Single-line text cut with an ellipsis at `width`.
pub(crate) fn truncated(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

/// The text as shown, ellipsis included.
pub(crate) fn shown_text(galley: &Galley) -> String {
    galley.rows.iter().map(|r| r.text()).collect()
}

/// Paints `galley` at `pos` as a label whose accessible text is what is shown.
pub(crate) fn text_at(ui: &mut Ui, pos: Pos2, galley: Arc<Galley>) -> Response {
    let rect = Rect::from_min_size(pos, galley.size());
    let resp = ui.allocate_rect(rect, Sense::hover());
    let text = shown_text(&galley);
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
    ui.painter().galley(pos, galley, Color32::PLACEHOLDER);
    resp
}

/// A page heading: the title in 40 px bold, cut with an ellipsis so the count beside it
/// always shows.
pub(crate) fn heading(ui: &mut Ui, title: &str, count: Option<&str>) {
    let count_g = count.map(|c| {
        ui.painter().layout_no_wrap(
            c.to_owned(),
            FontId::proportional(PAGE_COUNT_SIZE),
            crate::theme::TEXT_3,
        )
    });
    let count_w = count_g
        .as_ref()
        .map_or(0.0, |g| g.size().x + PAGE_COUNT_GAP);
    let width = ui.available_width();
    let title_g = truncated(
        ui,
        title,
        FontId::new(
            crate::theme::title_size(ui.ctx().content_rect().width()),
            crate::theme::bold(),
        ),
        crate::theme::TEXT,
        (width - count_w).max(0.0),
    );
    let height = title_g.size().y;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let shown = shown_text(&title_g);
    let label = match count {
        Some(c) => format!("{shown} {c}"),
        None => shown,
    };
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &label));
    let p = ui.painter();
    let title_w = title_g.size().x;
    p.galley(rect.left_top(), title_g, Color32::PLACEHOLDER);
    if let Some(g) = count_g {
        let y = rect.top() + height * COUNT_CENTRE - g.size().y / 2.0;
        p.galley(
            Pos2::new(rect.left() + title_w + PAGE_COUNT_GAP, y),
            g,
            Color32::PLACEHOLDER,
        );
    }
}

/// An on/off switch with `label` to its right; a click anywhere on it flips `on`.
/// On: a light track with a dark knob; off: a dark track with a grey knob.
pub(crate) fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let track = SWITCH_TRACK;
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(SWITCH_LABEL_SIZE),
        TEXT,
    );
    let size = egui::vec2(
        track.x + SWITCH_LABEL_GAP + galley.size().x,
        track.y.max(galley.size().y),
    );
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let checked = *on;
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), checked, label));
    if ui.is_rect_visible(rect) {
        let t = Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - track.y / 2.0),
            track,
        );
        let (fill, knob_fill) = if checked {
            (TEXT, crate::theme::WINDOW)
        } else {
            (crate::theme::HOVER, TEXT_2)
        };
        let p = ui.painter();
        // Half the track's height, so its ends are round.
        p.rect_filled(t, track.y / 2.0, fill);
        let r = KNOB_RADIUS;
        let x = if checked {
            t.right() - KNOB_INSET - r
        } else {
            t.left() + KNOB_INSET + r
        };
        p.circle_filled(Pos2::new(x, t.center().y), r, knob_fill);
        let y = rect.center().y - galley.size().y / 2.0;
        p.galley(Pos2::new(t.right() + SWITCH_LABEL_GAP, y), galley, TEXT);
    }
    resp
}

/// "1 album", "3 albums".
pub(crate) fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `rect` filled with a vertical gradient from `top` to `bottom`.
pub(crate) fn gradient_rect(p: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(mesh);
}

/// A soft drop shadow under `rect`.
pub(crate) fn shadow(p: &Painter, rect: Rect, radius: impl Into<CornerRadius>) {
    let radius = CornerRadiusF32::from(radius.into());
    for (grow, color) in SHADOW_GROWS.into_iter().zip(SHADOW) {
        let r = rect.translate(egui::vec2(0.0, SHADOW_OFFSET)).expand(grow);
        let mut corners = radius;
        corners += grow;
        p.rect_filled(r, corners, color);
    }
}

/// Up to four covers' `states` in `rect` with `radius` outer corners, laid out by
/// [`mosaic_cells`] on `ground`: the line between the cells and its colour. A cover
/// with no art shows `name`'s initials.
pub(crate) fn paint_mosaic_cells(
    p: &Painter,
    rect: Rect,
    states: &[ArtState],
    name: &str,
    radius: u8,
    ground: (f32, Color32),
) {
    let (gap, fill) = ground;
    p.rect_filled(rect, CornerRadius::same(radius), fill);
    for (cell, state) in mosaic_cells(rect, states.len(), gap)
        .into_iter()
        .zip(states)
    {
        paint_art_rounded(p, cell, state, name, cell_corners(cell, rect, radius));
    }
}

/// Where a mosaic of `n` covers puts each in `rect`: one fills it; two sit side by
/// side; of three the first takes the left half and the others stack at the right;
/// four make a grid. Cells are `gap` apart.
fn mosaic_cells(rect: Rect, n: usize, gap: f32) -> Vec<Rect> {
    let half_w = (rect.width() - gap) / 2.0;
    let half_h = (rect.height() - gap) / 2.0;
    let left = Rect::from_min_size(rect.min, vec2(half_w, rect.height()));
    let right = Rect::from_min_max(pos2(rect.right() - half_w, rect.top()), rect.max);
    let top = |r: Rect| Rect::from_min_size(r.min, vec2(r.width(), half_h));
    let bottom = |r: Rect| Rect::from_min_max(pos2(r.left(), r.bottom() - half_h), r.max);
    match n {
        0 | 1 => vec![rect],
        2 => vec![left, right],
        3 => vec![left, top(right), bottom(right)],
        _ => vec![top(left), top(right), bottom(left), bottom(right)],
    }
}

/// The corners of `cell` that are corners of `rect` take `radius`; the rest are square.
fn cell_corners(cell: Rect, rect: Rect, radius: u8) -> CornerRadius {
    let left = cell.left() <= rect.left();
    let right = cell.right() >= rect.right();
    let top = cell.top() <= rect.top();
    let bottom = cell.bottom() >= rect.bottom();
    let round = |yes: bool| if yes { radius } else { 0 };
    CornerRadius {
        nw: round(left && top),
        ne: round(right && top),
        sw: round(left && bottom),
        se: round(right && bottom),
    }
}

/// The part of a texture `texture` big that fills an area `area` big with no bars: the
/// shorter side fills it and the longer one is cut evenly at both ends.
pub(crate) fn cover_uv(texture: Vec2, area: Vec2) -> Rect {
    let (w, h) = (texture.x.max(1.0), texture.y.max(1.0));
    let (rw, rh) = (area.x.max(1.0), area.y.max(1.0));
    if w / h > rw / rh {
        let u = (rw / rh) * h / w;
        Rect::from_min_max(
            Pos2::new(UV_MIDDLE - u / 2.0, 0.0),
            Pos2::new(UV_MIDDLE + u / 2.0, UV_END),
        )
    } else {
        let v = (rh / rw) * w / h;
        Rect::from_min_max(
            Pos2::new(0.0, UV_MIDDLE - v / 2.0),
            Pos2::new(UV_END, UV_MIDDLE + v / 2.0),
        )
    }
}

/// Album art cropped to fill `rect` with rounded corners, or a grey tile with the
/// album's initials.
pub(crate) fn paint_art_rounded(
    p: &Painter,
    rect: Rect,
    state: &ArtState,
    title: &str,
    radius: impl Into<CornerRadius>,
) {
    let corner = radius.into();
    match state {
        ArtState::Ready(tex) => {
            let uv = cover_uv(tex.size_vec2(), rect.size());
            p.add(
                egui::epaint::RectShape::filled(rect, corner, UNTINTED).with_texture(tex.id(), uv),
            );
        }
        ArtState::Loading | ArtState::Missing => {
            p.rect_filled(rect, corner, ART_PLACEHOLDER);
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                initials(title),
                FontId::new(rect.width() * INITIALS_SCALE, crate::theme::bold()),
                TEXT_2,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(101.0, 101.0))
    }

    #[test]
    fn a_mosaic_of_three_puts_the_first_cover_on_the_left_half() {
        let cells = mosaic_cells(rect(), 3, 1.0);
        assert_eq!(
            cells,
            [
                Rect::from_min_max(pos2(0.0, 0.0), pos2(50.0, 101.0)),
                Rect::from_min_max(pos2(51.0, 0.0), pos2(101.0, 50.0)),
                Rect::from_min_max(pos2(51.0, 51.0), pos2(101.0, 101.0)),
            ]
        );
    }

    #[test]
    fn only_the_mosaics_outer_corners_are_round() {
        let cells = mosaic_cells(rect(), 4, 1.0);
        let corners: Vec<CornerRadius> =
            cells.iter().map(|&c| cell_corners(c, rect(), 8)).collect();
        let round = |nw, ne, sw, se| CornerRadius { nw, ne, sw, se };
        assert_eq!(
            corners,
            [
                round(8, 0, 0, 0),
                round(0, 8, 0, 0),
                round(0, 0, 8, 0),
                round(0, 0, 0, 8),
            ]
        );
    }
}
