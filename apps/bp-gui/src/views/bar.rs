//! The player pill, floating centred over the foot of the page: the playing track's
//! art, title and artist (click for Now Playing); the seek line with its times; the
//! transport; and the device button, which opens the device list. The badge and the
//! signal path are in the device list.

use std::time::Duration;

use egui::{
    Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, vec2,
};

use crate::art::{ArtKind, ArtLoader};
use crate::backend::{Album, QueueItem};
use crate::fmt::{duration, short_format};
use crate::state::now_playing::NowPlaying;
use crate::state::size_class::SizeClass;
use crate::theme::{
    ART_PLACEHOLDER, BAR_SEEK_RADIUS, BORDER_WIDTH, FATAL_LINE, FATAL_LINE_PADDING,
    FATAL_LINE_SIZE, FATAL_LINE_TEXT, FATAL_RETRY_INSET, RETRY_BORDER, RETRY_FILL, RETRY_TEXT,
    TEXT, TEXT_2, TEXT_3, WIDGET_RADIUS, paint_focus_ring, semibold,
};
use crate::theme::{
    PLAYER_PILL_CLEARANCE_GAP, PLAYER_PILL_FILL, PLAYER_PILL_FOOT_GAP, PLAYER_PILL_GAP,
    PLAYER_PILL_HOVER, PLAYER_PILL_OUTLINE, PLAYER_PILL_PADDING, PLAYER_PILL_PADDING_RIGHT,
    PLAYER_PILL_SECONDARY_SIZE, PLAYER_PILL_SEEK_MARGIN, PLAYER_PILL_SEEK_TRACK,
    PLAYER_PILL_SHADOW, PLAYER_PILL_SIDE_GAP, PLAYER_PILL_TITLE_SIZE, player_pill_meta_width,
    player_pill_seek_width, player_pill_seek_width_medium,
};
use crate::views::cover_flight::{self, Landing};
use crate::views::{paint_art_rounded, text_at, truncated};

/// The knob on the seek line while it is hovered or dragged.
const SEEK_KNOB_RADIUS: f32 = 6.0;
/// The speaker cone in the device button's icon.
const DAC_ICON_RING: f32 = 2.6;
const DAC_ICON_STROKE: f32 = 1.3;

/// The playing track's art, a circle.
const ART: f32 = 40.0;
/// The pill's height.
pub const HEIGHT: f32 = ART + PLAYER_PILL_PADDING * 2.0;
/// What the pill covers of the window's foot: itself and the gap under it.
pub const COVERED: f32 = HEIGHT + PLAYER_PILL_FOOT_GAP;
/// Space pages leave at their end so their last row scrolls clear of the pill.
pub const CLEARANCE: f32 = COVERED + PLAYER_PILL_CLEARANCE_GAP;
/// Previous, Next and the device button; and the play/pause button.
const BUTTON: f32 = 36.0;
const PLAY: f32 = 40.0;
/// The transport's glyphs in the pill, against Now Playing's.
const PLAY_GLYPH_SCALE: f32 = 1.5;
const SKIP_GLYPH_SCALE: f32 = 1.25;
/// The seek line's hit area, its line at rest (the 4 px line shows under the pointer),
/// and the room each time takes.
const SEEK_HIT_H: f32 = 24.0;
const SEEK_REST_H: f32 = 2.0;
const TIME_W: f32 = 30.0;
/// The widest a seek time may run in Now Playing before it is cut.
pub(crate) const TIME_MAX_W: f32 = 60.0;
/// The fatal error line's height.
pub(crate) const FATAL_H: f32 = 34.0;
/// The fatal error line's Retry button.
const RETRY_W: f32 = 64.0;
const RETRY_H: f32 = 22.0;
/// The room the fatal line's text leaves: left of it and before Retry.
const FATAL_TEXT_ROOM: f32 = 2.0 * FATAL_LINE_PADDING;
/// The 4 px progress line.
pub(crate) const SEEK_LINE_H: f32 = 4.0;
/// The DAC icon's box, and its ring from the box's centre.
const DAC_ICON: Vec2 = vec2(11.0, 15.0);
const DAC_RING_OFFSET: Vec2 = vec2(0.0, 2.0);
/// Half a transport glyph's height, and the width of a bar in Pause, Previous and Next.
const GLYPH_HALF_H: f32 = 6.0;
const GLYPH_BAR_W: f32 = 2.0;
/// The play triangle's tip and base, across from the button's centre.
const PLAY_TIP: f32 = 6.0;
const PLAY_BASE: f32 = -4.0;
/// Half the gap between the pause bars.
const PAUSE_HALF_GAP: f32 = 2.0;
/// Next's triangle tip and base and its bar's inner edge, across from the centre.
/// Previous is its mirror image.
const SKIP_TIP: f32 = 4.0;
const SKIP_BASE: f32 = 5.0;
const SKIP_BAR: f32 = 4.0;
/// The corners of the device button's DAC icon.
const DAC_ICON_RADIUS: u8 = 2;

pub struct BarData<'a> {
    pub np: &'a NowPlaying,
    /// The playing track's album.
    pub album: Option<Album>,
    /// The selected device's name.
    pub device: Option<&'a str>,
    /// The window's size class.
    pub size_class: SizeClass,
}

pub enum BarAction {
    PlayPause,
    Previous,
    Next,
    Seek(Duration),
    Retry,
    OpenNowPlaying,
}

pub struct BarOutput {
    pub action: Option<BarAction>,
    /// The device button; the device list anchors to it.
    pub device_button: Response,
    /// Ids of the focusable pill controls; arrow keys seek while one of them has focus.
    pub controls: Vec<Id>,
}

/// `FLAC 24/192`, `DSF DSD64`, `AAC/44.1`.
pub(crate) fn format_line(item: &QueueItem) -> String {
    if item.source.codec.is_lossy() {
        short_format(&item.source)
    } else {
        format!("{} {}", item.source.codec, short_format(&item.source))
    }
}

/// The widths of the pill's parts, left to right, in a window `window_width` wide.
struct Widths {
    meta: f32,
    /// The seek line with its times, or the fatal error line in place of it and the
    /// transport.
    seek: Option<f32>,
    fatal: Option<f32>,
}

impl Widths {
    fn new(data: &BarData, window_width: f32) -> Self {
        let seek = match data.size_class {
            SizeClass::Expanded => player_pill_seek_width(window_width),
            SizeClass::Medium => player_pill_seek_width_medium(window_width),
        } + 2.0 * PLAYER_PILL_SEEK_MARGIN;
        let loaded = data.np.current_item().is_some();
        let mut w = Self {
            meta: player_pill_meta_width(window_width),
            seek: (loaded && data.np.fatal.is_none()).then_some(seek),
            fatal: data
                .np
                .fatal
                .as_ref()
                .map(|_| seek + PLAYER_PILL_GAP + transport()),
        };
        // A narrow window takes the room from the title and artist.
        let over = w.total() - (window_width - 2.0 * PLAYER_PILL_SIDE_GAP);
        if over > 0.0 {
            w.meta = (w.meta - over).max(0.0);
        }
        w
    }

    fn total(&self) -> f32 {
        let middle = match (self.seek, self.fatal) {
            (_, Some(fatal)) => fatal,
            (Some(seek), None) => seek + PLAYER_PILL_GAP + transport(),
            (None, None) => transport(),
        };
        PLAYER_PILL_PADDING
            + ART
            + PLAYER_PILL_GAP
            + self.meta
            + PLAYER_PILL_GAP
            + middle
            + PLAYER_PILL_GAP
            + BUTTON
            + PLAYER_PILL_PADDING_RIGHT
    }
}

/// Previous, play/pause and Next with the gaps between them.
fn transport() -> f32 {
    BUTTON + PLAYER_PILL_GAP + PLAY + PLAYER_PILL_GAP + BUTTON
}

/// Where the pill sits in `screen`: centred, a little above the window's foot.
pub fn rect(data: &BarData, screen: Rect) -> Rect {
    let w = Widths::new(data, screen.width()).total();
    Rect::from_min_size(
        Pos2::new(screen.center().x - w / 2.0, screen.bottom() - COVERED),
        vec2(w, HEIGHT),
    )
}

/// Draws the pill in the `ui`'s whole rect, which [`rect`] placed.
pub fn show(ui: &mut Ui, data: &BarData, art: &mut ArtLoader) -> BarOutput {
    let pill = ui.max_rect();
    let group = ui.allocate_rect(pill, Sense::hover());
    group.widget_info(|| WidgetInfo::labeled(Role::Group, true, "Now playing"));
    let widths = Widths::new(data, ui.ctx().content_rect().width());
    let np = data.np;
    let mut action = None;
    let mut controls = Vec::new();
    let item = np.current_item();
    let device_name = data.device.unwrap_or("No device");
    let cy = pill.center().y;
    {
        let p = ui.painter();
        let radius = CornerRadius::from(HEIGHT / 2.0);
        p.add(PLAYER_PILL_SHADOW.as_shape(pill, radius));
        p.rect_filled(pill, radius, PLAYER_PILL_FILL);
        p.rect_stroke(
            pill,
            radius,
            Stroke::new(BORDER_WIDTH, PLAYER_PILL_OUTLINE),
            StrokeKind::Inside,
        );
    }
    let mut x = pill.left() + PLAYER_PILL_PADDING;
    let mut take = |w: f32| {
        let r = Rect::from_min_max(Pos2::new(x, pill.top()), Pos2::new(x + w, pill.bottom()));
        x += w + PLAYER_PILL_GAP;
        r
    };

    // The art, title and artist: one button that opens Now Playing.
    let art_rect = Rect::from_center_size(take(ART).center(), vec2(ART, ART));
    let meta = take(widths.meta);
    match (item, &data.album) {
        (Some(_), Some(album)) => {
            let state = art.texture(ui.ctx(), album.id, ArtKind::Thumb);
            paint_art_rounded(ui.painter(), art_rect, &state, &album.title, ART / 2.0);
        }
        _ => {
            ui.painter()
                .circle_filled(art_rect.center(), ART / 2.0, ART_PLACEHOLDER);
        }
    }
    if let Some(item) = item {
        let open_rect =
            Rect::from_min_max(art_rect.min, Pos2::new(meta.right(), art_rect.bottom()));
        let open = ui.interact(
            open_rect,
            ui.scope_id().with("open_now_playing"),
            Sense::click(),
        );
        open.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Open now playing"));
        if open.has_focus() {
            paint_focus_ring(ui.painter(), open_rect, ART / 2.0);
        }
        controls.push(open.id);
        if open.clicked() {
            // The art flies from here to Now Playing's cover.
            if let Some(album) = &data.album {
                cover_flight::fly(ui.ctx(), Landing::NowPlaying, album.id, art_rect);
            }
            action = Some(BarAction::OpenNowPlaying);
        }
        let title = truncated(
            ui,
            &item.title,
            FontId::new(PLAYER_PILL_TITLE_SIZE, semibold()),
            TEXT,
            meta.width(),
        );
        let artist = data.album.as_ref().map(|album| {
            truncated(
                ui,
                &album.artist,
                FontId::proportional(PLAYER_PILL_SECONDARY_SIZE),
                TEXT_2,
                meta.width(),
            )
        });
        let h = title.size().y + artist.as_ref().map_or(0.0, |a| a.size().y);
        let top = cy - h / 2.0;
        let title_h = title.size().y;
        text_at(ui, Pos2::new(meta.left(), top), title);
        if let Some(artist) = artist {
            text_at(ui, Pos2::new(meta.left(), top + title_h), artist);
        }
    } else {
        let idle = truncated(
            ui,
            &format!("{device_name} · Idle"),
            FontId::proportional(PLAYER_PILL_SECONDARY_SIZE),
            TEXT_2,
            meta.width(),
        );
        let h = idle.size().y;
        text_at(ui, Pos2::new(meta.left(), cy - h / 2.0), idle);
    }

    if let (Some(message), Some(w)) = (&np.fatal, widths.fatal) {
        let rect = Rect::from_center_size(take(w).center(), vec2(w, FATAL_H));
        if fatal_line(ui, rect, message) {
            action = Some(BarAction::Retry);
        }
    } else {
        if let (Some(item), Some(w)) = (item, widths.seek) {
            let seek = take(w).shrink2(vec2(PLAYER_PILL_SEEK_MARGIN, 0.0));
            if let Some(to) = seek_with_times(ui, seek, np, item, data.size_class) {
                action = Some(BarAction::Seek(to));
            }
            controls.push(seek_id(ui));
        }
        let (play_icon, play_label) = if np.is_playing() {
            (Icon::Pause, "Pause")
        } else {
            (Icon::Play, "Play")
        };
        let buttons = [
            (BUTTON, Icon::Previous, "Previous", BarAction::Previous),
            (PLAY, play_icon, play_label, BarAction::PlayPause),
            (BUTTON, Icon::Next, "Next", BarAction::Next),
        ];
        for (side, icon, label, a) in buttons {
            let rect = Rect::from_center_size(take(side).center(), vec2(side, side));
            let resp = player_pill_button(ui, rect, icon, label);
            controls.push(resp.id);
            if resp.clicked() {
                action = Some(a);
            }
        }
    }

    let dev_rect = Rect::from_center_size(take(BUTTON).center(), vec2(BUTTON, BUTTON));
    let device_button = device_button(ui, dev_rect, device_name);
    controls.push(device_button.id);
    BarOutput {
        action,
        device_button,
        controls,
    }
}

/// The elapsed time, the seek line and the length; a Medium window shows the line
/// alone. Returns the seek target.
fn seek_with_times(
    ui: &mut Ui,
    rect: Rect,
    np: &NowPlaying,
    item: &QueueItem,
    size_class: SizeClass,
) -> Option<Duration> {
    let total = np.duration.unwrap_or(item.duration);
    let cy = rect.center().y;
    let mut line = rect;
    if size_class == SizeClass::Expanded {
        let mono = FontId::monospace(PLAYER_PILL_SECONDARY_SIZE);
        let pos = truncated(ui, &duration(np.position), mono.clone(), TEXT_2, TIME_W);
        let end = truncated(ui, &duration(total), mono, TEXT_3, TIME_W);
        let h = pos.size().y;
        let pos_x = rect.left() + TIME_W - pos.size().x;
        text_at(ui, Pos2::new(pos_x, cy - h / 2.0), pos);
        let end_x = rect.right() - TIME_W;
        text_at(ui, Pos2::new(end_x, cy - h / 2.0), end);
        line = Rect::from_min_max(
            Pos2::new(rect.left() + TIME_W + PLAYER_PILL_GAP, rect.top()),
            Pos2::new(end_x - PLAYER_PILL_GAP, rect.bottom()),
        );
    }
    let line = Rect::from_center_size(line.center(), vec2(line.width(), SEEK_HIT_H));
    seek_line(
        ui,
        line,
        np.position,
        total,
        PLAYER_PILL_SEEK_TRACK,
        SEEK_REST_H,
    )
}

pub(crate) fn seek_id(ui: &Ui) -> Id {
    ui.scope_id().with("seek")
}

/// The progress line, `rest_h` tall and 4 px under the pointer; click or drag to seek.
/// Returns the seek target.
pub(crate) fn seek_line(
    ui: &mut Ui,
    rect: Rect,
    position: Duration,
    total: Duration,
    track: Color32,
    rest_h: f32,
) -> Option<Duration> {
    let resp = ui.interact(rect, seek_id(ui), Sense::click_and_drag());
    resp.widget_info(|| WidgetInfo::labeled(Role::Slider, true, "Seek"));
    let frac_at = |pos: Pos2| ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
    let pointer = resp.interact_pointer_pos();
    let frac = match pointer {
        Some(pos) if resp.dragged() => frac_at(pos),
        _ if total.is_zero() => 0.0,
        _ => (position.as_secs_f32() / total.as_secs_f32()).clamp(0.0, 1.0),
    };
    let y = rect.center().y;
    let p = ui.painter();
    let active = resp.hovered() || resp.dragged();
    let line_h = if active { SEEK_LINE_H } else { rest_h };
    let line = |from: f32, to: f32| {
        Rect::from_min_max(
            Pos2::new(from, y - line_h / 2.0),
            Pos2::new(to, y + line_h / 2.0),
        )
    };
    if resp.has_focus() {
        paint_focus_ring(p, rect, BAR_SEEK_RADIUS);
    }
    p.rect_filled(
        line(rect.left(), rect.right()),
        CornerRadius::same(BAR_SEEK_RADIUS),
        track,
    );
    let fill_to = rect.left() + rect.width() * frac;
    p.rect_filled(
        line(rect.left(), fill_to),
        CornerRadius::same(BAR_SEEK_RADIUS),
        TEXT,
    );
    if active {
        p.circle_filled(Pos2::new(fill_to, y), SEEK_KNOB_RADIUS, TEXT);
    }
    if resp.clicked() || resp.drag_stopped() {
        return pointer.map(|pos| total.mul_f32(frac_at(pos)));
    }
    None
}

/// The inverted fatal-error line; returns whether Retry was clicked.
pub(crate) fn fatal_line(ui: &mut Ui, rect: Rect, message: &str) -> bool {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(WIDGET_RADIUS), FATAL_LINE);
    let retry = Rect::from_center_size(
        Pos2::new(
            rect.right() - FATAL_RETRY_INSET - RETRY_W / 2.0,
            rect.center().y,
        ),
        vec2(RETRY_W, RETRY_H),
    );
    let text_w = (retry.left() - rect.left() - FATAL_TEXT_ROOM).max(0.0);
    let msg = truncated(
        ui,
        message,
        FontId::monospace(FATAL_LINE_SIZE),
        FATAL_LINE_TEXT,
        text_w,
    );
    let pos = Pos2::new(
        rect.left() + FATAL_LINE_PADDING,
        rect.center().y - msg.size().y / 2.0,
    );
    text_at(ui, pos, msg);
    let button = egui::Button::new(egui::RichText::new("Retry").color(RETRY_TEXT))
        .fill(RETRY_FILL)
        .stroke(Stroke::new(BORDER_WIDTH, RETRY_BORDER));
    ui.put(retry, button).clicked()
}

/// A round button with a small DAC; the device's name is its label and its tooltip.
fn device_button(ui: &mut Ui, rect: Rect, name: &str) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("device_button"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let p = ui.painter();
    let color = if resp.hovered() {
        p.circle_filled(rect.center(), BUTTON / 2.0, PLAYER_PILL_HOVER);
        TEXT
    } else {
        TEXT_2
    };
    if resp.has_focus() {
        paint_focus_ring(p, rect, BUTTON / 2.0);
    }
    // A small DAC: a box with a dial.
    let icon = Rect::from_center_size(rect.center(), DAC_ICON);
    let s = Stroke::new(DAC_ICON_STROKE, color);
    p.rect_stroke(
        icon,
        CornerRadius::same(DAC_ICON_RADIUS),
        s,
        StrokeKind::Inside,
    );
    p.circle_stroke(icon.center() + DAC_RING_OFFSET, DAC_ICON_RING, s);
    resp.on_hover_text(name)
}

#[derive(Clone, Copy)]
pub(crate) enum Icon {
    Previous,
    Play,
    Pause,
    Next,
}

/// A round pill button: play/pause in white, Previous and Next in grey until the
/// pointer is over them; a faint circle under the pointer.
fn player_pill_button(ui: &mut Ui, rect: Rect, icon: Icon, label: &str) -> Response {
    // One id for Play and Pause, so the button keeps focus as it toggles.
    let id = match icon {
        Icon::Play | Icon::Pause => ui.scope_id().with("play_pause"),
        _ => ui.scope_id().with(label),
    };
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let p = ui.painter();
    let primary = matches!(icon, Icon::Play | Icon::Pause);
    if resp.hovered() {
        p.circle_filled(rect.center(), rect.width() / 2.0, PLAYER_PILL_HOVER);
    }
    let color = if primary || resp.hovered() {
        TEXT
    } else {
        TEXT_2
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

/// A transport glyph centred on `c`, `scale` times its Now Playing size; the bundled
/// fonts have no transport glyphs.
pub(crate) fn paint_glyph(p: &egui::Painter, c: Pos2, icon: Icon, color: Color32, scale: f32) {
    let half_h = GLYPH_HALF_H * scale;
    let bar_w = GLYPH_BAR_W * scale;
    let tri = |tip: f32, base: f32| {
        Shape::convex_polygon(
            vec![
                Pos2::new(c.x + base * scale, c.y - half_h),
                Pos2::new(c.x + tip * scale, c.y),
                Pos2::new(c.x + base * scale, c.y + half_h),
            ],
            color,
            Stroke::NONE,
        )
    };
    let bar = |x: f32| {
        Rect::from_min_max(
            Pos2::new(c.x + x * scale, c.y - half_h),
            Pos2::new(c.x + x * scale + bar_w, c.y + half_h),
        )
    };
    match icon {
        Icon::Play => {
            p.add(tri(PLAY_TIP, PLAY_BASE));
        }
        Icon::Pause => {
            p.rect_filled(
                bar(-PAUSE_HALF_GAP - GLYPH_BAR_W),
                CornerRadius::ZERO,
                color,
            );
            p.rect_filled(bar(PAUSE_HALF_GAP), CornerRadius::ZERO, color);
        }
        Icon::Previous => {
            p.rect_filled(bar(-SKIP_BAR - GLYPH_BAR_W), CornerRadius::ZERO, color);
            p.add(tri(-SKIP_TIP, SKIP_BASE));
        }
        Icon::Next => {
            p.add(tri(SKIP_TIP, -SKIP_BASE));
            p.rect_filled(bar(SKIP_BAR), CornerRadius::ZERO, color);
        }
    }
}
