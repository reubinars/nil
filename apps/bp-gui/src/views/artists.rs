//! Artist tiles: the artist's first cover cropped to a circle, the name and an album count.

use egui::{FontId, Pos2, Rect, Role, Sense, Stroke, Ui, WidgetInfo, vec2};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::ArtistId;
use crate::state::artists::ArtistTile;
use crate::theme::ARTIST_ROW_GAP;
use crate::theme::BORDER_WIDTH;
use crate::theme::{ARTIST_CAPTION_GAP, ARTIST_CAPTION_LINE_GAP};
use crate::theme::{
    ARTIST_TILE_ALBUMS_SIZE, ARTIST_TILE_NAME_SIZE, HEADING_GAP, TEXT, TEXT_2, semibold,
};
use crate::views::albums::grid;
use crate::views::{count, heading, paint_art_rounded, shadow, truncated};

/// How far the hover ring sits inside an artist's circle: half its stroke.
const HOVER_RING_INSET: f32 = 0.5;

/// Name and count lines under the circle.
const CAPTION: f32 = 48.0;
/// Tile side in the one-row strip on the search page.
const ROW_TILE: f32 = 140.0;

/// What the Artists page draws.
pub struct ArtistsData<'a> {
    pub tiles: &'a [ArtistTile],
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
    let (clicked, scroll) = grid(
        ui,
        "artists",
        tiles.len(),
        CAPTION,
        restore,
        |ui, i, side| tile_widget(ui, &tiles[i], art, side).then_some(tiles[i].id),
    );
    (clicked, scroll)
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
    let circle = Rect::from_min_size(rect.min, vec2(side, side));
    let state = match t.cover {
        Some(album) => art.texture(ui.ctx(), album, ArtKind::Thumb),
        None => ArtState::Missing,
    };
    // A whole number of pixels: an odd side's half rounds down.
    let radius = (side / 2.0).floor();
    let p = ui.painter();
    shadow(p, circle, radius);
    paint_art_rounded(p, circle, &state, &t.name, radius);
    if resp.hovered() {
        p.circle_stroke(
            circle.center(),
            radius - HOVER_RING_INSET,
            Stroke::new(BORDER_WIDTH, TEXT),
        );
    }
    let name = truncated(
        ui,
        &t.name,
        FontId::new(ARTIST_TILE_NAME_SIZE, semibold()),
        TEXT,
        side,
    );
    let albums = truncated(
        ui,
        &count(t.albums, "album", "albums"),
        FontId::proportional(ARTIST_TILE_ALBUMS_SIZE),
        TEXT_2,
        side,
    );
    let y = circle.bottom() + ARTIST_CAPTION_GAP;
    let p = ui.painter();
    let name_h = name.size().y;
    p.galley(
        Pos2::new(rect.center().x - name.size().x / 2.0, y),
        name,
        TEXT,
    );
    p.galley(
        Pos2::new(
            rect.center().x - albums.size().x / 2.0,
            y + name_h + ARTIST_CAPTION_LINE_GAP,
        ),
        albums,
        TEXT_2,
    );
    resp.clicked()
}
