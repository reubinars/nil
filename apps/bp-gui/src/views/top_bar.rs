//! The top bar, which is also the window's title bar: the nil wordmark, back/forward, the Home / Albums /
//! Artists / Playlists tabs, search, the settings gear and the window buttons. Its empty space moves
//! the window.

use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Pos2, Response, Role, Sense, Stroke, Ui, Vec2,
    WidgetInfo, vec2,
};

use crate::state::nav::Tab;
use crate::theme::{DISABLED, RAISED, TAB_SIZE, TEXT, TEXT_2, TEXT_3, semibold};
use crate::theme::{
    SEARCH_FIELD_MARGIN, TOP_BAR_ARROW_SPACING, TOP_BAR_CONTROLS_GAP, TOP_BAR_GROUP_GAP,
    TOP_BAR_TAB_SPACING, TOP_BAR_TOOL_SPACING,
};
use crate::views::{window_controls, wordmark};

/// The search icon's box, its lens and where the lens sits from the box's centre, and
/// the handle's two ends from the lens's centre.
const SEARCH_ICON_SIDE: f32 = 16.0;
const SEARCH_LENS_RADIUS: f32 = 5.0;
const SEARCH_LENS_OFFSET: Vec2 = vec2(-1.5, -1.5);
const SEARCH_HANDLE: [Vec2; 2] = [vec2(3.6, 3.6), vec2(7.0, 7.0)];
const SEARCH_ICON_STROKE: f32 = 1.6;
/// Half a Back or Forward arrow's width and height, from the button's centre.
const ARROW_HALF_W: f32 = 3.0;
const ARROW_HALF_H: f32 = 6.0;
const ARROW_STROKE: f32 = 2.0;
/// The active tab's underline.
const TAB_UNDERLINE: f32 = 2.0;
/// The Settings button, a circle while Settings is open, and the gear's hub.
const GEAR_BUTTON: f32 = 34.0;
const GEAR_HUB_RADIUS: f32 = 2.8;
const GEAR_STROKE: f32 = 1.5;
/// A gear tooth's angle is cut into this many units.
const GEAR_TOOTH_UNITS: f32 = 4.0;
/// The gear's outline around one tooth: each point's angle in units from the tooth's
/// middle, and its radius.
const GEAR_TOOTH: [(f32, f32); 4] = [(-1.6, 6.6), (-0.8, 9.0), (0.8, 9.0), (1.6, 6.6)];

const ROUND: f32 = 32.0;
const SEARCH_WIDTH: f32 = 300.0;
const SEARCH_HEIGHT: f32 = 34.0;
const WORDMARK_HEIGHT: f32 = 26.0;

pub struct TopBarData {
    pub tab: Option<Tab>,
    /// One tab per plugin panel, after Playlists: (plugin folder name, label).
    pub plugins: Vec<(String, String)>,
    pub can_back: bool,
    pub can_forward: bool,
    pub settings_open: bool,
    /// The search page's query; empty on another page. The field shows it unless the
    /// user is typing in it.
    pub query: String,
}

pub enum TopBarAction {
    Back,
    Forward,
    Tab(Tab),
    /// The search field's text changed to this.
    QueryChanged(String),
    Settings,
}

/// The search field's id, for `Ctrl+F`.
pub fn search_id() -> egui::Id {
    egui::Id::unique("top_bar_search")
}

pub fn show(ui: &mut Ui, data: &TopBarData, query: &mut String) -> Option<TopBarAction> {
    let mut action = None;
    window_controls::drag_area(ui, ui.max_rect());
    ui.horizontal_centered(|ui| {
        ui.add_space(TOP_BAR_GROUP_GAP);
        wordmark::show(ui, WORDMARK_HEIGHT);
        ui.add_space(TOP_BAR_GROUP_GAP);
        ui.spacing_mut().item_spacing.x = TOP_BAR_ARROW_SPACING;
        if arrow_button(ui, "Back", false, data.can_back).clicked() {
            action = Some(TopBarAction::Back);
        }
        if arrow_button(ui, "Forward", true, data.can_forward).clicked() {
            action = Some(TopBarAction::Forward);
        }
        ui.add_space(TOP_BAR_GROUP_GAP);
        ui.spacing_mut().item_spacing.x = TOP_BAR_TAB_SPACING;
        for (tab, label) in [
            (Tab::Home, "Home"),
            (Tab::Albums, "Albums"),
            (Tab::Artists, "Artists"),
            (Tab::Playlists, "Playlists"),
        ] {
            if tab_button(ui, label, data.tab.as_ref() == Some(&tab)).clicked() {
                action = Some(TopBarAction::Tab(tab));
            }
        }
        for (id, label) in &data.plugins {
            let tab = Tab::Plugin(id.clone());
            if tab_button(ui, label, data.tab.as_ref() == Some(&tab)).clicked() {
                action = Some(TopBarAction::Tab(tab));
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let height = ui.available_height();
            let (rect, _) =
                ui.allocate_exact_size(vec2(window_controls::WIDTH, height), Sense::hover());
            window_controls::buttons(ui, rect);
            ui.add_space(TOP_BAR_CONTROLS_GAP);
            ui.spacing_mut().item_spacing.x = TOP_BAR_TOOL_SPACING;
            if gear_button(ui, data.settings_open).clicked() {
                action = Some(TopBarAction::Settings);
            }
            if search_field(ui, query).changed() {
                action = Some(TopBarAction::QueryChanged(query.clone()));
            }
        });
    });
    action
}

/// A round button with a chevron; `right` points it forward.
fn arrow_button(ui: &mut Ui, label: &str, right: bool, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ROUND, ROUND), sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.circle_filled(rect.center(), ROUND / 2.0, RAISED);
        let color = match (enabled, resp.hovered()) {
            (false, _) => DISABLED,
            (true, true) => TEXT,
            (true, false) => TEXT_2,
        };
        let c = rect.center();
        let d = if right { 1.0 } else { -1.0 };
        let stroke = Stroke::new(ARROW_STROKE, color);
        let tip = Pos2::new(c.x + ARROW_HALF_W * d, c.y);
        let tail = c.x - ARROW_HALF_W * d;
        p.line_segment([Pos2::new(tail, c.y - ARROW_HALF_H), tip], stroke);
        p.line_segment([tip, Pos2::new(tail, c.y + ARROW_HALF_H)], stroke);
    }
    resp
}

/// A text tab; the active one is bright with a white underline.
fn tab_button(ui: &mut Ui, label: &str, active: bool) -> Response {
    let font = FontId::new(TAB_SIZE, semibold());
    let color = if active { TEXT } else { TEXT_2 };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let height = ui.available_height();
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x, height), Sense::click());
    resp.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Tab, true, label);
        info.selected = Some(active);
        info
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let color = if resp.hovered() { TEXT } else { color };
        let pos = Pos2::new(rect.left(), rect.center().y - galley.size().y / 2.0);
        p.galley(pos, galley, color);
        if active {
            let line = egui::Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - TAB_UNDERLINE),
                rect.right_bottom(),
            );
            p.rect_filled(line, CornerRadius::ZERO, TEXT);
        }
    }
    resp
}

fn search_field(ui: &mut Ui, query: &mut String) -> Response {
    let frame = egui::Frame::new()
        .fill(RAISED)
        .corner_radius(SEARCH_HEIGHT / 2.0)
        .inner_margin(SEARCH_FIELD_MARGIN);
    frame
        .show(ui, |ui| {
            ui.set_width(SEARCH_WIDTH - SEARCH_FIELD_MARGIN.sum().x);
            ui.set_height(SEARCH_HEIGHT);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                search_icon(ui);
                let edit = egui::TextEdit::singleline(query)
                    .id(search_id())
                    .hint_text(egui::RichText::new("Search artists, albums, tracks").color(TEXT_3))
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY);
                let resp = ui.add(edit);
                ui.ctx()
                    .accesskit_node_builder(resp.id, |b| b.set_label("Search"));
                resp
            })
            .inner
        })
        .inner
}

fn search_icon(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(SEARCH_ICON_SIDE), Sense::hover());
    let p = ui.painter();
    let stroke = Stroke::new(SEARCH_ICON_STROKE, TEXT_3);
    let c = rect.center() + SEARCH_LENS_OFFSET;
    p.circle_stroke(c, SEARCH_LENS_RADIUS, stroke);
    p.line_segment([c + SEARCH_HANDLE[0], c + SEARCH_HANDLE[1]], stroke);
}

/// A painted gear; highlighted while Settings is open.
fn gear_button(ui: &mut Ui, open: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(GEAR_BUTTON, GEAR_BUTTON), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Settings"));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if open {
            p.circle_filled(rect.center(), GEAR_BUTTON / 2.0, RAISED);
        }
        let color = if open || resp.hovered() { TEXT } else { TEXT_2 };
        let c = rect.center();
        // Eight square teeth around a ring: outline traced at two radii.
        let teeth = 8;
        let mut pts = Vec::with_capacity(teeth * 4);
        for i in 0..teeth {
            let a = i as f32 * std::f32::consts::TAU / teeth as f32;
            let unit = std::f32::consts::TAU / teeth as f32 / GEAR_TOOTH_UNITS;
            for (units, r) in GEAR_TOOTH {
                pts.push(c + egui::Vec2::angled(a + unit * units) * r);
            }
        }
        p.add(egui::Shape::closed_line(
            pts,
            Stroke::new(GEAR_STROKE, color),
        ));
        p.circle_stroke(c, GEAR_HUB_RADIUS, Stroke::new(GEAR_STROKE, color));
    }
    resp
}
