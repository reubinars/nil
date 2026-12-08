//! The device list that opens from the pill's device button: how the playing track
//! reaches the output, then pick an output, or go to its capabilities in Settings.

use bp_core::{DeviceId, DeviceInfo};
use egui::{
    Align2, CornerRadius, FontId, Pos2, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, vec2,
};

use crate::state::size_class::SizeClass;
use crate::theme::RULE_WIDTH;
use crate::theme::{
    BORDER, DEVICE_LIST_HEADING_SIZE, DEVICE_LIST_LINK_SIZE, DEVICE_LIST_ROW_SIZE, HOVER,
    MENU_ROW_RADIUS, MENU_ROW_SPACING, SELECTED, TEXT, TEXT_2, TEXT_3, semibold,
};
use crate::theme::{DEVICE_LIST_BADGE_SIZE, DEVICE_LIST_PATH_GAP, SIGNAL_PATH_SIZE};
use crate::theme::{MENU_ROW_PADDING, MENU_SEPARATOR_HEIGHT, MENU_SEPARATOR_INSET};
use crate::views::truncated;

/// The dot beside the selected output.
const SELECTED_DOT_RADIUS: f32 = 4.0;
/// The dot's centre and the check's, from the row's left and right edges.
const SELECTED_DOT_X: f32 = 14.0;
const CHECK_X: f32 = 16.0;
/// The check's two strokes, from its centre: down to the corner, then up.
const CHECK: [Vec2; 3] = [vec2(-5.0, 0.0), vec2(-1.5, 3.5), vec2(5.0, -4.0)];
const CHECK_STROKE: f32 = 1.8;
/// Where an output's name starts, past the dot, and the width kept for the check.
const NAME_X: f32 = 28.0;
const CHECK_SPACE: f32 = 30.0;
/// The "OUTPUT" heading's row, and the capabilities link's.
const HEADING_HEIGHT: f32 = 26.0;
const LINK_ROW_HEIGHT: f32 = 36.0;

/// Inner width; the popup frame adds its margin.
pub(crate) const WIDTH: f32 = 268.0;
pub(crate) const ROW_HEIGHT: f32 = 40.0;

/// The outputs to pick from.
pub struct DeviceListData<'a> {
    pub devices: &'a [DeviceInfo],
    pub selected: Option<&'a DeviceId>,
    /// The window's size class.
    pub size_class: SizeClass,
    /// How the loaded track reaches the output; `None` with no track loaded.
    pub output: Option<OutputPath>,
}

/// The loaded track's way to the output: the badge, the signal path and the underruns.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputPath {
    /// "Bit-perfect" or "Not bit-perfect"; `None` until the engine says.
    pub badge: Option<&'static str>,
    /// `FLAC 24bit 192.0kHz ▸ DAC A 32bit ▸ Exclusive ▸ Bit-perfect`.
    pub path: String,
    pub underruns: u64,
}

pub enum DeviceListAction {
    Select(DeviceId),
    Capabilities,
}

pub fn show(ui: &mut Ui, data: &DeviceListData) -> Option<DeviceListAction> {
    let mut action = None;
    ui.set_width(WIDTH);
    ui.spacing_mut().item_spacing.y = MENU_ROW_SPACING;
    if let Some(output) = &data.output {
        heading(ui, "SIGNAL PATH");
        output_path(ui, output);
        separator(ui);
    }
    heading(ui, "OUTPUT");
    for d in data.devices {
        let is_selected = data.selected == Some(&d.id);
        if device_row(ui, &d.name, is_selected).clicked() && !is_selected {
            action = Some(DeviceListAction::Select(d.id.clone()));
        }
    }
    separator(ui);
    if link_row(ui, "Device capabilities…").clicked() {
        action = Some(DeviceListAction::Capabilities);
    }
    action
}

/// A section's caps heading: "SIGNAL PATH", "OUTPUT".
fn heading(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, HEADING_HEIGHT), Sense::hover());
    ui.painter().text(
        Pos2::new(rect.left() + MENU_ROW_PADDING, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::new(DEVICE_LIST_HEADING_SIZE, semibold()),
        TEXT_3,
    );
}

fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, MENU_SEPARATOR_HEIGHT), Sense::hover());
    ui.painter().hline(
        rect.x_range().shrink(MENU_SEPARATOR_INSET),
        rect.center().y,
        Stroke::new(RULE_WIDTH, BORDER),
    );
}

/// The badge, then the whole signal path wrapped to the list's width, then the
/// underruns when there were any.
fn output_path(ui: &mut Ui, output: &OutputPath) {
    let inner = WIDTH - 2.0 * MENU_ROW_PADDING;
    let lines = [
        output.badge.map(|b| {
            (
                b.to_owned(),
                FontId::new(DEVICE_LIST_BADGE_SIZE, semibold()),
                TEXT,
            )
        }),
        // Monospace: Inter has no "▸".
        Some((
            output.path.clone(),
            FontId::monospace(SIGNAL_PATH_SIZE),
            TEXT_2,
        )),
        (output.underruns > 0).then(|| {
            (
                format!("underruns: {}", output.underruns),
                FontId::monospace(SIGNAL_PATH_SIZE),
                TEXT_2,
            )
        }),
    ];
    for (text, font, color) in lines.into_iter().flatten() {
        let galley = ui.painter().layout(text.clone(), font, color, inner);
        let size = vec2(WIDTH, galley.size().y);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
        ui.painter().galley(
            Pos2::new(rect.left() + MENU_ROW_PADDING, rect.top()),
            galley,
            color,
        );
    }
    ui.add_space(DEVICE_LIST_PATH_GAP);
}

/// A device; the selected one has a dot and a check.
fn device_row(ui: &mut Ui, name: &str, selected: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH, ROW_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(MENU_ROW_RADIUS), SELECTED);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(MENU_ROW_RADIUS), HOVER);
    }
    let cy = rect.center().y;
    if selected {
        p.circle_filled(
            Pos2::new(rect.left() + SELECTED_DOT_X, cy),
            SELECTED_DOT_RADIUS,
            TEXT,
        );
        let c = Pos2::new(rect.right() - CHECK_X, cy);
        let stroke = Stroke::new(CHECK_STROKE, TEXT);
        p.line_segment([c + CHECK[0], c + CHECK[1]], stroke);
        p.line_segment([c + CHECK[1], c + CHECK[2]], stroke);
    }
    let color = if selected { TEXT } else { TEXT_2 };
    let text_x = rect.left() + NAME_X;
    let galley = truncated(
        ui,
        name,
        FontId::proportional(DEVICE_LIST_ROW_SIZE),
        color,
        rect.right() - text_x - CHECK_SPACE,
    );
    let pos = Pos2::new(text_x, cy - galley.size().y / 2.0);
    ui.painter().galley(pos, galley, color);
    resp
}

fn link_row(ui: &mut Ui, text: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH, LINK_ROW_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(MENU_ROW_RADIUS), HOVER);
    }
    let color = if resp.hovered() { TEXT } else { TEXT_2 };
    p.text(
        Pos2::new(rect.left() + MENU_ROW_PADDING, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(DEVICE_LIST_LINK_SIZE),
        color,
    );
    resp
}
