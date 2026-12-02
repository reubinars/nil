//! The now-playing bar, floating over the bottom of the page on a neutral wash: cover,
//! title and artist (click for the now-playing view); the transport and seek line; the
//! badge, the source format and the device button.

use std::time::Duration;

use egui::{
    Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, vec2,
};

use crate::art::{ArtKind, ArtLoader};
use crate::backend::{Album, QueueItem};
use crate::fmt::{device_label, duration, long_source, short_format};
use crate::state::now_playing::{Badge, NowPlaying};
use crate::state::spectrum::BANDS;
use crate::theme::BORDER_WIDTH;
use crate::theme::{
    BAR_ART_GAP, BAR_ARTIST_GAP, BAR_BADGE_LINE_GAP, BAR_BADGE_PADDING, BAR_CENTRE_GAP,
    BAR_RIGHT_GAP, BAR_TIME_GAP, BAR_TITLE_GAP, BAR_TRANSPORT_GAP, FATAL_LINE_PADDING,
    FATAL_RETRY_INSET, NOTICE_UNDO_GAP,
};
use crate::theme::{BAR_ART_RADIUS, BAR_SEEK_RADIUS, BAR_SIDE_PAD};
use crate::theme::{
    BAR_BADGE_SIZE, BAR_FORMAT_SIZE, BAR_IDLE_SIZE, BAR_NOTICE_SIZE, BAR_SECONDARY_SIZE,
    BAR_TIME_SIZE, BAR_TITLE_SIZE, BAR_WASH, DEVICE_BUTTON_SIZE, FATAL_LINE, FATAL_LINE_SIZE,
    FATAL_LINE_TEXT, RETRY_BORDER, RETRY_FILL, RETRY_TEXT, SEEK_TRACK_BAR, SIGNAL_PATH_SIZE,
    TAG_RADIUS, TEXT, TEXT_2, TEXT_3, TEXT_ON_PRIMARY, TRANSPORT_HOVER, WIDGET_RADIUS, semibold,
};
use crate::views::{paint_art_rounded, spectrum, text_at, truncated};

/// The knob on the seek line while it is hovered or dragged.
const SEEK_KNOB_RADIUS: f32 = 6.0;
/// The speaker cone in the device button's icon.
const DAC_ICON_RING: f32 = 2.6;
const DAC_ICON_STROKE: f32 = 1.3;

/// Height of the controls row, at the window bottom.
pub const HEIGHT: f32 = 76.0;
/// Paints the wash: clear at the top of `rect`, near-black at the window bottom.
pub fn wash(p: &egui::Painter, rect: Rect) {
    crate::views::gradient_rect(p, rect, Color32::TRANSPARENT, BAR_WASH);
}

/// Height of the wash that fades the page out under the controls.
pub const WASH: f32 = 132.0;
/// Space pages leave at their end so their last row scrolls clear of the controls.
pub const CLEARANCE: f32 = HEIGHT + 24.0;
const LEFT_W: f32 = 300.0;
const RIGHT_W: f32 = 400.0;
const ART: f32 = 52.0;
const BUTTON: f32 = 30.0;
const DISC: f32 = 38.0;
const SEEK_MAX: f32 = 520.0;
/// The mini spectrum, left of the badge.
const SPECTRUM_W: f32 = 120.0;
const SPECTRUM_H: f32 = 30.0;
/// Narrowest centre (transport and seek line) the mini spectrum may leave.
const MIN_CENTRE: f32 = 240.0;
/// The widest the device name, a seek time and the format line under the badge may
/// run before they are cut.
const DEVICE_NAME_MAX_W: f32 = 140.0;
pub(crate) const TIME_MAX_W: f32 = 60.0;
const FORMAT_LINE_MAX_W: f32 = 200.0;
/// A notice's Undo button: the width it takes, its gap included, and its height.
pub(crate) const UNDO_W: f32 = 48.0;
pub(crate) const UNDO_H: f32 = 18.0;

/// A notice's Undo button, after the notice's text that ends at `text_right`, centred on
/// the notice's line at `line_y`.
pub(crate) fn undo_rect(text_right: f32, line_y: f32) -> Rect {
    Rect::from_min_size(
        Pos2::new(text_right + NOTICE_UNDO_GAP, line_y - UNDO_H / 2.0),
        vec2(UNDO_W - NOTICE_UNDO_GAP, UNDO_H),
    )
}
/// The fatal error line's height, and its widest: a little wider than the seek line.
pub(crate) const FATAL_H: f32 = 34.0;
const FATAL_MAX: f32 = SEEK_MAX + 80.0;
/// The fatal error line's Retry button.
const RETRY_W: f32 = 64.0;
const RETRY_H: f32 = 22.0;
/// The room the fatal line's text leaves: left of it and before Retry.
const FATAL_TEXT_ROOM: f32 = 2.0 * FATAL_LINE_PADDING;
/// The transport's centre and the seek line's, from the bar's top.
const TRANSPORT_Y: f32 = 26.0;
const SEEK_Y: f32 = 58.0;
/// The row of times and the seek line between them, and the seek line's hit area.
const TIMES_ROW_H: f32 = 14.0;
const SEEK_HIT_H: f32 = 12.0;
/// The 4 px progress line.
const SEEK_LINE_H: f32 = 4.0;
/// The device button, and its width besides the name: the icon before it and the
/// chevron after.
const DEVICE_H: f32 = 36.0;
const DEVICE_CHROME_W: f32 = DEVICE_NAME_X + 2.0 * DEVICE_CHEVRON_X;
/// The DAC icon's centre from the device button's left, its box, and its ring from
/// the box's centre.
const DAC_ICON_X: f32 = 18.0;
const DAC_ICON: Vec2 = vec2(11.0, 15.0);
const DAC_RING_OFFSET: Vec2 = vec2(0.0, 2.0);
/// Where the device name starts, from the button's left.
const DEVICE_NAME_X: f32 = 32.0;
/// The chevron's centre from the button's right, and its points from that centre.
const DEVICE_CHEVRON_X: f32 = 13.0;
const DEVICE_CHEVRON: [Vec2; 3] = [vec2(-4.0, -2.0), vec2(0.0, 2.0), vec2(4.0, -2.0)];
const DEVICE_CHEVRON_STROKE: f32 = 1.5;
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
    /// Player-clock time, for the notice expiry.
    pub now: Duration,
    /// The playing track's album.
    pub album: Option<Album>,
    /// The selected device's name.
    pub device: Option<&'a str>,
    /// Mini spectrum levels while playing.
    pub spectrum: Option<[f32; BANDS / 2]>,
    /// The app's own notice and whether it offers Undo; it wins over the player's.
    pub notice: Option<(&'a str, bool)>,
}

pub enum BarAction {
    PlayPause,
    Previous,
    Next,
    Seek(Duration),
    Retry,
    OpenNowPlaying,
    /// The notice's Undo button.
    Undo,
}

pub struct BarOutput {
    pub action: Option<BarAction>,
    /// The device button; the device list anchors to it.
    pub device_button: Response,
    /// Ids of the focusable bar controls; arrow keys seek while one of them has focus.
    pub controls: Vec<Id>,
}

/// The badge's text and fill colours: plain white text whether or not the output is
/// bit-perfect; the words tell them apart.
pub(crate) fn badge_colors(b: &Badge) -> (Color32, Color32) {
    match b {
        Badge::BitPerfect | Badge::NotBitPerfect { .. } => (TEXT, Color32::TRANSPARENT),
        Badge::Opening | Badge::Idle => (TEXT_3, Color32::TRANSPARENT),
    }
}

/// `FLAC 24/192`, `DSF DSD64`, `AAC/44.1`.
pub(crate) fn format_line(item: &QueueItem) -> String {
    if item.source.codec.is_lossy() {
        short_format(&item.source)
    } else {
        format!("{} {}", item.source.codec, short_format(&item.source))
    }
}

/// `FLAC 24bit 192.0kHz ▸ DAC A 32bit ▸ Exclusive ▸ Bit-perfect`.
pub(crate) fn signal_path(np: &NowPlaying, item: &QueueItem, device: &str) -> String {
    // Until `TrackStarted`, the path may still be the previous track's.
    let head = match np.path.as_ref().filter(|p| p.source == item.source) {
        Some(path) => format!(
            "{} ▸ {} ▸ Exclusive",
            long_source(&path.source),
            device_label(device, path)
        ),
        None => format!("{} ▸ {device} ▸ Exclusive", long_source(&item.source)),
    };
    match &np.badge {
        Badge::BitPerfect => format!("{head} ▸ Bit-perfect"),
        Badge::NotBitPerfect { cause } => format!("{head} ▸ Not bit-perfect: {cause}"),
        Badge::Opening | Badge::Idle => head,
    }
}

pub fn show(ui: &mut Ui, data: &BarData, art: &mut ArtLoader) -> BarOutput {
    let (full, group) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    group.widget_info(|| WidgetInfo::labeled(Role::Group, true, "Now playing"));
    let np = data.np;
    let mut action = None;
    let item = np.current_item();
    let device_name = data.device.unwrap_or("No device");
    let cy = full.center().y;

    // Left: cover, title and artist; opens the now-playing view.
    let left = Rect::from_min_size(
        Pos2::new(full.left() + BAR_SIDE_PAD, full.top()),
        vec2(LEFT_W, full.height()),
    );
    let text_x = left.left() + ART + BAR_ART_GAP;
    let text_w = left.right() - text_x;
    if let Some(item) = item {
        let open = ui.interact(left, ui.scope_id().with("open_now_playing"), Sense::click());
        open.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Open now playing"));
        if open.clicked() {
            action = Some(BarAction::OpenNowPlaying);
        }
        let art_rect = Rect::from_min_size(Pos2::new(left.left(), cy - ART / 2.0), vec2(ART, ART));
        if let Some(album) = &data.album {
            let state = art.texture(ui.ctx(), album.id, ArtKind::Thumb);
            paint_art_rounded(ui.painter(), art_rect, &state, &album.title, BAR_ART_RADIUS);
        }
        let title = truncated(
            ui,
            &item.title,
            FontId::new(BAR_TITLE_SIZE, semibold()),
            TEXT,
            text_w,
        );
        let title_h = title.size().y;
        text_at(ui, Pos2::new(text_x, cy - title_h - BAR_TITLE_GAP), title);
        if let Some(album) = &data.album {
            let sub = truncated(
                ui,
                &format!("{} · {}", album.artist, album.title),
                FontId::proportional(BAR_SECONDARY_SIZE),
                TEXT_2,
                text_w,
            );
            text_at(ui, Pos2::new(text_x, cy + BAR_ARTIST_GAP), sub);
        }
    } else {
        let idle = truncated(
            ui,
            &format!("{device_name} · Idle"),
            FontId::monospace(BAR_IDLE_SIZE),
            TEXT_2,
            text_w,
        );
        let h = idle.size().y;
        text_at(ui, Pos2::new(text_x, cy - h / 2.0), idle);
    }

    // Right: mini spectrum, badge and format, device button.
    let right = Rect::from_min_max(
        Pos2::new(full.right() - BAR_SIDE_PAD - RIGHT_W, full.top()),
        Pos2::new(full.right() - BAR_SIDE_PAD, full.bottom()),
    );
    let name = truncated(
        ui,
        device_name,
        FontId::proportional(DEVICE_BUTTON_SIZE),
        TEXT,
        DEVICE_NAME_MAX_W,
    );
    let dev_w = name.size().x + DEVICE_CHROME_W;
    let dev_rect = Rect::from_min_size(
        Pos2::new(right.right() - dev_w, cy - DEVICE_H / 2.0),
        vec2(dev_w, DEVICE_H),
    );
    let device_button = device_button(ui, dev_rect, device_name, name);
    let mut controls = vec![device_button.id];
    let badge_right = dev_rect.left() - BAR_RIGHT_GAP;
    // Left edge of what the right side draws; the centre stays clear of it.
    let mut occupied = dev_rect.left();
    if let Some(item) = item {
        let badge_left = badge_block(ui, badge_right, cy, np, item, device_name);
        occupied = occupied.min(badge_left);
        let spectrum_left = badge_left - BAR_RIGHT_GAP - SPECTRUM_W;
        // Shown only where the transport and seek line keep their room.
        if let Some(levels) = &data.spectrum
            && spectrum_left - BAR_CENTRE_GAP >= left.right() + BAR_CENTRE_GAP + MIN_CENTRE
        {
            let rect = Rect::from_min_size(
                Pos2::new(spectrum_left, cy - SPECTRUM_H / 2.0),
                vec2(SPECTRUM_W, SPECTRUM_H),
            );
            spectrum::show(ui, rect, levels, spectrum::Style::Mini);
            occupied = spectrum_left;
        }
    }

    // Centre: transport over the seek line, or the fatal error line.
    let centre = Rect::from_min_max(
        Pos2::new(left.right() + BAR_CENTRE_GAP, full.top()),
        Pos2::new(right.left().min(occupied) - BAR_CENTRE_GAP, full.bottom()),
    );
    if let Some(message) = &np.fatal {
        let w = centre.width().min(FATAL_MAX);
        let rect = Rect::from_center_size(centre.center(), vec2(w, FATAL_H));
        if fatal_line(ui, rect, message) {
            action = Some(BarAction::Retry);
        }
        return BarOutput {
            action,
            device_button,
            controls,
        };
    }
    let row_y = full.top() + TRANSPORT_Y;
    let mid = centre.center().x;
    let playing = np.is_playing();
    let (play_icon, play_label) = if playing {
        (Icon::Pause, "Pause")
    } else {
        (Icon::Play, "Play")
    };
    let buttons = [
        (
            mid - DISC / 2.0 - BAR_TRANSPORT_GAP - BUTTON / 2.0,
            Icon::Previous,
            "Previous",
            BarAction::Previous,
            false,
        ),
        (mid, play_icon, play_label, BarAction::PlayPause, true),
        (
            mid + DISC / 2.0 + BAR_TRANSPORT_GAP + BUTTON / 2.0,
            Icon::Next,
            "Next",
            BarAction::Next,
            false,
        ),
    ];
    for (x, icon, label, a, disc) in buttons {
        let side = if disc { DISC } else { BUTTON };
        let rect = Rect::from_center_size(Pos2::new(x, row_y), vec2(side, side));
        let resp = icon_button(ui, rect, icon, label, disc);
        controls.push(resp.id);
        if resp.clicked() {
            action = Some(a);
        }
    }

    let line_y = full.top() + SEEK_Y;
    let mono = FontId::monospace(BAR_TIME_SIZE);
    let own = data.notice;
    if let Some((notice, undo)) = own.or_else(|| np.notice_text(data.now).map(|t| (t, false))) {
        let undo_w = if undo { UNDO_W } else { 0.0 };
        let g = truncated(
            ui,
            notice,
            FontId::monospace(BAR_NOTICE_SIZE),
            TEXT_2,
            centre.width() - undo_w,
        );
        let total = g.size().x + undo_w;
        let left = mid - total / 2.0;
        let pos = Pos2::new(left, line_y - g.size().y / 2.0);
        let text_w = g.size().x;
        text_at(ui, pos, g);
        if undo {
            let rect = undo_rect(left + text_w, line_y);
            let resp = ui.interact(rect, ui.scope_id().with("Undo"), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Undo"));
            let color = if resp.hovered() { TEXT } else { TEXT_2 };
            let u = truncated(
                ui,
                "Undo",
                FontId::monospace(BAR_NOTICE_SIZE),
                color,
                rect.width(),
            );
            text_at(ui, Pos2::new(rect.left(), line_y - u.size().y / 2.0), u);
            controls.push(resp.id);
            if resp.clicked() {
                action = Some(BarAction::Undo);
            }
        }
    } else if let Some(item) = item {
        let total = np.duration.unwrap_or(item.duration);
        let w = centre.width().min(SEEK_MAX);
        let row = Rect::from_center_size(Pos2::new(mid, line_y), vec2(w, TIMES_ROW_H));
        let pos = truncated(ui, &duration(np.position), mono.clone(), TEXT_2, TIME_MAX_W);
        let end = truncated(ui, &duration(total), mono, TEXT_2, TIME_MAX_W);
        let pos_w = pos.size().x;
        let end_w = end.size().x;
        let h = pos.size().y;
        text_at(ui, Pos2::new(row.left(), line_y - h / 2.0), pos);
        text_at(ui, Pos2::new(row.right() - end_w, line_y - h / 2.0), end);
        let seek_rect = Rect::from_min_max(
            Pos2::new(row.left() + pos_w + BAR_TIME_GAP, line_y - SEEK_HIT_H / 2.0),
            Pos2::new(
                row.right() - end_w - BAR_TIME_GAP,
                line_y + SEEK_HIT_H / 2.0,
            ),
        );
        controls.push(seek_id(ui));
        if let Some(to) = seek_line(ui, seek_rect, np.position, total, SEEK_TRACK_BAR) {
            action = Some(BarAction::Seek(to));
        }
    }
    BarOutput {
        action,
        device_button,
        controls,
    }
}

/// The badge over the format line, right-aligned at `right`; returns its left edge. The
/// badge's tooltip is the full signal path.
fn badge_block(
    ui: &mut Ui,
    right: f32,
    cy: f32,
    np: &NowPlaying,
    item: &QueueItem,
    device: &str,
) -> f32 {
    let (fg, bg) = badge_colors(&np.badge);
    let mono = FontId::monospace(BAR_FORMAT_SIZE);
    let second = if np.underruns > 0 {
        format!("underruns: {}", np.underruns)
    } else {
        format_line(item)
    };
    let second = truncated(ui, &second, mono, TEXT_2, FORMAT_LINE_MAX_W);
    let second_w = second.size().x;
    text_at(
        ui,
        Pos2::new(right - second_w, cy + BAR_BADGE_LINE_GAP),
        second,
    );
    let text = match &np.badge {
        Badge::Idle => return right - second_w,
        Badge::Opening => "—",
        Badge::BitPerfect => "Bit-perfect",
        Badge::NotBitPerfect { .. } => "Not bit-perfect",
    };
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::new(BAR_BADGE_SIZE, semibold()), fg);
    let pad = if bg == Color32::TRANSPARENT {
        0.0
    } else {
        BAR_BADGE_PADDING.x
    };
    let w = galley.size().x + pad * 2.0;
    let rect = Rect::from_min_size(
        Pos2::new(
            right - w,
            cy - BAR_BADGE_LINE_GAP - galley.size().y - 2.0 * BAR_BADGE_PADDING.y,
        ),
        vec2(w, galley.size().y + 2.0 * BAR_BADGE_PADDING.y),
    );
    let resp = ui.allocate_rect(rect, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    let p = ui.painter();
    if bg != Color32::TRANSPARENT {
        p.rect_filled(rect, CornerRadius::same(TAG_RADIUS), bg);
    }
    p.galley(
        Pos2::new(rect.left() + pad, rect.top() + BAR_BADGE_PADDING.y),
        galley,
        fg,
    );
    // Monospace: Inter has no "▸".
    let path = signal_path(np, item, device);
    resp.on_hover_ui(|ui| {
        ui.label(egui::RichText::new(path).monospace().size(SIGNAL_PATH_SIZE));
    });
    rect.left().min(right - second_w)
}

fn seek_id(ui: &Ui) -> Id {
    ui.scope_id().with("seek")
}

/// The 4 px progress line; click or drag to seek. Returns the seek target.
pub(crate) fn seek_line(
    ui: &mut Ui,
    rect: Rect,
    position: Duration,
    total: Duration,
    track: Color32,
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
    let line = |from: f32, to: f32| {
        Rect::from_min_max(
            Pos2::new(from, y - SEEK_LINE_H / 2.0),
            Pos2::new(to, y + SEEK_LINE_H / 2.0),
        )
    };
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
    if resp.hovered() || resp.dragged() {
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

fn device_button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    name: std::sync::Arc<egui::Galley>,
) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("device_button"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let p = ui.painter();
    // No outline at rest: the button floats on the wash like the rest of the bar.
    if resp.hovered() {
        p.rect_stroke(
            rect,
            CornerRadius::same(WIDGET_RADIUS),
            Stroke::new(BORDER_WIDTH, TEXT_3),
            StrokeKind::Inside,
        );
    }
    // A small DAC: a box with a dial.
    let icon = Rect::from_center_size(
        Pos2::new(rect.left() + DAC_ICON_X, rect.center().y),
        DAC_ICON,
    );
    let s = Stroke::new(DAC_ICON_STROKE, TEXT_2);
    p.rect_stroke(
        icon,
        CornerRadius::same(DAC_ICON_RADIUS),
        s,
        StrokeKind::Inside,
    );
    p.circle_stroke(icon.center() + DAC_RING_OFFSET, DAC_ICON_RING, s);
    let text_pos = Pos2::new(
        rect.left() + DEVICE_NAME_X,
        rect.center().y - name.size().y / 2.0,
    );
    p.galley(text_pos, name, TEXT);
    let c = Pos2::new(rect.right() - DEVICE_CHEVRON_X, rect.center().y);
    let chevron = Stroke::new(DEVICE_CHEVRON_STROKE, TEXT_2);
    p.line_segment([c + DEVICE_CHEVRON[0], c + DEVICE_CHEVRON[1]], chevron);
    p.line_segment([c + DEVICE_CHEVRON[1], c + DEVICE_CHEVRON[2]], chevron);
    resp
}

#[derive(Clone, Copy)]
pub(crate) enum Icon {
    Previous,
    Play,
    Pause,
    Next,
}

/// A painted transport button; the bundled fonts have no transport glyphs. A `disc`
/// button is a white circle with a dark glyph.
pub(crate) fn icon_button(
    ui: &mut Ui,
    rect: Rect,
    icon: Icon,
    label: &str,
    disc: bool,
) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with(label), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let p = ui.painter();
    let color = if disc {
        let fill = if resp.hovered() {
            TRANSPORT_HOVER
        } else {
            TEXT
        };
        p.circle_filled(rect.center(), rect.width() / 2.0, fill);
        TEXT_ON_PRIMARY
    } else if resp.hovered() {
        TRANSPORT_HOVER
    } else {
        TEXT_2
    };
    let c = rect.center();
    let tri = |tip: f32, base: f32| {
        Shape::convex_polygon(
            vec![
                Pos2::new(c.x + base, c.y - GLYPH_HALF_H),
                Pos2::new(c.x + tip, c.y),
                Pos2::new(c.x + base, c.y + GLYPH_HALF_H),
            ],
            color,
            Stroke::NONE,
        )
    };
    let bar = |x: f32| {
        Rect::from_min_max(
            Pos2::new(c.x + x, c.y - GLYPH_HALF_H),
            Pos2::new(c.x + x + GLYPH_BAR_W, c.y + GLYPH_HALF_H),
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
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_badge_is_white() {
        assert_eq!(
            badge_colors(&Badge::BitPerfect),
            (TEXT, Color32::TRANSPARENT)
        );
        assert_eq!(
            badge_colors(&Badge::NotBitPerfect {
                cause: "lossy".into()
            }),
            (TEXT, Color32::TRANSPARENT),
            "same look as bit-perfect: plain white text"
        );
    }
}
