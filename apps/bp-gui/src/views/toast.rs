//! Toasts: short notices from the app and the player, stacked at the bottom of the
//! window, oldest on top. One of them may offer Undo.

use egui::{
    Align2, Color32, Context, CornerRadius, FontId, Id, Order, Pos2, Rect, Role, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, vec2,
};

use crate::theme::{
    BORDER_WIDTH, TOAST_BOTTOM_GAP, TOAST_FILL, TOAST_HEIGHT, TOAST_OUTLINE, TOAST_PADDING,
    TOAST_RADIUS, TOAST_SHADOW, TOAST_SIDE_GAP, TOAST_SIZE, TOAST_STACK_GAP, TOAST_TEXT,
    TOAST_UNDO_GAP, TOAST_UNDO_HEIGHT, TOAST_UNDO_HOVER, TOAST_UNDO_INSET, TOAST_UNDO_PADDING,
    TOAST_UNDO_PRESSED, TOAST_UNDO_RADIUS, TOAST_UNDO_TEXT, paint_focus_ring, semibold,
};
use crate::views::{shown_text, truncated};

/// The toasts that are up, oldest first.
#[derive(Debug, PartialEq)]
pub struct ToastData<'a> {
    pub toasts: Vec<ToastLine<'a>>,
}

/// One toast: its text and whether it offers Undo.
#[derive(Debug, PartialEq)]
pub struct ToastLine<'a> {
    pub text: &'a str,
    pub undo: bool,
}

pub enum ToastAction {
    /// A toast's Undo button.
    Undo,
}

/// Draws the toasts centred over `screen`, the newest lowest, its foot `TOAST_BOTTOM_GAP`
/// above `foot`: the bar's top, or the window's foot where there is no bar.
pub fn show(ctx: &Context, data: &ToastData, screen: Rect, foot: f32) -> Option<ToastAction> {
    let mut action = None;
    let max_w = (screen.width() - 2.0 * TOAST_SIDE_GAP).max(0.0);
    // Drawn oldest first, top down, so they are read in the order they came.
    let mut bottom = foot
        - TOAST_BOTTOM_GAP
        - (data.toasts.len().saturating_sub(1)) as f32 * (TOAST_HEIGHT + TOAST_STACK_GAP);
    for line in &data.toasts {
        egui::Area::new(Id::unique(("toast", line.text)))
            .order(Order::Middle)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(Pos2::new(screen.center().x, bottom))
            .constrain(false)
            .show(ctx, |ui| {
                if toast(ui, line, max_w) {
                    action = Some(ToastAction::Undo);
                }
            });
        bottom += TOAST_HEIGHT + TOAST_STACK_GAP;
    }
    action
}

/// One toast at most `max_w` wide: its text, cut to fit, and its Undo. Answers whether
/// Undo was clicked.
fn toast(ui: &mut Ui, line: &ToastLine, max_w: f32) -> bool {
    let undo_font = FontId::new(TOAST_SIZE, semibold());
    let undo = line.undo.then(|| {
        ui.painter()
            .layout_no_wrap("Undo".to_owned(), undo_font, TOAST_UNDO_TEXT)
    });
    let undo_w = undo.as_ref().map_or(0.0, |g| {
        TOAST_UNDO_GAP + g.size().x + 2.0 * TOAST_UNDO_PADDING
    });
    let end_pad = if undo.is_some() {
        TOAST_UNDO_INSET
    } else {
        TOAST_PADDING
    };
    let text = truncated(
        ui,
        line.text,
        FontId::proportional(TOAST_SIZE),
        TOAST_TEXT,
        (max_w - TOAST_PADDING - undo_w - end_pad).max(0.0),
    );
    let w = TOAST_PADDING + text.size().x + undo_w + end_pad;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, TOAST_HEIGHT), Sense::hover());
    let shown = shown_text(&text);
    resp.widget_info(|| WidgetInfo::labeled(Role::Status, true, &shown));
    let p = ui.painter();
    p.add(TOAST_SHADOW.as_shape(rect, CornerRadius::same(TOAST_RADIUS)));
    p.rect_filled(rect, TOAST_RADIUS, TOAST_FILL);
    p.rect_stroke(
        rect,
        TOAST_RADIUS,
        Stroke::new(BORDER_WIDTH, TOAST_OUTLINE),
        StrokeKind::Inside,
    );
    let text_h = text.size().y;
    p.galley(
        Pos2::new(rect.left() + TOAST_PADDING, rect.center().y - text_h / 2.0),
        text,
        Color32::PLACEHOLDER,
    );
    let Some(word) = undo else {
        return false;
    };
    let button = Rect::from_min_max(
        Pos2::new(
            rect.right() - end_pad - undo_w + TOAST_UNDO_GAP,
            rect.center().y - TOAST_UNDO_HEIGHT / 2.0,
        ),
        Pos2::new(
            rect.right() - end_pad,
            rect.center().y + TOAST_UNDO_HEIGHT / 2.0,
        ),
    );
    let b = ui.interact(button, ui.scope_id().with("undo"), Sense::click());
    b.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Undo"));
    let p = ui.painter();
    if b.is_pointer_button_down_on() {
        p.rect_filled(button, TOAST_UNDO_RADIUS, TOAST_UNDO_PRESSED);
    } else if b.hovered() {
        p.rect_filled(button, TOAST_UNDO_RADIUS, TOAST_UNDO_HOVER);
    }
    if b.has_focus() {
        paint_focus_ring(p, button, TOAST_UNDO_RADIUS);
    }
    let word_size = word.size();
    p.galley(
        button.center() - word_size / 2.0,
        word,
        Color32::PLACEHOLDER,
    );
    b.clicked()
}
