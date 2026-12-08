//! Artist tiles: a mosaic of up to four of the artist's newest covers, the name, and
//! their albums and tracks counted.

use egui::vec2;
use egui::{CornerRadius, FontId, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::{AlbumId, ArtistId};
use crate::state::artists::ArtistTile;
use crate::state::size_class::SizeClass;
use crate::theme::ARTIST_ROW_GAP;
use crate::theme::{ALBUM_TILE_HOVER, BORDER_WIDTH, paint_focus_ring};
use crate::theme::{
    ART_RADIUS, ARTIST_TILE_ALBUMS_SIZE, ARTIST_TILE_NAME_SIZE, HEADING_GAP, TEXT, TEXT_2, semibold,
};
use crate::theme::{ARTIST_CAPTION_GAP, ARTIST_CAPTION_LINE_GAP};
use crate::theme::{ARTIST_MOSAIC_GAP, ARTIST_MOSAIC_GROUND};
use crate::views::albums::{GridSizes, grid};
use crate::views::{count, heading, paint_art_rounded, paint_mosaic_cells, shadow, truncated};

/// Name and count lines under the mosaic.
const CAPTION: f32 = 44.0;
/// Tile side in the one-row strip on the search page.
const ROW_TILE: f32 = 140.0;

/// What the Artists page draws.
pub struct ArtistsData<'a> {
    pub tiles: &'a [ArtistTile],
    /// The window's size class.
    pub size_class: SizeClass,
}

/// The Artists page: its heading and the grid, scrolled to `restore` if given. Returns
/// the artist clicked and the scroll offset.
pub fn page(
    ui: &mut Ui,
    data: &ArtistsData,
    art: &mut ArtLoader,
    restore: Option<f32>,
) -> (Option<ArtistId>, f32) {
    heading(
        ui,
        "Artists",
        Some(&count(data.tiles.len(), "artist", "artists")),
    );
    ui.add_space(HEADING_GAP);
    show(ui, data.tiles, art, restore)
}

/// The artists grid; returns the artist clicked and the scroll offset.
pub fn show(
    ui: &mut Ui,
    tiles: &[ArtistTile],
    art: &mut ArtLoader,
    restore: Option<f32>,
) -> (Option<ArtistId>, f32) {
    let sizes = GridSizes::fluid(ui.ctx().content_rect().width());
    grid(
        ui,
        "artists",
        tiles.len(),
        CAPTION,
        sizes,
        restore,
        |ui, i, side| tile_widget(ui, &tiles[i], art, side).then_some(tiles[i].id),
    )
}

/// One row of tiles that scrolls sideways, for the search page.
pub fn row(ui: &mut Ui, tiles: &[ArtistTile], art: &mut ArtLoader) -> Option<ArtistId> {
    let mut clicked = None;
    egui::ScrollArea::horizontal()
        .id_salt("artist_row")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ARTIST_ROW_GAP;
                for t in tiles {
                    if tile_widget(ui, t, art, ROW_TILE) {
                        clicked = Some(t.id);
                    }
                }
            });
        });
    clicked
}

fn tile_widget(ui: &mut Ui, t: &ArtistTile, art: &mut ArtLoader, side: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(side, side + CAPTION), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &t.name));
    if !ui.is_rect_visible(rect) {
        return resp.clicked();
    }
    let square = Rect::from_min_size(rect.min, vec2(side, side));
    shadow(ui.painter(), square, ART_RADIUS);
    paint_mosaic(ui, art, square, &t.covers, &t.name);
    let p = ui.painter();
    if resp.hovered() {
        p.rect_stroke(
            square,
            CornerRadius::same(ART_RADIUS),
            Stroke::new(BORDER_WIDTH, ALBUM_TILE_HOVER),
            StrokeKind::Inside,
        );
    }
    if resp.has_focus() {
        paint_focus_ring(p, square, ART_RADIUS);
    }
    let name = truncated(
        ui,
        &t.name,
        FontId::new(ARTIST_TILE_NAME_SIZE, semibold()),
        TEXT,
        side,
    );
    let counts = format!(
        "{} · {}",
        count(t.albums, "album", "albums"),
        count(t.tracks, "track", "tracks")
    );
    let counts = truncated(
        ui,
        &counts,
        FontId::proportional(ARTIST_TILE_ALBUMS_SIZE),
        TEXT_2,
        side,
    );
    let y = square.bottom() + ARTIST_CAPTION_GAP;
    let name_h = name.size().y;
    let p = ui.painter();
    p.galley(Pos2::new(rect.left(), y), name, TEXT);
    p.galley(
        Pos2::new(rect.left(), y + name_h + ARTIST_CAPTION_LINE_GAP),
        counts,
        TEXT_2,
    );
    resp.clicked()
}

/// Up to four covers in `rect`, laid out as a playlist's are. With
/// none, a grey tile with `name`'s initials.
pub(crate) fn paint_mosaic(
    ui: &Ui,
    art: &mut ArtLoader,
    rect: Rect,
    covers: &[AlbumId],
    name: &str,
) {
    let p = ui.painter();
    if covers.is_empty() {
        paint_art_rounded(p, rect, &ArtState::Missing, name, ART_RADIUS);
        return;
    }
    let states: Vec<ArtState> = covers
        .iter()
        .map(|&album| art.texture(ui.ctx(), album, ArtKind::Thumb))
        .collect();
    paint_mosaic_cells(
        p,
        rect,
        &states,
        name,
        ART_RADIUS,
        (ARTIST_MOSAIC_GAP, ARTIST_MOSAIC_GROUND),
    );
}
