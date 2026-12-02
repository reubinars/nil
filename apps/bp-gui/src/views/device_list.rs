//! The device list that opens from the bar's device button: pick an output, or go to
//! its capabilities in Settings.

use bp_core::{DeviceId, DeviceInfo};
use egui::{
    Align2, CornerRadius, FontId, Pos2, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, vec2,
};

use crate::theme::RULE_WIDTH;
use crate::theme::{
    BORDER, DEVICE_LIST_HEADING_SIZE, DEVICE_LIST_LINK_SIZE, DEVICE_LIST_ROW_SIZE, HOVER,
    MENU_ROW_RADIUS, MENU_ROW_SPACING, RAISED, TEXT, TEXT_2, TEXT_3, semibold,
};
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
}

pub enum DeviceListAction {
    Select(DeviceId),
    Capabilities,
}

pub fn show(ui: &mut Ui, data: &DeviceListData) -> Option<DeviceListAction> {
    let mut action = None;
    ui.set_width(WIDTH);
    ui.spacing_mut().item_spacing.y = MENU_ROW_SPACING;
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, HEADING_HEIGHT), Sense::hover());
    ui.painter().text(
        Pos2::new(rect.left() + MENU_ROW_PADDING, rect.center().y),
        Align2::LEFT_CENTER,
        "OUTPUT",
        FontId::new(DEVICE_LIST_HEADING_SIZE, semibold()),
        TEXT_3,
    );
    for d in data.devices {
        let is_selected = data.selected == Some(&d.id);
        if device_row(ui, &d.name, is_selected).clicked() && !is_selected {
            action = Some(DeviceListAction::Select(d.id.clone()));
        }
    }
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, MENU_SEPARATOR_HEIGHT), Sense::hover());
    ui.painter().hline(
        rect.x_range().shrink(MENU_SEPARATOR_INSET),
        rect.center().y,
        Stroke::new(RULE_WIDTH, BORDER),
    );
    if link_row(ui, "Device capabilities…").clicked() {
        action = Some(DeviceListAction::Capabilities);
    }
    action
}

/// A device; the selected one has a dot and a check.
fn device_row(ui: &mut Ui, name: &str, selected: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH, ROW_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(MENU_ROW_RADIUS), RAISED);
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
