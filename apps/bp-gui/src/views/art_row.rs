//! A track row with its album's thumbnail, as the Now Playing queue draws it. Plugin
//! track lists use it too, so the two cannot drift apart.

use egui::{CornerRadius, FontId, Pos2, Rect, Ui, Vec2};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::Album;
use crate::theme::{
    ART_ROW_CURRENT, ART_ROW_DIM_ART, ART_ROW_HOVER, ART_ROW_SECONDARY_SIZE, ART_ROW_TIME_SIZE,
    ART_ROW_TITLE, ART_ROW_TITLE_SIZE, SELECTED, TEXT_DIM, semibold,
};
use crate::theme::{ART_ROW_LINE_GAP, ART_ROW_PADDING, ART_ROW_THUMB_GAP};
use crate::theme::{ART_ROW_RADIUS, ART_ROW_THUMB_RADIUS};
use crate::views::{paint_art_rounded, truncated};

pub const ROW_H: f32 = 50.0;
/// The side of a row's art.
const THUMB_SIDE: f32 = 36.0;
/// The width kept for the duration at the row's right.
const TIME_W: f32 = 56.0;

pub struct ArtRow<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    /// Drawn right-aligned in mono; empty draws nothing.
    pub time: &'a str,
    /// The thumbnail's album; without one the row gets the grey placeholder.
    pub album: Option<&'a Album>,
    /// The playing track: filled, with a semibold title.
    pub current: bool,
    pub selected: bool,
    /// Faded, with a darkened thumbnail (played queue rows, missing files).
    pub dim: bool,
}

/// Where a row's "…" button ends on the right: left of the duration.
pub fn more_right(row: Rect) -> f32 {
    row.right() - ART_ROW_PADDING.x - TIME_W
}

/// Paints `r` into `row`. Art loads in the background: the placeholder shows until then.
pub fn paint(ui: &Ui, row: Rect, hovered: bool, r: &ArtRow, art: &mut ArtLoader) {
    let p = ui.painter();
    if r.selected {
        p.rect_filled(row, CornerRadius::same(ART_ROW_RADIUS), SELECTED);
    } else if r.current {
        p.rect_filled(row, CornerRadius::same(ART_ROW_RADIUS), ART_ROW_CURRENT);
    } else if hovered {
        p.rect_filled(row, CornerRadius::same(ART_ROW_RADIUS), ART_ROW_HOVER);
    }
    let alpha = if r.dim { 0.55 } else { 1.0 };
    let th = Rect::from_min_size(row.min + ART_ROW_PADDING, Vec2::splat(THUMB_SIDE));
    match r.album {
        Some(album) => {
            let state = art.texture(ui.ctx(), album.id, ArtKind::Thumb);
            paint_art_rounded(ui.painter(), th, &state, &album.title, ART_ROW_THUMB_RADIUS);
        }
        None => paint_art_rounded(
            ui.painter(),
            th,
            &ArtState::Missing,
            r.title,
            ART_ROW_THUMB_RADIUS,
        ),
    }
    if r.dim {
        ui.painter().rect_filled(
            th,
            CornerRadius::same(ART_ROW_THUMB_RADIUS),
            ART_ROW_DIM_ART,
        );
    }
    let x = th.right() + ART_ROW_THUMB_GAP;
    let w = (row.right() - TIME_W - ART_ROW_PADDING.x - x).max(0.0);
    let font = if r.current {
        FontId::new(ART_ROW_TITLE_SIZE, semibold())
    } else {
        FontId::proportional(ART_ROW_TITLE_SIZE)
    };
    let white = ART_ROW_TITLE.gamma_multiply(alpha);
    let title = truncated(ui, r.title, font, white, w);
    let sub = truncated(
        ui,
        r.artist,
        FontId::proportional(ART_ROW_SECONDARY_SIZE),
        TEXT_DIM.gamma_multiply(alpha),
        w,
    );
    let p = ui.painter();
    let cy = row.center().y;
    p.galley(Pos2::new(x, cy - title.size().y), title, white);
    p.galley(Pos2::new(x, cy + ART_ROW_LINE_GAP), sub, TEXT_DIM);
    if !r.time.is_empty() {
        p.text(
            Pos2::new(row.right() - ART_ROW_PADDING.x, cy),
            egui::Align2::RIGHT_CENTER,
            r.time,
            FontId::monospace(ART_ROW_TIME_SIZE),
            TEXT_DIM.gamma_multiply(alpha),
        );
    }
}
