//! The full-window Now Playing view on the window's black: the stage with the cover,
//! the transport and the signal, and Up next with the playing track and what follows.

use std::ops::Range;
use std::time::Duration;

use egui::{
    CornerRadius, FontId, Id, LayerId, Order, Pos2, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, vec2,
};

use crate::art::{ArtKind, ArtLoader};
use crate::backend::{Album, AlbumId, ArtistId};
use crate::fmt::duration;
use crate::state::now_playing::{Badge, NowPlaying};
use crate::state::play_queue::UpcomingEdits;
use crate::state::selection::{ListId, Selection};
use crate::state::size_class::SizeClass;
use crate::theme::{
    ART_ROW_SPACING, BORDER_WIDTH, MOTION_FAST, MOTION_NORMAL, NOW_PLAYING_CLOSE,
    NOW_PLAYING_CLOSE_HOVER, NOW_PLAYING_CLOSE_ICON, PILL_SPACING, SEEK_TRACK_NOW_PLAYING,
    TAG_RADIUS, bold, ease_decelerate, glide, gutter, paint_focus_ring, semibold,
};
use crate::theme::{
    NOW_PLAYING_BACKDROP, NOW_PLAYING_BUTTON_HOVER, NOW_PLAYING_BY, NOW_PLAYING_BY_GAP,
    NOW_PLAYING_BY_HOVER, NOW_PLAYING_BY_SIZE, NOW_PLAYING_COLUMN_MAX, NOW_PLAYING_CONTROL_SPACING,
    NOW_PLAYING_CONTROLS_GAP, NOW_PLAYING_COVER_OUTLINE, NOW_PLAYING_COVER_RADIUS,
    NOW_PLAYING_COVER_SHADOW, NOW_PLAYING_FATAL_GAP, NOW_PLAYING_FOOT, NOW_PLAYING_PLAY,
    NOW_PLAYING_SEEK_GAP, NOW_PLAYING_SIGNAL_SIZE, NOW_PLAYING_SKIP, NOW_PLAYING_SPECTRUM_GAP,
    NOW_PLAYING_TIME, NOW_PLAYING_TIME_SIZE, NOW_PLAYING_TIMES_SPACING, NOW_PLAYING_TITLE,
    NOW_PLAYING_TITLE_GAP, UP_NEXT_BUTTON_GAP, UP_NEXT_BUTTON_HOVER, UP_NEXT_BUTTON_ICON,
    UP_NEXT_BUTTON_ICON_ON, UP_NEXT_BUTTON_ON, UP_NEXT_BUTTON_RADIUS, UP_NEXT_CLOSE_GAP,
    UP_NEXT_CLOSE_ICON, UP_NEXT_CLOSE_ICON_HOVER, UP_NEXT_CLOSE_RADIUS, UP_NEXT_COUNT,
    UP_NEXT_COUNT_SIZE, UP_NEXT_EDGE, UP_NEXT_FILL, UP_NEXT_GROUP, UP_NEXT_GROUP_GAP,
    UP_NEXT_GROUP_INSET, UP_NEXT_GROUP_SIZE, UP_NEXT_GROUP_UNDER, UP_NEXT_HEADER_MARGIN,
    UP_NEXT_HEADING_SIZE, UP_NEXT_LIST_MARGIN, UP_NEXT_OVERLAY_FILL, UP_NEXT_OVERLAY_SHADOW,
    UP_NEXT_PILLS_MARGIN, UP_NEXT_SCRIM, UP_NEXT_SLIDE, now_playing_cover_side,
    now_playing_spectrum_height, now_playing_title_size, up_next_width,
};
use crate::views::art_row::{self, ArtRow};
use crate::views::bar::{
    FATAL_H, Icon, SEEK_LINE_H, TIME_MAX_W, fatal_line, format_line, paint_glyph, seek_line,
};
use crate::views::context_menu::{self, MenuPlace, MenuSpec, RowAction, RowWidget};
use crate::views::cover_flight::{self, Landing};
use crate::views::icons;
use crate::views::track_list::{RowDrag, pill, pill_width};
use crate::views::{paint_art_rounded, text_at, truncated, window_controls};

/// Height of the window strip at the top: drag area and window buttons.
const WINDOW_STRIP: f32 = 40.0;
/// The Close button, and where it sits from the window's top-left corner.
const CLOSE_AT: Vec2 = vec2(24.0, 2.0);
const CLOSE_SIDE: f32 = 36.0;
/// The Close button's chevron, from its centre.
const CLOSE_CHEVRON: [Vec2; 3] = [vec2(-6.0, -3.0), vec2(0.0, 3.0), vec2(6.0, -3.0)];
const CLOSE_CHEVRON_STROKE: f32 = 2.0;
/// The Up next button and its icon.
const UP_NEXT_SIDE: f32 = 40.0;
const UP_NEXT_ICON: f32 = 20.0;
/// The pane's Close button, its cross's half-width and stroke.
const PANE_CLOSE_SIDE: f32 = 32.0;
const CROSS_HALF: f32 = 5.0;
const CROSS_STROKE: f32 = 1.5;
/// The smallest the cover gets in a short window; the spectrum goes first.
const MIN_COVER: f32 = 96.0;
/// The seek line's hit area, and the times row under it.
const SEEK_H: f32 = 24.0;
const TIMES_H: f32 = 16.0;
/// Play, and Previous and Next beside it, with their glyphs' scale.
const PLAY_SIDE: f32 = 60.0;
const SKIP_SIDE: f32 = 44.0;
const PLAY_GLYPH_SCALE: f32 = 2.0;
const SKIP_GLYPH_SCALE: f32 = 1.25;
const QUEUE_ROW: f32 = art_row::ROW_H;
/// Save and Clear upcoming at the pane's foot, and the height each takes.
const SAVE: &str = "Save queue as playlist…";
const CLEAR: &str = "Clear upcoming";
const PILL_ROW: f32 = crate::views::track_list::PILL_HEIGHT;

pub struct NowPlayingData<'a> {
    pub np: &'a NowPlaying,
    /// The playing track's album.
    pub album: Option<Album>,
    /// Each queued track's album, by queue index.
    pub row_albums: Vec<Option<Album>>,
    pub device: Option<&'a str>,
    /// Large spectrum levels while playing.
    pub spectrum: Option<&'a [f32]>,
    pub selection: &'a Selection,
    /// What the upcoming rows allow: which rows drag, Clear upcoming, the row menus.
    pub upcoming: UpcomingEdits,
    pub playlists: &'a [String],
    pub device_ready: bool,
    /// The window's size class.
    pub size_class: SizeClass,
    /// Whether the Up next pane shows: beside the stage at Expanded, over it at Medium.
    pub up_next_open: bool,
    /// The queue rows Up next shows, by heading.
    pub up_next: UpNextGroups,
}

/// Up next's rows by heading, as queue indices; the tracks already played are left out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpNextGroups {
    /// The playing track, under "Now playing".
    pub now: Option<usize>,
    /// The upcoming run from the playing track's album, under "Next from <album>".
    pub next_from: Range<usize>,
    /// Every row after, under "Then".
    pub rest: Range<usize>,
}

impl UpNextGroups {
    /// Every row Up next shows, in order.
    pub fn rows(&self) -> Range<usize> {
        self.now.unwrap_or(self.next_from.start)..self.rest.end
    }
}

pub enum NowPlayingAction {
    Close,
    /// The Up next button: open or close the pane.
    ToggleUpNext,
    /// The scrim or the pane's Close button at Medium.
    CloseUpNext,
    /// The artist link under the title: leave for the artist's page.
    OpenArtist(ArtistId),
    /// The album link under the title: leave for the album's page.
    OpenAlbum(AlbumId),
    PlayPause,
    Previous,
    Next,
    Seek(Duration),
    /// A click, double-click or menu choice on a queue row.
    Row(RowAction),
    Retry,
    /// Save the queue as a playlist.
    SaveQueue,
    /// Remove every upcoming track.
    ClearUpcoming,
}

/// What the stage and Up next reported, before it becomes an action.
enum Click {
    Row(RowAction),
    Save,
    Clear,
    Close,
}

pub fn show(ui: &mut Ui, data: &NowPlayingData, art: &mut ArtLoader) -> Option<NowPlayingAction> {
    let mut action = None;
    let full = ui.max_rect();
    let width = ui.ctx().content_rect().width();
    ui.painter()
        .rect_filled(full, CornerRadius::ZERO, NOW_PLAYING_BACKDROP);
    // No title bar: the strip at the top moves the window, the buttons sit on it. It is
    // on a layer above Up next's, so it stays usable while Up next holds the focus.
    let strip = Rect::from_min_size(full.min, vec2(full.width(), WINDOW_STRIP));
    let strip_id = ui.scope_id().with("strip");
    if let Some(a) = egui::Area::new(strip_id)
        .order(Order::Foreground)
        .fixed_pos(full.min)
        .constrain(false)
        .show(ui.ctx(), |ui| strip_view(ui, full, strip, data))
        .inner
    {
        action = Some(a);
    }

    let below = Rect::from_min_max(Pos2::new(full.left(), strip.bottom()), full.max);
    let beside = data.up_next_open && data.size_class == SizeClass::Expanded;
    let pane = Rect::from_min_max(
        Pos2::new(below.right() - up_next_width(width), below.top()),
        below.max,
    );
    let stage = if beside {
        Rect::from_min_max(below.min, Pos2::new(pane.left(), below.bottom()))
    } else {
        below
    };
    if let Some(a) = stage_view(ui, stage, width, data, art) {
        action = Some(a);
    }

    // The pane eases in from the right as it opens, and the scrim fades in with it;
    // over the stage both ease back out as it closes.
    let ctx = ui.ctx().clone();
    let open = f32::from(u8::from(data.up_next_open));
    let slide = glide(
        &ctx,
        ui.scope_id().with("up_next_slide"),
        open,
        MOTION_NORMAL,
        ease_decelerate,
    );
    let fade = glide(
        &ctx,
        ui.scope_id().with("up_next_fade"),
        open,
        MOTION_FAST,
        |t| t,
    );
    let closing = !data.up_next_open && data.size_class != SizeClass::Expanded && slide > 0.0;
    let click = if beside {
        let p = ui.painter();
        p.rect_filled(pane, CornerRadius::ZERO, UP_NEXT_FILL);
        p.vline(
            pane.left(),
            pane.y_range(),
            Stroke::new(BORDER_WIDTH, UP_NEXT_EDGE),
        );
        let at = pane.translate(vec2(UP_NEXT_SLIDE * (1.0 - slide), 0.0));
        up_next(ui, at, data, art, false)
    } else if data.up_next_open || closing {
        overlay(ui, below, pane, (slide, fade), data, art)
    } else {
        None
    };
    match click {
        Some(Click::Row(a)) => action = Some(NowPlayingAction::Row(a)),
        Some(Click::Save) => action = Some(NowPlayingAction::SaveQueue),
        Some(Click::Clear) => action = Some(NowPlayingAction::ClearUpcoming),
        Some(Click::Close) => action = Some(NowPlayingAction::CloseUpNext),
        None => {}
    }
    action
}

/// The window strip: the drag area, the window buttons, Close and the Up next toggle.
fn strip_view(
    ui: &mut Ui,
    full: Rect,
    strip: Rect,
    data: &NowPlayingData,
) -> Option<NowPlayingAction> {
    let mut action = None;
    window_controls::drag_area(ui, strip);
    let buttons = Rect::from_min_max(
        Pos2::new(full.right() - window_controls::WIDTH, full.top()),
        Pos2::new(full.right(), full.top() + WINDOW_STRIP),
    );
    window_controls::buttons(ui, buttons);
    let close = Rect::from_min_size(full.min + CLOSE_AT, Vec2::splat(CLOSE_SIDE));
    if close_button(ui, close).clicked() {
        action = Some(NowPlayingAction::Close);
    }
    let toggle = Rect::from_min_size(
        Pos2::new(
            buttons.left() - UP_NEXT_BUTTON_GAP - UP_NEXT_SIDE,
            full.top(),
        ),
        Vec2::splat(UP_NEXT_SIDE),
    );
    if up_next_button(ui, toggle, data.up_next_open).clicked() {
        action = Some(NowPlayingAction::ToggleUpNext);
    }
    action
}

/// The layer Up next is on over the stage at Medium. It holds the focus like a modal.
pub(crate) fn up_next_layer() -> LayerId {
    LayerId::new(Order::Middle, Id::unique("now_playing_up_next"))
}

/// Up next over the stage at Medium, on a layer above it behind a scrim: a click on the
/// scrim closes it. While it slides out after closing, it takes no clicks or focus.
fn overlay(
    ui: &mut Ui,
    below: Rect,
    pane: Rect,
    (slide, fade): (f32, f32),
    data: &NowPlayingData,
    art: &mut ArtLoader,
) -> Option<Click> {
    let id = up_next_layer().id;
    let open = data.up_next_open;
    egui::Area::new(id)
        .order(Order::Middle)
        .fixed_pos(below.min)
        .constrain(false)
        .interactable(open)
        .show(ui.ctx(), |ui| {
            if open {
                // Modal: the focus stays on this layer and the strip's above it, never on
                // the stage under the scrim.
                ui.ctx().memory_mut(|m| m.set_modal_layer(ui.layer_id()));
            } else {
                // Closing: disabled, so nothing in it takes a click or the focus, but at
                // full opacity rather than dimmed.
                ui.disable();
                ui.set_opacity(1.0);
            }
            // Not focusable: the pane's Close button and Esc close it from the keyboard.
            let scrim = ui.interact(below, id.with("scrim"), Sense::CLICK);
            ui.painter().rect_filled(
                below,
                CornerRadius::ZERO,
                UP_NEXT_SCRIM.gamma_multiply(fade),
            );
            let at = pane.translate(vec2(UP_NEXT_SLIDE * (1.0 - slide), 0.0));
            let p = ui.painter();
            p.add(UP_NEXT_OVERLAY_SHADOW.as_shape(at, CornerRadius::ZERO));
            p.rect_filled(at, CornerRadius::ZERO, UP_NEXT_OVERLAY_FILL);
            let click = up_next(ui, at, data, art, true);
            let on_pane = scrim
                .interact_pointer_pos()
                .is_some_and(|pos| at.contains(pos));
            if click.is_none() && scrim.clicked() && !on_pane {
                return Some(Click::Close);
            }
            click
        })
        .inner
}

/// The stage, centred in `stage`: the cover, the title and links, the spectrum, the seek
/// line with the times and signal, the transport, and the error line.
fn stage_view(
    ui: &mut Ui,
    stage: Rect,
    width: f32,
    data: &NowPlayingData,
    art: &mut ArtLoader,
) -> Option<NowPlayingAction> {
    let mut action = None;
    let np = data.np;
    let item = np.current_item();
    let col_w = (stage.width() - 2.0 * gutter(width)).clamp(0.0, NOW_PLAYING_COLUMN_MAX);
    let title = item.map(|item| {
        truncated(
            ui,
            &item.title,
            FontId::new(now_playing_title_size(width), bold()),
            NOW_PLAYING_TITLE,
            col_w,
        )
    });
    let by_h = ui.fonts_mut(|f| f.row_height(&FontId::proportional(NOW_PLAYING_BY_SIZE)));
    let text_h = title.as_ref().map_or(0.0, |g| g.size().y) + NOW_PLAYING_BY_GAP + by_h;
    let fatal_h = if np.fatal.is_some() {
        NOW_PLAYING_FATAL_GAP + FATAL_H
    } else {
        0.0
    };
    let controls_h = NOW_PLAYING_SEEK_GAP + SEEK_H + TIMES_H + NOW_PLAYING_CONTROLS_GAP + PLAY_SIDE;
    let room = stage.height() - NOW_PLAYING_FOOT;
    let fixed = NOW_PLAYING_TITLE_GAP + text_h + controls_h + fatal_h;
    // A short window gives up the spectrum before the cover gets small.
    let spectrum = now_playing_spectrum_height(width) + NOW_PLAYING_SPECTRUM_GAP;
    let spectrum_h = if room - fixed - spectrum >= MIN_COVER {
        spectrum
    } else {
        0.0
    };
    let side = now_playing_cover_side(width)
        .min(room - fixed - spectrum_h)
        .min(col_w)
        .max(MIN_COVER);
    let total = side + fixed + spectrum_h;
    let top = stage.top() + ((room - total) / 2.0).max(0.0);
    let cx = stage.center().x;
    let col = Rect::from_min_max(
        Pos2::new(cx - col_w / 2.0, top),
        Pos2::new(cx + col_w / 2.0, stage.bottom()),
    );

    let slot = Rect::from_center_size(Pos2::new(cx, top + side / 2.0), Vec2::splat(side));
    if let Some(album) = &data.album {
        cover(ui, slot, album, art);
    }
    let mut y = slot.bottom() + NOW_PLAYING_TITLE_GAP;
    if let Some(title) = title {
        let size = title.size();
        text_at(ui, Pos2::new(cx - size.x / 2.0, y), title);
        y += size.y;
    }
    y += NOW_PLAYING_BY_GAP;
    if let Some(album) = &data.album
        && let Some(a) = by_line(ui, Pos2::new(cx, y), col_w, album)
    {
        action = Some(a);
    }
    y += by_h;
    if spectrum_h > 0.0 {
        y += NOW_PLAYING_SPECTRUM_GAP;
        let rect = Rect::from_min_size(
            Pos2::new(col.left(), y),
            vec2(col_w, spectrum_h - NOW_PLAYING_SPECTRUM_GAP),
        );
        if let Some(levels) = data.spectrum {
            crate::views::spectrum::show(ui, rect, levels);
        }
        y = rect.bottom();
    }
    y += NOW_PLAYING_SEEK_GAP;

    if let Some(item) = item {
        let total = np.duration.unwrap_or(item.duration);
        let seek = Rect::from_min_size(Pos2::new(col.left(), y), vec2(col_w, SEEK_H));
        if let Some(to) = seek_line(
            ui,
            seek,
            np.position,
            total,
            SEEK_TRACK_NOW_PLAYING,
            SEEK_LINE_H,
        ) {
            action = Some(NowPlayingAction::Seek(to));
        }
        let times = Rect::from_min_size(Pos2::new(col.left(), seek.bottom()), vec2(col_w, TIMES_H));
        times_row(
            ui,
            times,
            &duration(np.position),
            &duration(total),
            &signal(data),
        );
    }
    y += SEEK_H + TIMES_H + NOW_PLAYING_CONTROLS_GAP;

    let row = y + PLAY_SIDE / 2.0;
    let skip_x = PLAY_SIDE / 2.0 + NOW_PLAYING_CONTROL_SPACING + SKIP_SIDE / 2.0;
    let (play_icon, play_label) = if np.is_playing() {
        (Icon::Pause, "Pause")
    } else {
        (Icon::Play, "Play")
    };
    for (x, icon, label, a) in [
        (
            cx - skip_x,
            Icon::Previous,
            "Previous",
            NowPlayingAction::Previous,
        ),
        (cx, play_icon, play_label, NowPlayingAction::PlayPause),
        (cx + skip_x, Icon::Next, "Next", NowPlayingAction::Next),
    ] {
        if transport_button(ui, Pos2::new(x, row), icon, label).clicked() {
            action = Some(a);
        }
    }
    y += PLAY_SIDE;

    if let Some(message) = &np.fatal {
        let rect = Rect::from_min_size(
            Pos2::new(col.left(), y + NOW_PLAYING_FATAL_GAP),
            vec2(col_w, FATAL_H),
        );
        if fatal_line(ui, rect, message) {
            action = Some(NowPlayingAction::Retry);
        }
    }
    action
}

/// The cover in `slot`, or on its way there from the pill.
fn cover(ui: &mut Ui, slot: Rect, album: &Album, art: &mut ArtLoader) {
    let state = art.texture(ui.ctx(), album.id, ArtKind::Page);
    let resp = ui.allocate_rect(slot, Sense::hover());
    resp.widget_info(|| {
        WidgetInfo::labeled(Role::Image, true, format!("Cover of {}", album.title))
    });
    let (at, radius, painter) =
        match cover_flight::flying(ui.ctx(), Landing::NowPlaying, album.id, slot) {
            // From the pill's round art to the cover's corners, over the stage.
            Some((at, t)) => {
                let round = at.width() / 2.0;
                let radius = round + (f32::from(NOW_PLAYING_COVER_RADIUS) - round) * t;
                let layer =
                    egui::LayerId::new(Order::Foreground, ui.scope_id().with("cover_flyer"));
                (at, radius, ui.ctx().layer_painter(layer))
            }
            None => (
                slot,
                f32::from(NOW_PLAYING_COVER_RADIUS),
                ui.painter().clone(),
            ),
        };
    painter.add(NOW_PLAYING_COVER_SHADOW.as_shape(at, CornerRadius::from(radius)));
    paint_art_rounded(&painter, at, &state, &album.title, radius);
    painter.rect_stroke(
        at,
        CornerRadius::from(radius),
        Stroke::new(BORDER_WIDTH, NOW_PLAYING_COVER_OUTLINE),
        StrokeKind::Outside,
    );
}

/// "artist · album", centred under `top`, each a link to its page.
fn by_line(ui: &mut Ui, top: Pos2, width: f32, album: &Album) -> Option<NowPlayingAction> {
    let font = FontId::proportional(NOW_PLAYING_BY_SIZE);
    let sep = ui
        .painter()
        .layout_no_wrap(" · ".to_owned(), font.clone(), NOW_PLAYING_BY);
    let room = (width - sep.size().x).max(0.0);
    let natural = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), NOW_PLAYING_BY)
            .size()
            .x
    };
    // Each gets half the room, and whatever the other leaves of its half.
    let (aw, bw) = (natural(&album.artist), natural(&album.title));
    let half = room / 2.0;
    let artist_w = aw.min(room - bw.min(half));
    let album_w = bw.min(room - artist_w);
    let artist = truncated(ui, &album.artist, font.clone(), NOW_PLAYING_BY, artist_w);
    let title = truncated(ui, &album.title, font, NOW_PLAYING_BY, album_w);
    let total = artist.size().x + sep.size().x + title.size().x;
    let mut x = top.x - total / 2.0;
    let mut action = None;
    let artist_rect = Rect::from_min_size(Pos2::new(x, top.y), artist.size());
    x += artist.size().x;
    if link(ui, artist_rect, artist, &album.artist).clicked() {
        action = Some(NowPlayingAction::OpenArtist(album.artist_id));
    }
    ui.painter()
        .galley(Pos2::new(x, top.y), sep.clone(), NOW_PLAYING_BY);
    x += sep.size().x;
    let album_rect = Rect::from_min_size(Pos2::new(x, top.y), title.size());
    if link(ui, album_rect, title, &album.title).clicked() {
        action = Some(NowPlayingAction::OpenAlbum(album.id));
    }
    action
}

fn link(ui: &mut Ui, rect: Rect, galley: std::sync::Arc<egui::Galley>, label: &str) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with(("np_link", label)), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, label));
    let color = if resp.hovered() || resp.has_focus() {
        NOW_PLAYING_BY_HOVER
    } else {
        NOW_PLAYING_BY
    };
    ui.painter()
        .galley_with_override_text_color(rect.min, galley, color);
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), rect, TAG_RADIUS);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// "FLAC 24/96 · bit-perfect · TP35": the format, whether the path is bit-perfect, and
/// the device.
fn signal(data: &NowPlayingData) -> String {
    let mut parts = Vec::new();
    if let Some(item) = data.np.current_item() {
        parts.push(format_line(item));
    }
    match data.np.badge {
        Badge::BitPerfect => parts.push("bit-perfect".to_owned()),
        Badge::NotBitPerfect { .. } => parts.push("not bit-perfect".to_owned()),
        Badge::Opening | Badge::Idle => {}
    }
    if let Some(device) = data.device {
        parts.push(device.to_owned());
    }
    parts.join(" · ")
}

/// The position at the left, the length at the right and the signal between them.
fn times_row(ui: &mut Ui, rect: Rect, position: &str, length: &str, signal: &str) {
    let mono = FontId::monospace(NOW_PLAYING_TIME_SIZE);
    let pos = truncated(ui, position, mono.clone(), NOW_PLAYING_TIME, TIME_MAX_W);
    let end = truncated(ui, length, mono, NOW_PLAYING_TIME, TIME_MAX_W);
    let room = rect.width() - 2.0 * (TIME_MAX_W + NOW_PLAYING_TIMES_SPACING);
    let sig = truncated(
        ui,
        signal,
        FontId::monospace(NOW_PLAYING_SIGNAL_SIZE),
        NOW_PLAYING_TIME,
        room.max(0.0),
    );
    let mid = |h: f32| rect.center().y - h / 2.0;
    let end_at = Pos2::new(rect.right() - end.size().x, mid(end.size().y));
    let sig_at = Pos2::new(rect.center().x - sig.size().x / 2.0, mid(sig.size().y));
    text_at(ui, Pos2::new(rect.left(), mid(pos.size().y)), pos);
    if !signal.is_empty() {
        text_at(ui, sig_at, sig);
    }
    text_at(ui, end_at, end);
}

/// A round transport button centred on `c`: Play larger and bright, Previous and Next
/// dimmer until the pointer is over them.
fn transport_button(ui: &mut Ui, c: Pos2, icon: Icon, label: &str) -> Response {
    let play = matches!(icon, Icon::Play | Icon::Pause);
    let (side, scale) = if play {
        (PLAY_SIDE, PLAY_GLYPH_SCALE)
    } else {
        (SKIP_SIDE, SKIP_GLYPH_SCALE)
    };
    let rect = Rect::from_center_size(c, Vec2::splat(side));
    // One id for Play and Pause, so the button keeps focus as it toggles.
    let id = if play { "np_play_pause" } else { label };
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let p = ui.painter();
    if resp.hovered() {
        p.circle_filled(c, side / 2.0, NOW_PLAYING_BUTTON_HOVER);
    }
    let color = if play || resp.hovered() {
        NOW_PLAYING_PLAY
    } else {
        NOW_PLAYING_SKIP
    };
    paint_glyph(p, c, icon, color, scale);
    if resp.has_focus() {
        paint_focus_ring(p, rect, side / 2.0);
    }
    resp
}

fn close_button(ui: &mut Ui, rect: Rect) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("np_close"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Close now playing"));
    let p = ui.painter();
    let fill = if resp.hovered() {
        NOW_PLAYING_CLOSE_HOVER
    } else {
        NOW_PLAYING_CLOSE
    };
    p.circle_filled(rect.center(), rect.width() / 2.0, fill);
    let c = rect.center();
    let s = Stroke::new(CLOSE_CHEVRON_STROKE, NOW_PLAYING_CLOSE_ICON);
    p.line_segment([c + CLOSE_CHEVRON[0], c + CLOSE_CHEVRON[1]], s);
    p.line_segment([c + CLOSE_CHEVRON[1], c + CLOSE_CHEVRON[2]], s);
    if resp.has_focus() {
        paint_focus_ring(p, rect, CLOSE_SIDE / 2.0);
    }
    resp
}

/// The Up next button: pressed while the pane shows.
fn up_next_button(ui: &mut Ui, rect: Rect, open: bool) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("np_up_next"), Sense::click());
    resp.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Button, true, "Up next");
        info.selected = Some(open);
        info
    });
    let p = ui.painter();
    if open {
        p.rect_filled(rect, UP_NEXT_BUTTON_RADIUS, UP_NEXT_BUTTON_ON);
    } else if resp.hovered() {
        p.rect_filled(rect, UP_NEXT_BUTTON_RADIUS, UP_NEXT_BUTTON_HOVER);
    }
    let color = if open || resp.hovered() {
        UP_NEXT_BUTTON_ICON_ON
    } else {
        UP_NEXT_BUTTON_ICON
    };
    let icon = Rect::from_center_size(rect.center(), Vec2::splat(UP_NEXT_ICON));
    icons::paint(ui, icon, icons::Icon::List, false, color);
    if resp.has_focus() {
        paint_focus_ring(p, rect, UP_NEXT_BUTTON_RADIUS);
    }
    resp.on_hover_text("Up next")
}

/// The pane's Close button at Medium: a cross.
fn pane_close_button(ui: &mut Ui, rect: Rect) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("up_next_close"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Close up next"));
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, UP_NEXT_CLOSE_RADIUS, UP_NEXT_BUTTON_HOVER);
    }
    let color = if resp.hovered() {
        UP_NEXT_CLOSE_ICON_HOVER
    } else {
        UP_NEXT_CLOSE_ICON
    };
    let c = rect.center();
    let s = Stroke::new(CROSS_STROKE, color);
    p.line_segment(
        [c - Vec2::splat(CROSS_HALF), c + Vec2::splat(CROSS_HALF)],
        s,
    );
    p.line_segment(
        [
            c + vec2(-CROSS_HALF, CROSS_HALF),
            c + vec2(CROSS_HALF, -CROSS_HALF),
        ],
        s,
    );
    if resp.has_focus() {
        paint_focus_ring(p, rect, UP_NEXT_CLOSE_RADIUS);
    }
    resp
}

/// The pane in `rect`: "Up next" and the count (and Close, when `closable`), the rows by
/// group, then Save and Clear upcoming at its foot.
fn up_next(
    ui: &mut Ui,
    rect: Rect,
    data: &NowPlayingData,
    art: &mut ArtLoader,
    closable: bool,
) -> Option<Click> {
    let mut clicked = None;
    let groups = &data.up_next;
    let header = Rect::from_min_max(
        rect.min + UP_NEXT_HEADER_MARGIN.left_top(),
        Pos2::new(
            rect.right() - f32::from(UP_NEXT_HEADER_MARGIN.right),
            rect.top(),
        ),
    );
    let heading = ui.painter().layout_no_wrap(
        "Up next".to_owned(),
        FontId::new(UP_NEXT_HEADING_SIZE, semibold()),
        NOW_PLAYING_TITLE,
    );
    let head_h = heading.size().y;
    let mut right = header.right();
    if closable {
        let r = Rect::from_center_size(
            Pos2::new(right - PANE_CLOSE_SIDE / 2.0, header.top() + head_h / 2.0),
            Vec2::splat(PANE_CLOSE_SIDE),
        );
        if pane_close_button(ui, r).clicked() {
            clicked = Some(Click::Close);
        }
        right = r.left() - UP_NEXT_CLOSE_GAP;
    }
    let upcoming = groups.rows().len() - usize::from(groups.now.is_some());
    let count = if upcoming == 1 {
        "1 track".to_owned()
    } else {
        format!("{upcoming} tracks")
    };
    let count = truncated(
        ui,
        &count,
        FontId::proportional(UP_NEXT_COUNT_SIZE),
        UP_NEXT_COUNT,
        header.width() / 2.0,
    );
    let count_at = Pos2::new(
        right - count.size().x,
        header.top() + head_h - count.size().y,
    );
    text_at(ui, header.min, heading);
    text_at(ui, count_at, count);

    // Save and Clear upcoming side by side, or one above the other in a narrow pane.
    let clear = data.upcoming.any();
    let room = rect.width() - UP_NEXT_PILLS_MARGIN.sum().x;
    let both = pill_width(ui, SAVE) + PILL_SPACING + pill_width(ui, CLEAR);
    let stacked = clear && both > room;
    let pills_h = if stacked {
        2.0 * PILL_ROW + PILL_SPACING
    } else {
        PILL_ROW
    } + UP_NEXT_PILLS_MARGIN.sum().y;
    let list = Rect::from_min_max(
        Pos2::new(
            rect.left() + f32::from(UP_NEXT_LIST_MARGIN.left),
            header.top()
                + head_h
                + f32::from(UP_NEXT_HEADER_MARGIN.bottom)
                + f32::from(UP_NEXT_LIST_MARGIN.top),
        ),
        Pos2::new(
            rect.right() - f32::from(UP_NEXT_LIST_MARGIN.right),
            (rect.bottom() - pills_h).max(header.top()),
        ),
    );
    ui.scope_builder(UiBuilder::new().max_rect(list), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("np_queue")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(a) = rows(ui, data, art) {
                    clicked = Some(Click::Row(a));
                }
            });
    });

    let foot = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - pills_h) + UP_NEXT_PILLS_MARGIN.left_top(),
        rect.max - UP_NEXT_PILLS_MARGIN.right_bottom(),
    );
    ui.scope_builder(UiBuilder::new().max_rect(foot), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(PILL_SPACING);
            if pill(ui, SAVE, SAVE, false).clicked() {
                clicked = Some(Click::Save);
            }
            if stacked {
                ui.end_row();
            }
            if clear && pill(ui, CLEAR, CLEAR, false).clicked() {
                clicked = Some(Click::Clear);
            }
        });
    });
    clicked
}

/// Up next's rows under their group headings; returns what was clicked.
fn rows(ui: &mut Ui, data: &NowPlayingData, art: &mut ArtLoader) -> Option<RowAction> {
    let mut clicked = None;
    let np = data.np;
    let groups = &data.up_next;
    let shown: Vec<usize> = groups.rows().collect();
    let first = data.upcoming.first();
    // Only upcoming rows drag; the drop's gap is a queue row.
    let mut drag = RowDrag::begin(ui.ctx(), first.is_some());
    let mut list_rect = Rect::NOTHING;
    let mut gaps = Vec::new();
    ui.spacing_mut().item_spacing.y = ART_ROW_SPACING;
    let next_from = data
        .album
        .as_ref()
        .map(|a| format!("Next from {}", a.title));
    for i in groups.rows() {
        let heading = if groups.now == Some(i) {
            Some("Now playing")
        } else if i == groups.next_from.start && !groups.next_from.is_empty() {
            next_from.as_deref()
        } else if i == groups.rest.start && groups.now.is_some() {
            Some("Then")
        } else {
            None
        };
        if let Some(heading) = heading {
            group_heading(ui, heading, i == groups.rows().start);
        }
        let Some(item) = np.queue().get(i) else {
            continue;
        };
        let drags = first.is_some_and(|f| i >= f);
        let sense = if drags {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };
        let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), QUEUE_ROW), sense);
        list_rect = list_rect.union(row);
        gaps.push((i, row.top() - ART_ROW_SPACING / 2.0));
        resp.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &item.title));
        let selected = data.selection.is_selected(&ListId::Queue, i);
        let (upcoming, play_next) = data.upcoming.row_menu(i, selected);
        let spec = MenuSpec {
            place: MenuPlace::QueueRow {
                upcoming,
                play_next,
            },
            count: 0,
            playlists: data.playlists,
            exclude: None,
            device_ready: data.device_ready,
        };
        // Painted first: the "…" button draws over the row.
        if ui.is_rect_visible(row) {
            let album = data.row_albums.get(i).and_then(Option::as_ref);
            let time = duration(item.duration);
            let r = ArtRow {
                title: &item.title,
                artist: album.map_or("", |a| a.artist.as_str()),
                time: &time,
                album,
                current: np.index() == Some(i),
                selected,
                dim: false,
            };
            let hovered = context_menu::row_hovered(ui, &resp);
            art_row::paint(ui, row, hovered, &r, art);
        }
        let widget = RowWidget {
            response: &resp,
            title: &item.title,
            more_right: art_row::more_right(row),
        };
        if let Some(a) =
            context_menu::row(ui, widget, &ListId::Queue, &shown, i, data.selection, spec)
        {
            clicked = Some(a);
        }
        if drags {
            let target = || data.selection.target(&ListId::Queue, &shown, i);
            if let Some(a) = drag.row(&resp, i, selected, target)
                && clicked.is_none()
            {
                clicked = Some(a);
            }
        }
    }
    if list_rect.is_positive() {
        gaps.push((groups.rows().end, list_rect.bottom()));
    }
    // No pill here: the scroll area's own clip is what can be seen.
    if let Some(a) = drag.finish_at(ui, list_rect, &gaps, QUEUE_ROW, 0.0) {
        clicked = Some(a);
    }
    clicked
}

/// A group's heading over its rows; the first has no space above it.
fn group_heading(ui: &mut Ui, text: &str, first: bool) {
    if !first {
        ui.add_space(UP_NEXT_GROUP_GAP);
    }
    let g = truncated(
        ui,
        text,
        FontId::proportional(UP_NEXT_GROUP_SIZE),
        UP_NEXT_GROUP,
        (ui.available_width() - UP_NEXT_GROUP_INSET).max(0.0),
    );
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().galley(
        Pos2::new(r.left() + UP_NEXT_GROUP_INSET, r.top()),
        g,
        UP_NEXT_GROUP,
    );
    ui.add_space(UP_NEXT_GROUP_UNDER);
}
