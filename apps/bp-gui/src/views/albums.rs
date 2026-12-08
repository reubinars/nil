//! The album grid: virtualized rows of square art tiles that fill the width, and the
//! empty state shown before any music folder is set.

use egui::{
    CornerRadius, FontId, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

use crate::art::{ArtKind, ArtLoader};
use crate::backend::{Album, AlbumId};
use crate::fmt::format_tag;
use crate::state::size_class::SizeClass;
use crate::theme::BORDER_WIDTH;
use crate::theme::{ALBUM_CAPTION_GAP, ALBUM_CAPTION_LINE_GAP, ALBUM_TAG_GAP, ALBUM_TAG_PADDING};
use crate::theme::{
    ALBUM_TAG_OUTLINE, ALBUM_TAG_SIZE, ALBUM_TILE_ARTIST_SIZE, ALBUM_TILE_HOVER,
    ALBUM_TILE_TITLE_SIZE, ART_RADIUS, EMPTY_LIBRARY_BUTTON_SIZE, EMPTY_LIBRARY_TITLE_SIZE,
    HEADING_GAP, TAG_RADIUS, TEXT, TEXT_2, TEXT_ON_PRIMARY, semibold,
};
use crate::theme::{ALBUM_TILE_GAP, ALBUM_TILE_ROW_GAP, EMPTY_LIBRARY_BUTTON_GAP};
use crate::theme::{gap_x, gap_y, tile_size};
use crate::views::context_menu::{self, MenuAction, MenuPlace, MenuSpec};
use crate::views::cover_flight::{self, Landing};
use crate::views::{count, heading, paint_art_rounded, shadow, text_at, truncated};

/// Title and artist lines under the art.
pub(crate) const CAPTION: f32 = 44.0;
/// Smallest tile side of the fixed grids; tiles grow from it to fill the row.
pub const TILE_TARGET: f32 = 190.0;
/// The empty page's text sits this far above the middle.
const EMPTY_LIFT: f32 = 60.0;
/// The size of the empty page's "Add music folder" button.
const ADD_FOLDER_WIDTH: f32 = 180.0;
const ADD_FOLDER_HEIGHT: f32 = 44.0;
/// The format tag's outline sits this far below the caption's top.
const TAG_TOP: f32 = 1.0;
/// The format tag's text, below the caption's top.
const TAG_TEXT_TOP: f32 = TAG_TOP + ALBUM_TAG_PADDING.y;

/// A grid's tile and gap sizes.
#[derive(Clone, Copy)]
pub struct GridSizes {
    /// The smallest tile side; tiles grow from it to fill the row.
    pub tile: f32,
    /// Space between tiles across a row.
    pub gap_x: f32,
    /// Space between rows.
    pub gap_y: f32,
}

impl GridSizes {
    /// Fixed sizes, for the grids not yet fluid.
    pub const FIXED: GridSizes = GridSizes {
        tile: TILE_TARGET,
        gap_x: ALBUM_TILE_GAP,
        gap_y: ALBUM_TILE_ROW_GAP,
    };

    /// Sizes that follow a window `window_width` points wide.
    pub fn fluid(window_width: f32) -> GridSizes {
        GridSizes {
            tile: tile_size(window_width),
            gap_x: gap_x(window_width),
            gap_y: gap_y(window_width),
        }
    }
}

/// Tiles per row for an available width, `gap` apart.
pub fn columns(width: f32, tile: f32, gap: f32) -> usize {
    ((width / (tile + gap)).floor() as usize).max(1)
}

/// Columns and tile side for `width` at the fixed sizes.
pub fn layout(width: f32) -> (usize, f32) {
    layout_with(width, GridSizes::FIXED)
}

/// Columns and tile side for `width`: as many tiles of the smallest side as fit,
/// widened so the row spans the whole width.
pub fn layout_with(width: f32, sizes: GridSizes) -> (usize, f32) {
    let gap = sizes.gap_x;
    let cols = columns(width + gap, sizes.tile, gap);
    let tile = ((width - gap * (cols - 1) as f32) / cols as f32).floor();
    (cols, tile.max(1.0))
}

/// What a grid page of albums (Home, Albums or an artist) draws.
pub struct AlbumGridData<'a> {
    pub title: String,
    /// Whether the heading shows the album count; Home's does not.
    pub show_count: bool,
    pub albums: &'a [Album],
    /// Playlist names for the tile menu's "Add to playlist".
    pub playlists: &'a [String],
    /// An output device is selected and present.
    pub device_ready: bool,
    /// The window's size class.
    pub size_class: SizeClass,
}

/// A grid page of albums: its heading and the grid, scrolled to `restore` if given.
/// Returns what a tile reported and the scroll offset.
pub fn grid_page(
    ui: &mut Ui,
    data: &AlbumGridData,
    art: &mut ArtLoader,
    restore: Option<f32>,
) -> (Option<TileAction>, f32) {
    let sub = data
        .show_count
        .then(|| count(data.albums.len(), "album", "albums"));
    heading(ui, &data.title, sub.as_deref());
    ui.add_space(HEADING_GAP);
    let menu = TileMenu {
        playlists: data.playlists,
        device_ready: data.device_ready,
    };
    show(ui, data.albums, art, restore, menu)
}

/// What an album tile reports.
pub enum TileAction {
    /// The tile was clicked: open the album.
    Open(AlbumId),
    /// A choice was made in the tile's right-click menu.
    Menu(AlbumId, MenuAction),
}

/// What an album tile's menu needs.
#[derive(Clone, Copy)]
pub struct TileMenu<'a> {
    pub playlists: &'a [String],
    pub device_ready: bool,
}

/// A virtualized grid of `count` tiles `caption` px taller than wide, scrolled to
/// `restore` if given. `tile` paints item `i` at side `side` and returns what it
/// reported, if anything. Returns that and the scroll offset.
pub(crate) fn grid<T>(
    ui: &mut Ui,
    id: &str,
    count: usize,
    caption: f32,
    sizes: GridSizes,
    restore: Option<f32>,
    mut tile: impl FnMut(&mut Ui, usize, f32) -> Option<T>,
) -> (Option<T>, f32) {
    let mut clicked = None;
    let (cols, side) = layout_with(ui.available_width(), sizes);
    let rows = count.div_ceil(cols);
    // One empty row at the end lets the last real row scroll clear of the floating bar.
    let total_rows = if count == 0 { 0 } else { rows + 1 };
    ui.spacing_mut().item_spacing = vec2(sizes.gap_x, sizes.gap_y);
    let mut area = egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false]);
    if let Some(y) = restore {
        area = area.vertical_scroll_offset(y);
    }
    let out = area.show_rows(ui, side + caption, total_rows, |ui, range| {
        for r in range.filter(|&r| r < rows) {
            ui.horizontal(|ui| {
                for i in (r * cols)..((r + 1) * cols).min(count) {
                    if let Some(reported) = tile(ui, i, side) {
                        clicked = Some(reported);
                    }
                }
            });
        }
    });
    (clicked, out.state.clamped_offset().y)
}

/// Shows the album grid; returns what a tile reported and the scroll offset.
pub fn show(
    ui: &mut Ui,
    albums: &[Album],
    art: &mut ArtLoader,
    restore: Option<f32>,
    menu: TileMenu,
) -> (Option<TileAction>, f32) {
    let sizes = GridSizes::fluid(ui.ctx().content_rect().width());
    grid(
        ui,
        "grid",
        albums.len(),
        CAPTION,
        sizes,
        restore,
        |ui, i, side| tile_widget(ui, &albums[i], art, side, menu),
    )
}

/// One album tile; returns a click or a menu choice.
pub(crate) fn tile_widget(
    ui: &mut Ui,
    album: &Album,
    art: &mut ArtLoader,
    tile: f32,
    menu: TileMenu,
) -> Option<TileAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(tile, tile + CAPTION), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &album.title));
    let spec = MenuSpec {
        place: MenuPlace::Album,
        count: 1,
        playlists: menu.playlists,
        exclude: None,
        device_ready: menu.device_ready,
    };
    let chosen = context_menu::popup(&resp)
        .show(|ui| context_menu::show(ui, &spec))
        .and_then(|r| r.inner);
    let art_rect = Rect::from_min_size(rect.min, vec2(tile, tile));
    let reported = match chosen {
        Some(action) => Some(TileAction::Menu(album.id, action)),
        None => resp.clicked().then(|| {
            cover_flight::fly(ui.ctx(), Landing::AlbumPage, album.id, art_rect);
            TileAction::Open(album.id)
        }),
    };
    if !ui.is_rect_visible(rect) {
        return reported;
    }
    let state = art.texture(ui.ctx(), album.id, ArtKind::Thumb);
    {
        let p = ui.painter();
        shadow(p, art_rect, ART_RADIUS);
        paint_art_rounded(p, art_rect, &state, &album.title, ART_RADIUS);
        if resp.hovered() {
            p.rect_stroke(
                art_rect,
                CornerRadius::same(ART_RADIUS),
                Stroke::new(BORDER_WIDTH, ALBUM_TILE_HOVER),
                StrokeKind::Inside,
            );
        }
    }
    // The format tag sits at the caption's right; title and artist fill the rest.
    let tag = ui.painter().layout_no_wrap(
        format_tag(&album.format_summary),
        FontId::monospace(ALBUM_TAG_SIZE),
        TEXT_2,
    );
    let tag_w = tag.size().x + 2.0 * ALBUM_TAG_PADDING.x;
    let y = art_rect.bottom() + ALBUM_CAPTION_GAP;
    let tag_pos = Pos2::new(rect.right() - tag_w + ALBUM_TAG_PADDING.x, y + TAG_TEXT_TOP);
    let outline = Rect::from_min_size(
        tag_pos - ALBUM_TAG_PADDING,
        vec2(tag_w, tag.size().y + 2.0 * ALBUM_TAG_PADDING.y),
    );
    ui.painter().rect_stroke(
        outline,
        CornerRadius::same(TAG_RADIUS),
        Stroke::new(BORDER_WIDTH, ALBUM_TAG_OUTLINE),
        StrokeKind::Inside,
    );
    // A child ui keeps the tag's label from moving the row's cursor into the gap.
    text_at(
        &mut ui.new_child(egui::UiBuilder::new().max_rect(rect)),
        tag_pos,
        tag,
    );
    let text_w = (tile - tag_w - ALBUM_TAG_GAP).max(0.0);
    let title = truncated(
        ui,
        &album.title,
        FontId::new(ALBUM_TILE_TITLE_SIZE, semibold()),
        TEXT,
        text_w,
    );
    let artist = truncated(
        ui,
        &album.artist,
        FontId::proportional(ALBUM_TILE_ARTIST_SIZE),
        TEXT_2,
        text_w,
    );
    let title_h = title.size().y;
    let p = ui.painter();
    p.galley(Pos2::new(rect.left(), y), title, TEXT);
    p.galley(
        Pos2::new(rect.left(), y + title_h + ALBUM_CAPTION_LINE_GAP),
        artist,
        TEXT_2,
    );
    reported
}

/// The page shown before any music folder is set; returns whether "Add music folder"
/// was clicked.
pub fn empty(ui: &mut Ui) -> bool {
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() / 2.0 - EMPTY_LIFT).max(0.0));
        ui.label(
            egui::RichText::new("No music folders yet")
                .size(EMPTY_LIBRARY_TITLE_SIZE)
                .family(semibold())
                .color(TEXT),
        );
        ui.add_space(EMPTY_LIBRARY_BUTTON_GAP);
        let button = egui::Button::new(
            egui::RichText::new("Add music folder")
                .size(EMPTY_LIBRARY_BUTTON_SIZE)
                .family(semibold())
                .color(TEXT_ON_PRIMARY),
        )
        .fill(TEXT)
        .corner_radius(ADD_FOLDER_HEIGHT / 2.0)
        .min_size(vec2(ADD_FOLDER_WIDTH, ADD_FOLDER_HEIGHT));
        clicked = ui.add(button).clicked();
    });
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_layout_fills_the_row() {
        for width in [150.0, 500.0, 1000.0, 1050.0, 1063.0] {
            let (cols, tile) = layout(width);
            let used = cols as f32 * tile + (cols - 1) as f32 * ALBUM_TILE_GAP;
            assert!(used <= width, "{width}: {used}");
            assert!(used > width - cols as f32, "{width}: {used}");
            if width >= TILE_TARGET {
                assert!(
                    (TILE_TARGET..TILE_TARGET * 2.0).contains(&tile),
                    "{width}: {tile}"
                );
            }
        }
        // 5 × 190 + 4 × 20 = 1030 fits in 1030.
        assert_eq!(layout(1030.0).0, 5);
    }

    #[test]
    fn columns_fill_width_with_at_least_one() {
        assert_eq!(columns(1000.0, 160.0, 20.0), 5);
        assert_eq!(columns(100.0, 160.0, 20.0), 1);
        assert_eq!(columns(180.0 * 3.0, 160.0, 20.0), 3);
    }
}
