//! The Fluent dialog every dialog shares: a titled card over a dimmed window, with a
//! footer of two equal buttons, the action and Cancel. Esc cancels it; a click on the
//! smoke does nothing, so a stray click keeps what was typed. A destructive dialog
//! opens with Cancel focused, so an Enter pressed by accident destroys nothing. As in
//! Fluent, the focused button's ring shows only once the keyboard moves focus: a dialog
//! opens with a button focused for Enter, but no ring.

use egui::{
    Align, Context, CornerRadius, FontId, Frame, Id, Key, Layout, Margin, Modal, Response, Sense,
    Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo, vec2,
};

use crate::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_PRESSED, BORDER_WIDTH, CONTROL_RADIUS, DISABLED, ON_ACCENT,
    PRESSED, RAISED, RAISED_HOVER, RULE_WIDTH, SHADOW_DIALOG, STROKE, SURFACE_RADIUS, TEXT,
    paint_focus_ring, semibold,
};
use crate::theme::{
    DIALOG, DIALOG_BODY_SPACING, DIALOG_BUTTON_GAP, DIALOG_BUTTON_SIZE, DIALOG_CONTROL_HEIGHT,
    DIALOG_FIELD, DIALOG_FIELD_FOCUSED, DIALOG_FIELD_PADDING, DIALOG_FOOTER, DIALOG_FOOTER_PADDING,
    DIALOG_MARGIN, DIALOG_MAX_W, DIALOG_SMOKE, DIALOG_STROKE, DIALOG_TITLE_GAP, DIALOG_TITLE_SIZE,
    DIALOG_WINDOW_MARGIN,
};

/// One dialog: its title, which also names it to a screen reader, and its action.
pub struct Dialog<'a> {
    id: Id,
    title: &'a str,
    primary: &'a str,
    primary_enabled: bool,
    focus: Focus,
    /// The footer has only the action, which closes the dialog: no Cancel.
    single: bool,
}

/// What takes focus when a dialog opens.
#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Primary,
    Cancel,
    Body,
}

impl<'a> Dialog<'a> {
    pub fn new(id_salt: &str, title: &'a str, primary: &'a str) -> Self {
        Dialog {
            id: Id::unique(("dialog", id_salt)),
            title,
            primary,
            primary_enabled: true,
            focus: Focus::Primary,
            single: false,
        }
    }

    /// Whether the action can be taken now.
    pub fn primary_enabled(mut self, enabled: bool) -> Self {
        self.primary_enabled = enabled;
        self
    }

    /// The body takes focus when the dialog opens, rather than the action.
    pub fn focus_body(mut self) -> Self {
        self.focus = Focus::Body;
        self
    }

    /// The action destroys or overwrites something, so Cancel takes focus when the
    /// dialog opens.
    pub fn destructive(mut self) -> Self {
        self.focus = Focus::Cancel;
        self
    }

    /// A dialog with nothing to cancel, such as one that only shows something: its
    /// footer has the one button, across its width.
    pub fn single(mut self) -> Self {
        self.single = true;
        self
    }

    /// Draws the dialog with `body` under the title. `Some(true)` = the action was
    /// taken, `Some(false)` = cancelled.
    pub fn show(self, ctx: &Context, body: impl FnOnce(&mut Ui)) -> Option<bool> {
        let width = DIALOG_MAX_W.min(ctx.content_rect().width() - DIALOG_WINDOW_MARGIN);
        let opening = just_opened(ctx, self.id.with(self.primary));
        let ring = keyboard_moved_focus(ctx, self.id.with("keyboard"), opening);
        let mut answer = None;
        let frame = Frame::new()
            .fill(DIALOG)
            .stroke(Stroke::new(BORDER_WIDTH, DIALOG_STROKE))
            .corner_radius(CornerRadius::same(SURFACE_RADIUS))
            .shadow(SHADOW_DIALOG);
        let modal = Modal::new(self.id)
            .area(Modal::default_area(self.id).accessible_name(self.title))
            .backdrop_color(DIALOG_SMOKE)
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 0.0;
                Frame::new().inner_margin(DIALOG_MARGIN).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    title(ui, self.title);
                    ui.add_space(DIALOG_TITLE_GAP);
                    ui.spacing_mut().item_spacing.y = DIALOG_BODY_SPACING;
                    body(ui);
                });
                answer = footer(ui, &self, opening, ring);
            });
        let esc = modal.should_close() && !modal.backdrop_response.clicked();
        if esc && answer.is_none() {
            answer = Some(false);
        }
        answer
    }
}

/// Whether the dialog `id` was not shown on the last pass, so it opens on this one.
fn just_opened(ctx: &Context, id: Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let last = ctx.data_mut(|d| {
        let last = d.get_temp::<u64>(id);
        d.insert_temp(id, pass);
        last
    });
    last.is_none_or(|l| l + 1 != pass)
}

/// Whether the keyboard has moved focus (Tab, Shift+Tab or an arrow) since the dialog
/// `id` opened; until it has, a focused button draws no ring.
fn keyboard_moved_focus(ctx: &Context, id: Id, opening: bool) -> bool {
    let moved = ctx.input(|i| {
        [
            Key::Tab,
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
        ]
        .into_iter()
        .any(|k| i.key_pressed(k))
    });
    ctx.data_mut(|d| {
        let seen = !opening && d.get_temp::<bool>(id).unwrap_or(false);
        d.insert_temp(id, seen || moved);
        seen || moved
    })
}

/// The title, drawn rather than labelled: the dialog itself carries it as its name.
fn title(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout(
        text.to_owned(),
        FontId::new(DIALOG_TITLE_SIZE, semibold()),
        TEXT,
        ui.available_width(),
    );
    let (_, rect) = ui.allocate_space(galley.size());
    ui.painter().galley(rect.min, galley, TEXT);
}

fn footer(ui: &mut Ui, dialog: &Dialog<'_>, opening: bool, ring: bool) -> Option<bool> {
    let mut answer = None;
    Frame::new()
        .fill(DIALOG_FOOTER)
        .corner_radius(CornerRadius {
            nw: 0,
            ne: 0,
            sw: SURFACE_RADIUS,
            se: SURFACE_RADIUS,
        })
        .inner_margin(Margin {
            top: DIALOG_FOOTER_PADDING as i8,
            bottom: DIALOG_FOOTER_PADDING as i8,
            ..DIALOG_MARGIN
        })
        .show(ui, |ui| {
            let full = ui.max_rect();
            ui.painter().hline(
                full.x_range(),
                full.top() - DIALOG_FOOTER_PADDING + RULE_WIDTH / 2.0,
                Stroke::new(RULE_WIDTH, STROKE),
            );
            ui.set_width(ui.available_width());
            let w = if dialog.single {
                ui.available_width()
            } else {
                (ui.available_width() - DIALOG_BUTTON_GAP) / 2.0
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = DIALOG_BUTTON_GAP;
                let primary = button(ui, dialog.primary, true, dialog.primary_enabled, w, ring);
                let cancel = (!dialog.single).then(|| button(ui, "Cancel", false, true, w, ring));
                if opening {
                    match (dialog.focus, &cancel) {
                        (Focus::Cancel, Some(cancel)) => cancel.request_focus(),
                        (Focus::Body, _) => {}
                        _ => primary.request_focus(),
                    }
                }
                if primary.clicked() {
                    answer = Some(true);
                }
                if cancel.is_some_and(|c| c.clicked()) {
                    answer = Some(false);
                }
            });
        });
    answer
}

/// A footer button: the accent for the action, a raised fill for Cancel. Focused, it
/// draws its ring only when `ring`, once the keyboard has moved focus.
fn button(
    ui: &mut Ui,
    label: &str,
    primary: bool,
    enabled: bool,
    width: f32,
    ring: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, DIALOG_CONTROL_HEIGHT), sense);
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let held = resp.is_pointer_button_down_on();
    let (fill, text) = match (primary, enabled) {
        (_, false) => (RAISED, DISABLED),
        (true, _) if held => (ACCENT_PRESSED, ON_ACCENT),
        (true, _) if resp.hovered() => (ACCENT_HOVER, ON_ACCENT),
        (true, _) => (ACCENT, ON_ACCENT),
        (false, _) if held => (PRESSED, TEXT),
        (false, _) if resp.hovered() => (RAISED_HOVER, TEXT),
        (false, _) => (RAISED, TEXT),
    };
    let p = ui.painter();
    let radius = CornerRadius::same(CONTROL_RADIUS);
    p.rect_filled(rect, radius, fill);
    if !primary {
        p.rect_stroke(
            rect,
            radius,
            Stroke::new(BORDER_WIDTH, STROKE),
            StrokeKind::Inside,
        );
    }
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(DIALOG_BUTTON_SIZE),
        text,
    );
    if ring && resp.has_focus() {
        paint_focus_ring(ui.painter(), rect, CONTROL_RADIUS);
    }
    resp
}

/// A dialog's text field, labelled `label`. Focus shows as a brighter fill, as the
/// search field's does.
pub fn field(ui: &mut Ui, text: &mut String, label: &str) -> Response {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), DIALOG_CONTROL_HEIGHT),
        Sense::hover(),
    );
    let radius = CornerRadius::same(CONTROL_RADIUS);
    // Filled once the text edit says whether it has focus.
    let fill = ui.painter().add(Shape::Noop);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(BORDER_WIDTH, STROKE),
        StrokeKind::Inside,
    );
    let inner = rect.shrink2(vec2(DIALOG_FIELD_PADDING, 0.0));
    let resp = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .font(FontId::proportional(DIALOG_BUTTON_SIZE))
                        .desired_width(inner.width())
                        .align(egui::Align2::LEFT_CENTER),
                )
            },
        )
        .inner;
    ui.ctx()
        .accesskit_node_builder(resp.id, |b| b.set_label(label));
    let color = if resp.has_focus() {
        DIALOG_FIELD_FOCUSED
    } else {
        DIALOG_FIELD
    };
    ui.painter()
        .set(fill, Shape::rect_filled(rect, radius, color));
    resp
}
