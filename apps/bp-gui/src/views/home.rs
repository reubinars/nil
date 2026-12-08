//! Home: the lead block ("Spectrum leads": the playing album's art, title and artist,
//! the spectrum with the seek line along its foot, the times and signal path, and the
//! transport centred beneath), then Recently added.

use std::time::Duration;

use egui::{
    CursorIcon, FontId, Id, Pos2, Rect, Response, Role, ScrollArea, Sense, Ui, UiBuilder,
    WidgetInfo, vec2,
};

use crate::art::{ArtKind, ArtLoader};
use crate::backend::Album;
use crate::fmt::duration;
use crate::state::now_playing::NowPlaying;
use crate::theme::{
    HOME_BY, HOME_BY_GAP, HOME_BY_SIZE, HOME_FOOT_GAP, HOME_LEAD_GAP, HOME_LEAD_RADIUS, HOME_PLAY,
    HOME_SECTION_GAP, HOME_SECTION_HEADING_GAP, HOME_SEE_ALL, HOME_SEE_ALL_HOVER,
    HOME_SEE_ALL_SIZE, HOME_SEEK_TRACK, HOME_SIGNAL, HOME_SIGNAL_SIZE, HOME_SKIP, HOME_SKIP_ACTIVE,
    HOME_SKIP_DISABLED, HOME_SPECTRUM_GAP, HOME_SPECTRUM_MAX, HOME_SPECTRUM_MIN, HOME_TIME,
    HOME_TIME_SIZE, HOME_TIMES_GAP, HOME_TITLE, HOME_TRANSPORT_GAP, HOME_TRANSPORT_HOVER,
    HOME_TRANSPORT_SPACING, home_lead_art_side,
};
use crate::theme::{
    SECTION_TITLE_SIZE, TAG_RADIUS, TEXT, bold, display_size, paint_focus_ring, semibold,
};
use crate::views::albums::{
    AlbumGridData, CAPTION, GridSizes, TileAction, TileMenu, layout_with, tile_widget,
};
use crate::views::bar::{Icon, TIME_MAX_W, paint_glyph, seek_id, seek_line};
use crate::views::{paint_art_rounded, shadow, shown_text, text_at, truncated};

/// The seek line's height to the pointer, and the line's at rest; it is drawn along
/// the middle.
const SEEK_HIT_H: f32 = 12.0;
const SEEK_REST_H: f32 = 2.0;
/// Play/pause's side, and Previous's and Next's.
const PLAY_SIDE: f32 = 60.0;
const SKIP_SIDE: f32 = 44.0;
/// The glyphs' scale over their Now Playing size.
const PLAY_GLYPH_SCALE: f32 = 2.25;
const SKIP_GLYPH_SCALE: f32 = 1.5;

/// What Home draws: the lead block, if anything is playing or was played, then
/// Recently added.
pub struct HomeData<'a> {
    pub lead: Option<LeadData<'a>>,
    pub grid: AlbumGridData<'a>,
}

/// What Home's lead block draws.
pub struct LeadData<'a> {
    /// The playing track's album, or the album played last when nothing is loaded.
    pub album: Album,
    pub np: &'a NowPlaying,
    /// A track is loaded: the lead is the player. Otherwise it shows the album played
    /// last, and Play starts it.
    pub loaded: bool,
    /// The track's way to the output; `None` when nothing is loaded.
    pub signal: Option<String>,
    /// Spectrum levels while a track is loaded.
    pub spectrum: Option<&'a [f32]>,
}

/// What Home reports.
#[derive(Debug, Clone, PartialEq)]
pub enum HomeAction {
    PlayPause,
    Previous,
    Next,
    Seek(Duration),
    /// The lead's art: Now Playing opens.
    OpenNowPlaying,
    /// Recently added's See all: Albums opens.
    SeeAll,
}

/// What Home reported, its scroll offset, and the lead's controls that leave the
/// arrow keys to seeking.
pub struct HomeOutput {
    pub action: Option<HomeAction>,
    pub tile: Option<TileAction>,
    pub scroll: f32,
    pub controls: Vec<Id>,
}

/// Home: the lead block if there is one, then Recently added, scrolled to `restore` if
/// given.
pub fn page(ui: &mut Ui, data: &HomeData, art: &mut ArtLoader, restore: Option<f32>) -> HomeOutput {
    let grid = &data.grid;
    let mut out = HomeOutput {
        action: None,
        tile: None,
        scroll: 0.0,
        controls: Vec::new(),
    };
    let mut area = ScrollArea::vertical()
        .id_salt("home")
        .auto_shrink([false, false]);
    if let Some(y) = restore {
        area = area.vertical_scroll_offset(y);
    }
    let shown = area.show(ui, |ui| {
        if let Some(lead) = &data.lead {
            lead_block(ui, lead, art, &mut out);
            ui.add_space(HOME_SECTION_GAP);
        }
        if section_heading(ui, &grid.title) {
            out.action = Some(HomeAction::SeeAll);
        }
        ui.add_space(HOME_SECTION_HEADING_GAP);
        out.tile = tiles(ui, grid, art);
        ui.add_space(HOME_FOOT_GAP);
    });
    out.scroll = shown.state.clamped_offset().y;
    out
}

/// The art beside the title and the by-line, with the spectrum, the seek line, the
/// times and the signal path, and the transport stacked at the column's foot.
fn lead_block(ui: &mut Ui, d: &LeadData, art: &mut ArtLoader, out: &mut HomeOutput) {
    let width = ui.available_width();
    let side = home_lead_art_side(width).min(width);
    let col_w = (width - side - HOME_LEAD_GAP).max(0.0);
    let np = d.np;
    let item = np.current_item().filter(|_| d.loaded);
    let (title, by) = match item {
        Some(item) => (
            item.title.clone(),
            format!("{} · {}", d.album.artist, d.album.title),
        ),
        None => (d.album.title.clone(), d.album.artist.clone()),
    };
    let window_w = ui.ctx().content_rect().width();
    let title_g = truncated(
        ui,
        &title,
        FontId::new(display_size(window_w), bold()),
        HOME_TITLE,
        col_w,
    );
    let by_g = truncated(ui, &by, FontId::proportional(HOME_BY_SIZE), HOME_BY, col_w);
    let time_font = FontId::monospace(HOME_TIME_SIZE);
    let times_h = ui.fonts_mut(|f| f.row_height(&time_font));
    let text_h = title_g.size().y + HOME_BY_GAP + by_g.size().y;
    let stack = SEEK_HIT_H + HOME_TIMES_GAP + times_h + HOME_TRANSPORT_GAP + PLAY_SIDE;
    let spectrum_h =
        (side - text_h - HOME_SPECTRUM_GAP - stack).clamp(HOME_SPECTRUM_MIN, HOME_SPECTRUM_MAX);
    // Whole pixels, so what follows the block stays on the pixel grid.
    let lead_h = side
        .max(text_h + HOME_SPECTRUM_GAP + spectrum_h + stack)
        .ceil();
    let (rect, region) = ui.allocate_exact_size(vec2(width, lead_h), Sense::hover());
    region.widget_info(|| WidgetInfo::labeled(Role::Region, true, "Now playing"));
    // A child keeps the lead's labels from moving the page's cursor.
    let ui = &mut ui.new_child(UiBuilder::new().id_salt("lead").max_rect(rect));

    let cover = Rect::from_min_size(rect.min, vec2(side, side));
    let state = art.texture(ui.ctx(), d.album.id, ArtKind::Page);
    shadow(ui.painter(), cover, HOME_LEAD_RADIUS);
    paint_art_rounded(
        ui.painter(),
        cover,
        &state,
        &d.album.title,
        HOME_LEAD_RADIUS,
    );
    if item.is_some() {
        let open = ui.interact(
            cover,
            ui.scope_id().with("open_now_playing"),
            Sense::click(),
        );
        open.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Open now playing"));
        if open.has_focus() {
            paint_focus_ring(ui.painter(), cover, HOME_LEAD_RADIUS);
        }
        if open.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            out.action = Some(HomeAction::OpenNowPlaying);
        }
    }

    let left = cover.right() + HOME_LEAD_GAP;
    let col = Rect::from_min_max(Pos2::new(left, rect.top()), rect.max);
    let title_h = title_g.size().y;
    text_at(ui, col.min, title_g);
    text_at(ui, Pos2::new(left, col.top() + title_h + HOME_BY_GAP), by_g);

    // The stack, from the foot up.
    let play_top = col.bottom() - PLAY_SIDE;
    let times_top = play_top - HOME_TRANSPORT_GAP - times_h;
    let seek = Rect::from_min_max(
        Pos2::new(left, times_top - HOME_TIMES_GAP - SEEK_HIT_H),
        Pos2::new(col.right(), times_top - HOME_TIMES_GAP),
    );
    if let Some(item) = item {
        if let Some(levels) = d.spectrum {
            let foot = seek.center().y;
            let bars = Rect::from_min_max(
                Pos2::new(left, foot - spectrum_h),
                Pos2::new(col.right(), foot),
            );
            crate::views::spectrum::show(ui, bars, levels);
        }
        let total = np.duration.unwrap_or(item.duration);
        if let Some(to) = seek_line(ui, seek, np.position, total, HOME_SEEK_TRACK, SEEK_REST_H) {
            out.action = Some(HomeAction::Seek(to));
        }
        out.controls.push(seek_id(ui));
        let pos = truncated(
            ui,
            &duration(np.position),
            time_font.clone(),
            HOME_TIME,
            TIME_MAX_W,
        );
        let end = truncated(ui, &duration(total), time_font, HOME_TIME, TIME_MAX_W);
        let end_w = end.size().x;
        let pos_w = pos.size().x;
        text_at(ui, Pos2::new(left, times_top), pos);
        text_at(ui, Pos2::new(col.right() - end_w, times_top), end);
        if let Some(signal) = &d.signal {
            let room = col.width() - 2.0 * (pos_w.max(end_w) + HOME_TIMES_GAP);
            let g = truncated(
                ui,
                signal,
                FontId::monospace(HOME_SIGNAL_SIZE),
                HOME_SIGNAL,
                room.max(0.0),
            );
            let x = col.center().x - g.size().x / 2.0;
            text_at(ui, Pos2::new(x, times_top), g);
        }
    }

    let cy = play_top + PLAY_SIDE / 2.0;
    let cx = col.center().x;
    let skip_dx = PLAY_SIDE / 2.0 + HOME_TRANSPORT_SPACING + SKIP_SIDE / 2.0;
    let (play_icon, play_label) = if np.is_playing() {
        (Icon::Pause, "Pause")
    } else {
        (Icon::Play, "Play")
    };
    let buttons = [
        (
            cx - skip_dx,
            SKIP_SIDE,
            Icon::Previous,
            "Previous",
            HomeAction::Previous,
        ),
        (cx, PLAY_SIDE, play_icon, play_label, HomeAction::PlayPause),
        (
            cx + skip_dx,
            SKIP_SIDE,
            Icon::Next,
            "Next",
            HomeAction::Next,
        ),
    ];
    for (x, side, icon, label, action) in buttons {
        let rect = Rect::from_center_size(Pos2::new(x, cy), vec2(side, side));
        let primary = matches!(icon, Icon::Play | Icon::Pause);
        let resp = transport_button(ui, rect, icon, label, primary || item.is_some());
        out.controls.push(resp.id);
        if resp.clicked() {
            out.action = Some(action);
        }
    }
}

/// A round transport button: play/pause in white, Previous and Next in grey until the
/// pointer is over them, with a faint circle under the pointer; dimmed when it cannot
/// act.
fn transport_button(ui: &mut Ui, rect: Rect, icon: Icon, label: &str, enabled: bool) -> Response {
    let primary = matches!(icon, Icon::Play | Icon::Pause);
    // One id for Play and Pause, so the button keeps focus as it toggles.
    let id = if primary {
        ui.scope_id().with("play_pause")
    } else {
        ui.scope_id().with(label)
    };
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    if hovered {
        p.circle_filled(rect.center(), rect.width() / 2.0, HOME_TRANSPORT_HOVER);
    }
    let color = match (enabled, primary, hovered) {
        (false, _, _) => HOME_SKIP_DISABLED,
        (true, true, _) => HOME_PLAY,
        (true, false, true) => HOME_SKIP_ACTIVE,
        (true, false, false) => HOME_SKIP,
    };
    let scale = if primary {
        PLAY_GLYPH_SCALE
    } else {
        SKIP_GLYPH_SCALE
    };
    if resp.has_focus() {
        paint_focus_ring(p, rect, rect.width() / 2.0);
    }
    paint_glyph(p, rect.center(), icon, color, scale);
    resp
}

/// The section's title with See all at the row's right end; returns whether See all
/// was clicked.
fn section_heading(ui: &mut Ui, title: &str) -> bool {
    let heading = ui.painter().layout_no_wrap(
        title.to_owned(),
        FontId::new(SECTION_TITLE_SIZE, semibold()),
        TEXT,
    );
    let see_all = ui.painter().layout_no_wrap(
        "See all".to_owned(),
        FontId::proportional(HOME_SEE_ALL_SIZE),
        HOME_SEE_ALL,
    );
    let width = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, heading.size().y.ceil()), Sense::hover());
    let ui = &mut ui.new_child(UiBuilder::new().id_salt("section").max_rect(row));
    let shown = shown_text(&heading);
    let h = ui.allocate_rect(Rect::from_min_size(row.min, heading.size()), Sense::hover());
    h.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &shown));
    ui.painter().galley(row.min, heading, TEXT);

    let link = Rect::from_min_size(
        Pos2::new(
            row.right() - see_all.size().x,
            row.center().y - see_all.size().y / 2.0,
        ),
        see_all.size(),
    );
    let resp = ui.interact(link, ui.scope_id().with("see_all"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, "See all"));
    let color = if resp.hovered() || resp.has_focus() {
        HOME_SEE_ALL_HOVER
    } else {
        HOME_SEE_ALL
    };
    ui.painter()
        .galley_with_override_text_color(link.min, see_all, color);
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), link, TAG_RADIUS);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Recently added's tiles, in rows that fill the width.
fn tiles(ui: &mut Ui, grid: &AlbumGridData, art: &mut ArtLoader) -> Option<TileAction> {
    let sizes = GridSizes::fluid(ui.ctx().content_rect().width());
    let (cols, side) = layout_with(ui.available_width(), sizes);
    let menu = TileMenu {
        playlists: grid.playlists,
        device_ready: grid.device_ready,
    };
    let mut action = None;
    // Whole-pixel gaps: the rows stack in this Ui, so a fractional gap would leave
    // everything after them off the pixel grid.
    ui.spacing_mut().item_spacing = vec2(sizes.gap_x.round(), sizes.gap_y.round());
    let row_size = vec2(ui.available_width(), side + CAPTION);
    for row in grid.albums.chunks(cols) {
        // Rows off screen keep their space but leave no tiles, as on Albums.
        let row_rect = Rect::from_min_size(ui.cursor().min, row_size);
        if !ui.is_rect_visible(row_rect) {
            ui.allocate_space(row_size);
            continue;
        }
        ui.horizontal(|ui| {
            for album in row {
                if let Some(a) = tile_widget(ui, album, art, side, menu) {
                    action = Some(a);
                }
            }
        });
    }
    action
}
