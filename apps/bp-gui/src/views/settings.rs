//! The settings page: a side nav of settings categories, and the chosen one's cards.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bp_core::{DeviceId, DeviceInfo};
use egui::{
    Align, Align2, Color32, Context, CornerRadius, EventFilter, FontId, Frame, Id, Key, Layout,
    Modifiers, Pos2, Rect, Response, RichText, Role, Sense, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use crate::backend::ScanStatus;
use crate::fmt::khz_short;
use crate::plugins::host::{PluginInfo, Status};
use crate::plugins::panel::Panel;
use crate::plugins::rpc::Permission;
use crate::state::caps_table::CapTable;
use crate::state::settings_category::SettingsCategory;
use crate::state::size_class::SizeClass;
use crate::theme::{
    BORDER_WIDTH, MOTION_FAST, PLUGIN_STDERR_SIZE, TEXT, TEXT_2, TEXT_ON_PRIMARY, WIDGET_RADIUS,
    paint_focus_ring, semibold,
};
use crate::theme::{
    SETTINGS_ACCEPTED, SETTINGS_ACTIONS_PADDING, SETTINGS_CARD_COLUMN_GAP, SETTINGS_CARD_CORNER,
    SETTINGS_CARD_DESCRIPTION_SIZE, SETTINGS_CARD_FILL, SETTINGS_CARD_HOVER, SETTINGS_CARD_OUTLINE,
    SETTINGS_CARD_PADDING, SETTINGS_CARD_SPACING, SETTINGS_CARD_TITLE_SIZE, SETTINGS_CHIP_ON,
    SETTINGS_CHIP_ON_TEXT, SETTINGS_CHIP_OUTLINE, SETTINGS_CHIP_PADDING, SETTINGS_CHIP_RADIUS,
    SETTINGS_CHIP_SIZE, SETTINGS_CONTROL_GAP, SETTINGS_ENCODING_SIZE, SETTINGS_ERROR_FILL,
    SETTINGS_ERROR_INSET, SETTINGS_ERROR_OUTLINE, SETTINGS_ERROR_PADDING, SETTINGS_EXPANDER_FILL,
    SETTINGS_EXPANDER_RULE, SETTINGS_INFO_FILL, SETTINGS_INFO_OUTLINE, SETTINGS_INFO_PADDING,
    SETTINGS_INFO_SIZE, SETTINGS_KEY_GAP, SETTINGS_KEY_PADDING, SETTINGS_KEY_SIZE,
    SETTINGS_MATRIX_PADDING, SETTINGS_NAV_CURRENT, SETTINGS_NAV_GAP_MEDIUM, SETTINGS_NAV_HOVER,
    SETTINGS_NAV_ICON_GAP, SETTINGS_NAV_INDICATOR, SETTINGS_NAV_INDICATOR_RADIUS,
    SETTINGS_NAV_ITEM_GAP, SETTINGS_NAV_ITEM_PADDING, SETTINGS_NAV_ITEM_RADIUS,
    SETTINGS_NAV_ITEM_SIZE, SETTINGS_NAV_TITLE_GAP, SETTINGS_NAV_TITLE_INSET,
    SETTINGS_NAV_TITLE_SIZE, SETTINGS_NOT_ACCEPTED, SETTINGS_PATH_SIZE, SETTINGS_PROGRESS_DONE,
    SETTINGS_PROGRESS_RADIUS, SETTINGS_PROGRESS_TRACK, SETTINGS_RATE_SIZE, SETTINGS_ROW_LINE_GAP,
    SETTINGS_ROW_NOTE_SIZE, SETTINGS_ROW_PADDING, SETTINGS_ROW_SIZE, SETTINGS_STATUS_CRASHED,
    SETTINGS_STATUS_OFF, SETTINGS_STATUS_RUNNING, SETTINGS_SWITCH_DISABLED_OPACITY,
    SETTINGS_SWITCH_GAP, SETTINGS_SWITCH_KNOB_OFF, SETTINGS_SWITCH_KNOB_ON,
    SETTINGS_SWITCH_OUTLINE, SETTINGS_SWITCH_OUTLINE_WIDTH, SETTINGS_SWITCH_SIZE,
    SETTINGS_SWITCH_TRACK_ON, SETTINGS_TITLE_GAP, settings_nav_gap, settings_nav_width,
    settings_progress_width,
};
use crate::views::dialog::Dialog;
use crate::views::heading;
use crate::views::icons::{self, Icon};
use crate::views::panel::{self as panel_view, PanelAction};

/// The widest the cards grow.
const CONTENT_MAX: f32 = 1000.0;
/// The side nav's width at Medium, where it shows icons only.
const NAV_ICONS_ONLY: f32 = 44.0;
/// A nav item's height, and its icon's side.
const NAV_ITEM_HEIGHT: f32 = 36.0;
const NAV_ICON: f32 = 18.0;
/// The current item's accent bar.
const NAV_INDICATOR: Vec2 = vec2(3.0, 16.0);
/// A card's row is at least this tall inside its padding, so one-line cards match.
const CARD_ROW_HEIGHT: f32 = 44.0;
/// A card's icon, and an expander's chevron.
const CARD_ICON: f32 = 20.0;
const CHEVRON: f32 = 16.0;
/// The output device picker's width.
const DEVICE_COMBO_W: f32 = 300.0;
/// The switch's track, its knob's radius off and hovered, and room for "On" / "Off".
const SWITCH_TRACK: Vec2 = vec2(40.0, 20.0);
const KNOB_RADIUS: f32 = 6.0;
const KNOB_HOVER_RADIUS: f32 = 7.0;
const ON_OFF_WIDTH: f32 = 26.0;
/// The capability matrix: the encoding column, a row's height, the widest a rate's
/// column grows, and a mark's radius.
const ENCODING_COLUMN: f32 = 56.0;
const MATRIX_ROW: f32 = 24.0;
const RATE_COLUMN_MAX: f32 = 56.0;
const MARK_RADIUS: f32 = 4.0;
/// A DSD chip's height.
const CHIP_HEIGHT: f32 = 22.0;
/// The scan's progress bar's height.
const PROGRESS_HEIGHT: f32 = 4.0;
/// A plugin status dot's radius.
const STATUS_DOT_RADIUS: f32 = 3.5;
const STATUS_DOT_BOX: f32 = 12.0;

/// How long a folder's existence check is reused.
const EXISTS_TTL: Duration = Duration::from_secs(1);
/// Height of the unreadable files list before it scrolls.
const UNREADABLE_HEIGHT: f32 = 200.0;
/// Height of a crashed plugin's stderr block before it scrolls.
const STDERR_HEIGHT: f32 = 160.0;

/// What the plugin API documentation says; plugin authors start here.
const PLUGIN_API_URL: &str = "https://github.com/reubinars/nil/blob/main/PLUGIN-API.md";
const SOURCE_URL: &str = "https://github.com/reubinars/nil";
const RELEASES_URL: &str = "https://github.com/reubinars/nil/releases";
/// The warning every owner sees before trusting a plugin.
const PLUGIN_WARNING: &str = "A plugin is an ordinary program running as you. Permissions limit what it can do through nil, not what it can do on your PC.";
const DOP_WARNING: &str = "Only turn this on if your DAC decodes DSD over PCM (DoP). A DAC that doesn't plays DSD tracks as hiss instead of music, with a strong high-frequency tone you can't hear that can strain speakers at high volume.";

type ExistsCache = HashMap<PathBuf, (Instant, bool)>;

/// Whether `path` exists, hitting the filesystem at most once per second per path.
fn exists_cached(ctx: &Context, path: &Path) -> bool {
    let id = Id::NULL.with("settings-exists");
    let now = Instant::now();
    ctx.data_mut(|d| {
        let cache = d.get_temp_mut_or_default::<ExistsCache>(id);
        if let Some((at, ok)) = cache.get(path)
            && now.duration_since(*at) < EXISTS_TTL
        {
            return *ok;
        }
        let ok = path.exists();
        cache.insert(path.to_path_buf(), (now, ok));
        ok
    })
}

/// The Library card's Data.
pub struct LibraryData<'a> {
    pub folders: Vec<PathBuf>,
    pub scan: ScanStatus,
    /// The files the last scan couldn't read, with the reason; empty unless the scan
    /// is done and some were unreadable.
    pub unreadable: &'a [(PathBuf, String)],
}

pub struct SettingsData<'a> {
    pub devices: &'a [DeviceInfo],
    pub selected: Option<&'a DeviceId>,
    /// The selected device's capabilities.
    pub table: Option<&'a CapTable>,
    /// The folder holding `data\`, `plugins\` and the rest of nil's files.
    pub home: &'a Path,
    /// Why `home` is not beside the exe, when it is not.
    pub home_note: Option<&'a str>,
    /// Where plugin logs are written (`plugins\<folder>.log` inside).
    pub logs_dir: &'a Path,
    pub plugins: &'a [PluginInfo],
    /// A plugin whose switch change could not be saved, and why: `(folder, message)`.
    pub plugin_error: Option<(&'a str, &'a str)>,
    /// The panels plugins show in their entry, by plugin folder name.
    pub plugin_panels: &'a BTreeMap<String, Panel>,
    /// The window's size class.
    pub size_class: SizeClass,
    /// The settings category shown.
    pub category: SettingsCategory,
    /// Whether motion is off, which the Animation effects switch shows.
    pub motion_off: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SettingsAction {
    /// A settings category was chosen in the side nav.
    Category(SettingsCategory),
    /// The Animation effects switch was changed: `true` turns motion off.
    SetMotionOff(bool),
    /// Add folder… was clicked: the folder picker opens, and the folder picked is added.
    AddFolder,
    Rescan,
    RemoveFolder(PathBuf),
    SelectDevice(DeviceId),
    Reprobe(DeviceId),
    /// The DoP switch was turned off, or on and confirmed.
    SetDop {
        id: DeviceId,
        enabled: bool,
    },
    OpenFolder(PathBuf),
    OpenFile(PathBuf),
    /// The switch was turned off, or on and confirmed.
    PluginEnable {
        folder: String,
        on: bool,
    },
    PluginRestart(String),
    /// An element of the plugin's settings panel was used: `params` is `{id, value?}`.
    PanelEvent {
        folder: String,
        params: serde_json::Value,
    },
}

pub fn view(ui: &mut Ui, data: &SettingsData, library: &LibraryData) -> Option<SettingsAction> {
    let width = ui.ctx().content_rect().width();
    let medium = data.size_class == SizeClass::Medium;
    let (nav_width, gap) = if medium {
        (NAV_ICONS_ONLY, SETTINGS_NAV_GAP_MEDIUM)
    } else {
        (settings_nav_width(width), settings_nav_gap(width))
    };
    let mut action = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.vertical(|ui| {
            ui.set_width(nav_width);
            action = side_nav(ui, data.category, medium);
        });
        ui.add_space(gap);
        ui.vertical(|ui| {
            egui::ScrollArea::vertical()
                .id_salt("settings")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width().min(CONTENT_MAX));
                    heading(ui, data.category.label(), None);
                    ui.add_space(SETTINGS_TITLE_GAP);
                    ui.spacing_mut().item_spacing.y = SETTINGS_CARD_SPACING;
                    let chosen = match data.category {
                        SettingsCategory::Audio => audio(ui, data),
                        SettingsCategory::Library => library_cards(ui, library),
                        SettingsCategory::Plugins => plugins(ui, data),
                        SettingsCategory::About => about(ui, data),
                    };
                    action = action.take().or(chosen);
                    ui.add_space(crate::views::bar::CLEARANCE);
                });
        });
    });
    action
}

fn category_icon(category: SettingsCategory) -> Icon {
    match category {
        SettingsCategory::Audio => Icon::Speaker,
        SettingsCategory::Library => Icon::MusicNote,
        SettingsCategory::Plugins => Icon::Plug,
        SettingsCategory::About => Icon::Info,
    }
}

fn nav_item_id(category: SettingsCategory) -> Id {
    Id::unique(("settings-nav", category.label()))
}

/// "Settings" over the four categories; at Medium the icons alone. Up and Down on a
/// focused item move to the next category and its item.
fn side_nav(ui: &mut Ui, current: SettingsCategory, medium: bool) -> Option<SettingsAction> {
    let mut action = None;
    if !medium {
        ui.horizontal(|ui| {
            ui.add_space(SETTINGS_NAV_TITLE_INSET);
            // The page's heading names the category; this title has no node of its own.
            let font = FontId::new(SETTINGS_NAV_TITLE_SIZE, semibold());
            paint_text(ui, "Settings", font, TEXT, false);
        });
        ui.add_space(SETTINGS_NAV_TITLE_GAP);
    }
    ui.spacing_mut().item_spacing.y = SETTINGS_NAV_ITEM_GAP;
    for category in SettingsCategory::ALL {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), NAV_ITEM_HEIGHT), Sense::hover());
        let resp = ui.interact(rect, nav_item_id(category), Sense::click());
        let is_current = category == current;
        resp.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Tab, true, category.label());
            info.selected = Some(is_current);
            info
        });
        if resp.clicked() && !is_current {
            action = Some(SettingsAction::Category(category));
        }
        if resp.has_focus() {
            let filter = EventFilter {
                vertical_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, filter));
            let step = ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    Some(category.next())
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    Some(category.previous())
                } else {
                    None
                }
            });
            if let Some(to) = step {
                action = Some(SettingsAction::Category(to));
                ui.memory_mut(|m| m.request_focus(nav_item_id(to)));
            }
        }
        paint_nav_item(ui, &resp, category, is_current, medium);
        if medium {
            resp.on_hover_text(category.label());
        }
    }
    action
}

fn paint_nav_item(
    ui: &Ui,
    resp: &Response,
    category: SettingsCategory,
    current: bool,
    medium: bool,
) {
    let rect = resp.rect;
    let p = ui.painter();
    let radius = CornerRadius::same(SETTINGS_NAV_ITEM_RADIUS);
    if current {
        p.rect_filled(rect, radius, SETTINGS_NAV_CURRENT);
        let bar = Rect::from_center_size(
            pos2(rect.left() + NAV_INDICATOR.x / 2.0, rect.center().y),
            NAV_INDICATOR,
        );
        p.rect_filled(
            bar,
            CornerRadius::same(SETTINGS_NAV_INDICATOR_RADIUS),
            SETTINGS_NAV_INDICATOR,
        );
    } else if resp.hovered() {
        p.rect_filled(rect, radius, SETTINGS_NAV_HOVER);
    }
    let icon_centre = if medium {
        rect.center()
    } else {
        pos2(
            rect.left() + SETTINGS_NAV_ITEM_PADDING + NAV_ICON / 2.0,
            rect.center().y,
        )
    };
    let icon_rect = Rect::from_center_size(icon_centre, Vec2::splat(NAV_ICON));
    icons::paint(ui, icon_rect, category_icon(category), current, TEXT);
    if !medium {
        p.text(
            pos2(icon_rect.right() + SETTINGS_NAV_ICON_GAP, rect.center().y),
            Align2::LEFT_CENTER,
            category.label(),
            FontId::proportional(SETTINGS_NAV_ITEM_SIZE),
            TEXT,
        );
    }
    if resp.has_focus() {
        paint_focus_ring(p, rect, SETTINGS_NAV_ITEM_RADIUS);
    }
}

/// Text laid out to the width left, wrapping. With `node`, it is a label screen readers
/// read; without, a control beside it already carries the words.
fn paint_text(ui: &mut Ui, text: &str, font: FontId, color: Color32, node: bool) -> Rect {
    let galley = ui
        .painter()
        .layout(text.to_owned(), font, color, ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    if node {
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    }
    ui.painter().galley(rect.min, galley, color);
    rect
}

fn card_title(ui: &mut Ui, text: &str, node: bool) {
    paint_text(
        ui,
        text,
        FontId::proportional(SETTINGS_CARD_TITLE_SIZE),
        TEXT,
        node,
    );
}

fn card_description(ui: &mut Ui, text: &str) {
    paint_text(
        ui,
        text,
        FontId::proportional(SETTINGS_CARD_DESCRIPTION_SIZE),
        TEXT_2,
        true,
    );
}

fn text_indent() -> f32 {
    f32::from(SETTINGS_ROW_PADDING.left - SETTINGS_CARD_PADDING.left)
}

/// A card's row: the icon and the text column at the left, the control at the right,
/// centred on each other.
fn card_row<R>(
    ui: &mut Ui,
    icon: Icon,
    text: impl FnOnce(&mut Ui),
    control: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        vec2(width, CARD_ROW_HEIGHT),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(SETTINGS_CONTROL_GAP, SETTINGS_ROW_LINE_GAP);
            let out = control(ui);
            ui.add_space(SETTINGS_CARD_COLUMN_GAP);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(CARD_ICON), Sense::hover());
                icons::paint(ui, rect, icon, false, TEXT);
                ui.add_space(text_indent() - CARD_ICON - ui.spacing().item_spacing.x);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = SETTINGS_ROW_LINE_GAP;
                    text(ui);
                });
            });
            out
        },
    )
    .inner
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(SETTINGS_CARD_FILL)
        .stroke(Stroke::new(BORDER_WIDTH, SETTINGS_CARD_OUTLINE))
        .corner_radius(CornerRadius::same(SETTINGS_CARD_CORNER))
}

/// A settings card of one row: icon, text, and its control at the right.
fn card<R>(
    ui: &mut Ui,
    icon: Icon,
    text: impl FnOnce(&mut Ui),
    control: impl FnOnce(&mut Ui) -> R,
) -> R {
    card_frame()
        .inner_margin(SETTINGS_CARD_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            card_row(ui, icon, text, control)
        })
        .inner
}

/// A card that opens to rows below its header: click the header to open or close it.
/// `title` names the header for screen readers and is painted without a node.
#[allow(clippy::too_many_arguments)]
fn expander<H, B: Default>(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    open_at_first: bool,
    icon: Icon,
    title: &str,
    text: impl FnOnce(&mut Ui),
    control: impl FnOnce(&mut Ui) -> H,
    body: impl FnOnce(&mut Ui) -> B,
) -> (H, B) {
    let id = ui.make_persistent_id(("settings-expander", id_salt));
    let open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(id))
        .unwrap_or(open_at_first);
    card_frame()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let header =
                ui.scope_builder(UiBuilder::new().id_salt(id).sense(Sense::click()), |ui| {
                    let hovered = ui.response().hovered();
                    let fill = if hovered {
                        SETTINGS_CARD_HOVER
                    } else {
                        Color32::TRANSPARENT
                    };
                    Frame::new()
                        .fill(fill)
                        .corner_radius(CornerRadius::same(SETTINGS_CARD_CORNER))
                        .inner_margin(SETTINGS_CARD_PADDING)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            card_row(ui, icon, text, |ui| {
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(CHEVRON), Sense::hover());
                                if open {
                                    icons::paint_upside_down(ui, rect, Icon::ChevronDown, TEXT);
                                } else {
                                    icons::paint(ui, rect, Icon::ChevronDown, false, TEXT);
                                }
                                control(ui)
                            })
                        })
                        .inner
                });
            let resp = &header.response;
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, title));
            ui.ctx()
                .accesskit_node_builder(resp.id, |b| b.set_expanded(open));
            if resp.has_focus() {
                paint_focus_ring(ui.painter(), resp.rect, SETTINGS_CARD_CORNER);
            }
            if resp.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(id, !open));
            }
            let inner = if open {
                Frame::new()
                    .fill(SETTINGS_EXPANDER_FILL)
                    .corner_radius(CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: SETTINGS_CARD_CORNER,
                        se: SETTINGS_CARD_CORNER,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        body(ui)
                    })
                    .inner
            } else {
                B::default()
            };
            (header.inner, inner)
        })
        .inner
}

/// A rule across the expander, then a row padded to the text column.
fn row<R>(ui: &mut Ui, padding: egui::Margin, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (rule, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), BORDER_WIDTH), Sense::hover());
    ui.painter().rect_filled(rule, 0.0, SETTINGS_EXPANDER_RULE);
    Frame::new()
        .inner_margin(padding)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = SETTINGS_ROW_LINE_GAP;
            add(ui)
        })
        .inner
}

fn row_text(ui: &mut Ui, text: &str, color: Color32) {
    paint_text(
        ui,
        text,
        FontId::proportional(SETTINGS_ROW_SIZE),
        color,
        true,
    );
}

fn row_note(ui: &mut Ui, text: &str) {
    paint_text(
        ui,
        text,
        FontId::proportional(SETTINGS_ROW_NOTE_SIZE),
        TEXT_2,
        true,
    );
}

fn path_text(ui: &mut Ui, text: &str, color: Color32) {
    paint_text(ui, text, FontId::monospace(SETTINGS_PATH_SIZE), color, true);
}

/// The Fluent switch: "On" or "Off", then the track. Returns its response; a click
/// means the owner wants it the other way.
fn switch(ui: &mut Ui, on: bool, enabled: bool, label: &str) -> Response {
    let size = vec2(
        ON_OFF_WIDTH + SETTINGS_SWITCH_GAP + SWITCH_TRACK.x,
        SWITCH_TRACK.y,
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    resp.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Switch, enabled, label);
        info.selected = Some(on);
        info
    });
    let shown = ui
        .ctx()
        .animate_bool_with_time(resp.id, on, MOTION_FAST.secs(ui.ctx()));
    let mut p = ui.painter().clone();
    if !enabled {
        p.set_opacity(SETTINGS_SWITCH_DISABLED_OPACITY);
    }
    p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        if on { "On" } else { "Off" },
        FontId::proportional(SETTINGS_SWITCH_SIZE),
        TEXT,
    );
    let track = Rect::from_min_size(
        pos2(rect.right() - SWITCH_TRACK.x, rect.top()),
        SWITCH_TRACK,
    );
    let radius = CornerRadius::from(SWITCH_TRACK.y / 2.0);
    let knob_colour = if on {
        p.rect_filled(track, radius, SETTINGS_SWITCH_TRACK_ON);
        SETTINGS_SWITCH_KNOB_ON
    } else {
        p.rect_stroke(
            track,
            radius,
            Stroke::new(SETTINGS_SWITCH_OUTLINE_WIDTH, SETTINGS_SWITCH_OUTLINE),
            egui::StrokeKind::Inside,
        );
        SETTINGS_SWITCH_KNOB_OFF
    };
    let travel = SWITCH_TRACK.x - SWITCH_TRACK.y;
    let centre = pos2(
        track.left() + SWITCH_TRACK.y / 2.0 + travel * shown,
        track.center().y,
    );
    let knob = if enabled && resp.hovered() {
        KNOB_HOVER_RADIUS
    } else {
        KNOB_RADIUS
    };
    p.circle_filled(centre, knob, knob_colour);
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), track, radius);
    }
    resp
}

/// Output device, its capabilities and the DoP switch.
fn audio(ui: &mut Ui, data: &SettingsData) -> Option<SettingsAction> {
    let mut action = None;
    let name = data
        .selected
        .and_then(|id| data.devices.iter().find(|d| &d.id == id))
        .map_or("No output device", |d| d.name.as_str());
    card(
        ui,
        Icon::Speaker,
        |ui| {
            card_title(ui, "Output device", false);
            card_description(
                ui,
                "Where nil plays, sending each track's samples unchanged",
            );
        },
        |ui| {
            let combo = egui::ComboBox::from_id_salt("settings_output_device")
                .selected_text(name)
                .width(DEVICE_COMBO_W)
                .show_ui(ui, |ui| {
                    for d in data.devices {
                        let selected = data.selected == Some(&d.id);
                        if ui.selectable_label(selected, &d.name).clicked() && !selected {
                            action = Some(SettingsAction::SelectDevice(d.id.clone()));
                        }
                    }
                });
            ui.ctx()
                .accesskit_node_builder(combo.response.id, |b| b.set_label("Output device"));
        },
    );
    let (Some(table), Some(id)) = (data.table, data.selected) else {
        return action;
    };
    let (reprobe, _) = expander(
        ui,
        "capabilities",
        true,
        Icon::DataBars,
        "Capabilities",
        |ui| {
            card_title(ui, "Capabilities", false);
            card_description(ui, "What this device accepts, by rate and encoding");
        },
        |ui| ui.button("Re-probe").clicked(),
        |ui| matrix(ui, table),
    );
    if reprobe {
        action = Some(SettingsAction::Reprobe(id.clone()));
    }
    dop_card(ui, id, name, table).or(action)
}

/// The device whose "turn DoP on" confirmation is open.
fn dop_confirm_id() -> Id {
    Id::NULL.with("settings-dop-confirm")
}

/// The DoP card and its DSD rates; turning DoP on asks first.
fn dop_card(ui: &mut Ui, id: &DeviceId, name: &str, table: &CapTable) -> Option<SettingsAction> {
    let mut action = None;
    let description = if !table.dop_possible {
        "This device accepts no rate that carries DoP."
    } else if table.dop_on {
        "DSD tracks play as DSD, carried in PCM"
    } else {
        "DSD tracks play converted to PCM"
    };
    card_frame()
        .inner_margin(SETTINGS_CARD_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let resp = card_row(
                ui,
                Icon::MusicNote,
                |ui| {
                    card_title(ui, "DSD over PCM (DoP)", false);
                    card_description(ui, description);
                },
                // A device with no DoP rate cannot be turned on; one already on can be
                // turned off.
                |ui| {
                    switch(
                        ui,
                        table.dop_on,
                        table.dop_possible || table.dop_on,
                        "DSD over PCM (DoP)",
                    )
                },
            );
            if resp.clicked() {
                if table.dop_on {
                    action = Some(SettingsAction::SetDop {
                        id: id.clone(),
                        enabled: false,
                    });
                } else {
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(dop_confirm_id(), id.clone()));
                }
            }
            if !table.dsd.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(text_indent());
                    ui.spacing_mut().item_spacing.x = SETTINGS_CONTROL_GAP;
                    for (multiple, ok) in &table.dsd {
                        chip(ui, &format!("DSD{multiple}"), *ok);
                    }
                });
            }
        });
    let ctx = ui.ctx().clone();
    let pending: Option<DeviceId> = ctx.data(|d| d.get_temp(dop_confirm_id()));
    match pending {
        Some(p) if p == *id && table.dop_possible => match dop_confirm_dialog(&ctx, name) {
            Some(true) => {
                ctx.data_mut(|d| d.remove::<DeviceId>(dop_confirm_id()));
                action = Some(SettingsAction::SetDop {
                    id: id.clone(),
                    enabled: true,
                });
            }
            Some(false) => ctx.data_mut(|d| d.remove::<DeviceId>(dop_confirm_id())),
            None => {}
        },
        // Asked for another device, or one that can no longer take DoP.
        Some(_) => ctx.data_mut(|d| d.remove::<DeviceId>(dop_confirm_id())),
        None => {}
    }
    action
}

/// `Some(true)` = turn on, `Some(false)` = cancelled.
fn dop_confirm_dialog(ctx: &Context, name: &str) -> Option<bool> {
    let title = format!("Turn on DoP for {name}?");
    Dialog::new("dop-confirm", &title, "Turn on").show(ctx, |ui| {
        ui.label(DOP_WARNING);
    })
}

/// A DSD rate: filled when the device takes it over DoP, outlined when not.
fn chip(ui: &mut Ui, text: &str, ok: bool) {
    let font = FontId::proportional(SETTINGS_CHIP_SIZE);
    let colour = if ok { SETTINGS_CHIP_ON_TEXT } else { TEXT_2 };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, colour);
    let size = vec2(galley.size().x + 2.0 * SETTINGS_CHIP_PADDING, CHIP_HEIGHT);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.ctx().accesskit_node_builder(resp.id, |b| {
        b.set_description(if ok { "Accepted" } else { "Not accepted" });
    });
    let radius = CornerRadius::same(SETTINGS_CHIP_RADIUS);
    if ok {
        ui.painter().rect_filled(rect, radius, SETTINGS_CHIP_ON);
    } else {
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(BORDER_WIDTH, SETTINGS_CHIP_OUTLINE),
            egui::StrokeKind::Inside,
        );
    }
    let at = rect.center() - galley.size() / 2.0;
    ui.painter().galley(at, galley, colour);
}

/// Rates across, encodings down: a dot where the device accepts the pair, a ring where
/// not, then the key.
fn matrix(ui: &mut Ui, table: &CapTable) {
    row(ui, SETTINGS_MATRIX_PADDING, |ui| {
        let width = ui.available_width();
        let columns = table.rates.len().max(1) as f32;
        let column = ((width - ENCODING_COLUMN) / columns).min(RATE_COLUMN_MAX);
        let height = MATRIX_ROW * (table.rows.len() + 1) as f32;
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let cell = |c: usize, r: usize| {
            Rect::from_min_size(
                pos2(
                    rect.left() + ENCODING_COLUMN + column * c as f32,
                    rect.top() + MATRIX_ROW * r as f32,
                ),
                vec2(column, MATRIX_ROW),
            )
        };
        for (c, rate) in table.rates.iter().enumerate() {
            let text = khz_short(*rate);
            let at = cell(c, 0);
            matrix_text(
                ui,
                at,
                &text,
                SETTINGS_RATE_SIZE,
                Align2::CENTER_CENTER,
                true,
            );
        }
        for (r, (encoding, accepted)) in table.rows.iter().enumerate() {
            let at = Rect::from_min_size(
                pos2(rect.left(), rect.top() + MATRIX_ROW * (r + 1) as f32),
                vec2(ENCODING_COLUMN, MATRIX_ROW),
            );
            matrix_text(
                ui,
                at,
                encoding,
                SETTINGS_ENCODING_SIZE,
                Align2::LEFT_CENTER,
                false,
            );
            for (c, ok) in accepted.iter().enumerate() {
                let at = cell(c, r + 1);
                mark(ui, at.center(), *ok);
                let rate = table
                    .rates
                    .get(c)
                    .copied()
                    .map(khz_short)
                    .unwrap_or_default();
                let answer = if *ok { "yes" } else { "no" };
                let id = ui.scope_id().with(("cap", r, c));
                ui.interact(at, id, Sense::hover()).widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Cell,
                        true,
                        format!("{encoding} at {rate} kHz: {answer}"),
                    )
                });
            }
        }
    });
    Frame::new()
        .inner_margin(SETTINGS_KEY_PADDING)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SETTINGS_CONTROL_GAP;
                for (ok, text) in [(true, "Accepted"), (false, "Not accepted")] {
                    let (dot, _) =
                        ui.allocate_exact_size(Vec2::splat(MARK_RADIUS * 2.0), Sense::hover());
                    mark(ui, dot.center(), ok);
                    paint_text(
                        ui,
                        text,
                        FontId::proportional(SETTINGS_KEY_SIZE),
                        TEXT_2,
                        false,
                    );
                    ui.add_space(SETTINGS_KEY_GAP);
                }
                paint_text(
                    ui,
                    "Rates in kHz",
                    FontId::proportional(SETTINGS_KEY_SIZE),
                    TEXT_2,
                    false,
                );
            });
        });
}

fn matrix_text(ui: &mut Ui, rect: Rect, text: &str, size: f32, align: Align2, node: bool) {
    let font = if align == Align2::LEFT_CENTER {
        FontId::monospace(size)
    } else {
        FontId::proportional(size)
    };
    ui.painter()
        .text(align.pos_in_rect(&rect), align, text, font, TEXT_2);
    if node {
        let id = ui.scope_id().with(("rate", text));
        ui.interact(rect, id, Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::ColumnHeader, true, text));
    }
}

/// The width of the ring round a format the device doesn't take.
const RING_WIDTH: f32 = 1.0;

/// A dot where accepted, a ring where not.
fn mark(ui: &Ui, centre: Pos2, ok: bool) {
    if ok {
        ui.painter()
            .circle_filled(centre, MARK_RADIUS, SETTINGS_ACCEPTED);
    } else {
        ui.painter().circle_stroke(
            centre,
            MARK_RADIUS,
            Stroke::new(RING_WIDTH, SETTINGS_NOT_ACCEPTED),
        );
    }
}

/// Music folders, Rescan, the scan's progress and the files it couldn't read.
fn library_cards(ui: &mut Ui, library: &LibraryData) -> Option<SettingsAction> {
    let mut action = None;
    let ctx = ui.ctx().clone();
    let scanning = matches!(library.scan, ScanStatus::Scanning { .. });
    let count = library.folders.len();
    let description = match count {
        0 => "Add a folder to start your library".to_owned(),
        1 => "1 folder".to_owned(),
        n => format!("{n} folders"),
    };
    let (add, remove) = expander(
        ui,
        "folders",
        true,
        Icon::Folder,
        "Music folders",
        |ui| {
            card_title(ui, "Music folders", false);
            card_description(ui, &description);
        },
        |ui| {
            let add = egui::Button::new(
                RichText::new("Add folder…")
                    .family(semibold())
                    .color(TEXT_ON_PRIMARY),
            )
            .fill(TEXT)
            .corner_radius(CornerRadius::same(WIDGET_RADIUS));
            ui.add(add).clicked().then_some(SettingsAction::AddFolder)
        },
        |ui| {
            let mut remove = None;
            for folder in &library.folders {
                row(ui, SETTINGS_ROW_PADDING, |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Remove").clicked() {
                                remove = Some(SettingsAction::RemoveFolder(folder.clone()));
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                path_text(ui, &folder.display().to_string(), TEXT);
                                if !exists_cached(&ctx, folder) {
                                    row_note(ui, "(missing)");
                                }
                            });
                        });
                    });
                });
            }
            remove
        },
    );
    action = add.or(remove).or(action);
    let rescan = card(
        ui,
        Icon::Sync,
        |ui| {
            card_title(ui, "Rescan", false);
            card_description(ui, "Look again for new, changed and removed files");
        },
        |ui| {
            ui.add_enabled(!scanning, egui::Button::new("Rescan"))
                .clicked()
        },
    );
    if rescan {
        action = Some(SettingsAction::Rescan);
    }
    if let ScanStatus::Scanning { done, total } = library.scan {
        let width = settings_progress_width(ui.ctx().content_rect().width());
        card(
            ui,
            Icon::DataBars,
            |ui| card_title(ui, &format!("Scanning {done} / {total}"), true),
            |ui| progress(ui, width, done as f32 / (total.max(1)) as f32),
        );
    }
    if let ScanStatus::Done { unreadable } = library.scan
        && unreadable > 0
    {
        let title = format!("{unreadable} files couldn't be read");
        expander(
            ui,
            "unreadable",
            false,
            Icon::Warning,
            &title,
            |ui| {
                card_title(ui, &title, false);
                card_description(ui, "nil skips these until the next scan");
            },
            |_| (),
            |ui| unreadable_rows(ui, library.unreadable),
        );
    }
    action
}

fn progress(ui: &mut Ui, width: f32, done: f32) {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, PROGRESS_HEIGHT), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, "Scan"));
    let radius = CornerRadius::same(SETTINGS_PROGRESS_RADIUS);
    ui.painter()
        .rect_filled(rect, radius, SETTINGS_PROGRESS_TRACK);
    let mut filled = rect;
    filled.set_width(rect.width() * done.clamp(0.0, 1.0));
    ui.painter()
        .rect_filled(filled, radius, SETTINGS_PROGRESS_DONE);
}

fn unreadable_rows(ui: &mut Ui, unreadable: &[(PathBuf, String)]) {
    egui::ScrollArea::vertical()
        .id_salt("settings-unreadable")
        .max_height(UNREADABLE_HEIGHT)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (path, reason) in unreadable {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let folder = path.parent().unwrap_or(Path::new("")).display();
                row(ui, SETTINGS_ROW_PADDING, |ui| {
                    row_text(ui, &name, TEXT);
                    row_note(ui, &format!("{folder} — {reason}"));
                });
            }
        });
}

/// The version, links, Animation effects and the data folder.
fn about(ui: &mut Ui, data: &SettingsData) -> Option<SettingsAction> {
    let mut action = None;
    card(
        ui,
        Icon::Info,
        |ui| {
            card_title(ui, &format!("nil {}", env!("CARGO_PKG_VERSION")), true);
            card_description(ui, "Bit-perfect music player for Windows");
        },
        |_| (),
    );
    card(
        ui,
        Icon::Document,
        |ui| {
            card_title(ui, "Links", true);
            card_description(ui, "The source and every release");
        },
        |ui| {
            ui.hyperlink_to("Releases", RELEASES_URL);
            ui.hyperlink_to("Source code", SOURCE_URL);
        },
    );
    let on = !data.motion_off;
    let changed = card(
        ui,
        Icon::Sync,
        |ui| {
            card_title(ui, "Animation effects", false);
            card_description(
                ui,
                "Off, every transition jumps. Follows Windows until changed",
            );
        },
        |ui| switch(ui, on, true, "Animation effects").clicked(),
    );
    if changed {
        action = Some(SettingsAction::SetMotionOff(on));
    }
    let open = card(
        ui,
        Icon::Folder,
        |ui| {
            card_title(ui, "Data folder", true);
            path_text(ui, &data.home.display().to_string(), TEXT_2);
            if let Some(note) = data.home_note {
                card_description(ui, note);
            }
        },
        |ui| ui.button("Open folder").clicked(),
    );
    if open {
        action = Some(SettingsAction::OpenFolder(data.home.to_path_buf()));
    }
    action
}

/// The warning, one expander per plugin and the API link.
fn plugins(ui: &mut Ui, data: &SettingsData) -> Option<SettingsAction> {
    let mut action = None;
    Frame::new()
        .fill(SETTINGS_INFO_FILL)
        .stroke(Stroke::new(BORDER_WIDTH, SETTINGS_INFO_OUTLINE))
        .corner_radius(CornerRadius::same(SETTINGS_CARD_CORNER))
        .inner_margin(SETTINGS_INFO_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(CARD_ICON), Sense::hover());
                icons::paint(ui, rect, Icon::Shield, false, TEXT);
                ui.add_space(text_indent() - CARD_ICON - ui.spacing().item_spacing.x);
                paint_text(
                    ui,
                    PLUGIN_WARNING,
                    FontId::proportional(SETTINGS_INFO_SIZE),
                    TEXT,
                    true,
                );
            });
        });
    if data.plugins.is_empty() {
        card(
            ui,
            Icon::Plug,
            |ui| card_title(ui, "No plugins installed.", true),
            |_| (),
        );
    }
    for info in data.plugins {
        let error = data
            .plugin_error
            .filter(|(folder, _)| *folder == info.folder)
            .map(|(_, message)| message);
        let panel = data.plugin_panels.get(&info.folder);
        action = plugin_entry(ui, info, error, panel, data.home, data.logs_dir).or(action);
    }
    card(
        ui,
        Icon::Document,
        |ui| {
            card_title(ui, "Write a plugin", true);
            card_description(ui, "Plugins talk to nil over JSON-RPC");
        },
        |ui| {
            ui.hyperlink_to("Plugin API", PLUGIN_API_URL);
        },
    );
    let ctx = ui.ctx().clone();
    let pending: Option<String> = ctx.data(|d| d.get_temp(confirm_id()));
    if let Some(folder) = pending
        && let Some(info) = data.plugins.iter().find(|i| i.folder == folder)
    {
        match confirm_dialog(&ctx, info) {
            Some(true) => {
                ctx.data_mut(|d| d.remove::<String>(confirm_id()));
                action = Some(SettingsAction::PluginEnable { folder, on: true });
            }
            Some(false) => ctx.data_mut(|d| d.remove::<String>(confirm_id())),
            None => {}
        }
    }
    action
}

fn status_colour(status: &Status) -> Color32 {
    match status {
        Status::Running | Status::Starting => SETTINGS_STATUS_RUNNING,
        Status::Crashed { .. } | Status::Incompatible | Status::InvalidManifest(_) => {
            SETTINGS_STATUS_CRASHED
        }
        Status::Off => SETTINGS_STATUS_OFF,
    }
}

/// A plugin's expander: name, description, status and switch in its header; errors,
/// permissions, crash output, its settings panel and its actions inside.
fn plugin_entry(
    ui: &mut Ui,
    info: &PluginInfo,
    error: Option<&str>,
    panel: Option<&Panel>,
    home: &Path,
    logs_dir: &Path,
) -> Option<SettingsAction> {
    let wanted = new_permissions(info);
    let (name, version, description, perms) = match &info.manifest {
        Some(m) => (
            m.label(),
            m.version.as_str(),
            m.description.as_str(),
            m.permissions.as_slice(),
        ),
        None => (info.folder.as_str(), "", "", [].as_slice()),
    };
    let loadable = loadable(info);
    // One that is on but held back only by permissions it has not been given shows as
    // off: turning it on asks for them.
    let on = info.consent.enabled && !(loadable && !wanted.is_empty());
    let (switched, inside) = expander(
        ui,
        ("plugin", &info.folder),
        true,
        Icon::Plug,
        name,
        |ui| {
            ui.horizontal(|ui| {
                card_title(ui, name, false);
                if !version.is_empty() {
                    paint_text(
                        ui,
                        version,
                        FontId::proportional(SETTINGS_CARD_DESCRIPTION_SIZE),
                        TEXT_2,
                        false,
                    );
                }
            });
            if !description.is_empty() {
                card_description(ui, description);
            }
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(STATUS_DOT_BOX), Sense::hover());
                ui.painter().circle_filled(
                    dot.center(),
                    STATUS_DOT_RADIUS,
                    status_colour(&info.status),
                );
                card_description(ui, &status_text(&info.status));
            });
        },
        // A plugin that cannot load cannot be turned on; one already on can still be
        // turned off.
        |ui| switch(ui, on, loadable || on, &format!("Enable {name}")).clicked(),
        |ui| {
            let entry = PluginEntry {
                info,
                error,
                wanted: &wanted,
                perms,
                panel,
            };
            plugin_body(ui, &entry, home, logs_dir)
        },
    );
    if switched {
        if on {
            return Some(SettingsAction::PluginEnable {
                folder: info.folder.clone(),
                on: false,
            });
        }
        let folder = info.folder.clone();
        ui.ctx().data_mut(|d| d.insert_temp(confirm_id(), folder));
    }
    inside
}

/// What a plugin's expander shows inside.
struct PluginEntry<'a> {
    info: &'a PluginInfo,
    error: Option<&'a str>,
    /// Permissions asked for since the owner last approved it.
    wanted: &'a [Permission],
    perms: &'a [Permission],
    panel: Option<&'a Panel>,
}

fn plugin_body(
    ui: &mut Ui,
    entry: &PluginEntry,
    home: &Path,
    logs_dir: &Path,
) -> Option<SettingsAction> {
    let mut action = None;
    let info = entry.info;
    let notes = entry.error.is_some() || !entry.wanted.is_empty() || info.manifest.is_some();
    if notes {
        row(ui, SETTINGS_ROW_PADDING, |ui| {
            if let Some(error) = entry.error {
                row_text(ui, error, TEXT);
            }
            if !entry.wanted.is_empty() {
                let text = format!("Wants new permission: {}", permission_list(entry.wanted));
                row_text(ui, &text, TEXT);
            }
            if info.manifest.is_some() {
                let shown = if entry.perms.is_empty() {
                    "none".to_owned()
                } else {
                    permission_list(entry.perms)
                };
                row_note(ui, &format!("Permissions: {shown}"));
            }
        });
    }
    if matches!(info.status, Status::Crashed { .. }) && !info.stderr_tail.is_empty() {
        Frame::new()
            .inner_margin(SETTINGS_ERROR_INSET)
            .show(ui, |ui| {
                Frame::new()
                    .fill(SETTINGS_ERROR_FILL)
                    .stroke(Stroke::new(BORDER_WIDTH, SETTINGS_ERROR_OUTLINE))
                    .corner_radius(CornerRadius::same(SETTINGS_CARD_CORNER))
                    .inner_margin(SETTINGS_ERROR_PADDING)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::vertical()
                            .id_salt(("plugin-stderr", &info.folder))
                            .max_height(STDERR_HEIGHT)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(info.stderr_tail.join("\n"))
                                        .monospace()
                                        .size(PLUGIN_STDERR_SIZE),
                                );
                            });
                    });
            });
    }
    if let Some(panel) = entry.panel {
        let shown = row(ui, SETTINGS_ROW_PADDING, |ui| {
            ui.push_id(("plugin-panel", &info.folder), |ui| {
                panel_view::show_settings(ui, panel)
            })
            .inner
        });
        if let Some(PanelAction::Event { id, value }) = shown {
            action = Some(SettingsAction::PanelEvent {
                folder: info.folder.clone(),
                params: panel_view::event_params(id, value),
            });
        }
    }
    row(ui, SETTINGS_ACTIONS_PADDING, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SETTINGS_CONTROL_GAP;
            if ui.button("Restart").clicked() {
                action = Some(SettingsAction::PluginRestart(info.folder.clone()));
            }
            if ui.button("Open log").clicked() {
                action = Some(SettingsAction::OpenFile(plugin_log(logs_dir, &info.folder)));
            }
            if ui.button("Open folder").clicked() {
                action = Some(SettingsAction::OpenFolder(
                    home.join("plugins").join(&info.folder),
                ));
            }
        });
    });
    action
}

/// "Playback", "Library", "Playlists".
fn permission_label(p: Permission) -> &'static str {
    match p {
        Permission::Playback => "Playback",
        Permission::Library => "Library",
        Permission::Playlists => "Playlists",
    }
}

fn permission_list(perms: &[Permission]) -> String {
    perms
        .iter()
        .map(|p| permission_label(*p))
        .collect::<Vec<_>>()
        .join(", ")
}

fn status_text(status: &Status) -> String {
    match status {
        Status::Off => "Off".into(),
        Status::Starting => "Starting…".into(),
        Status::Running => "Running".into(),
        Status::Crashed { reason } => format!("Crashed: {reason}"),
        Status::Incompatible => "Incompatible (needs plugin API 1)".into(),
        Status::InvalidManifest(reason) => format!("Invalid manifest: {reason}"),
    }
}

/// The declared permissions the owner has not approved yet, for a plugin that is on.
fn new_permissions(info: &PluginInfo) -> Vec<Permission> {
    match &info.manifest {
        Some(m) if info.consent.enabled => m
            .permissions
            .iter()
            .copied()
            .filter(|p| !info.consent.granted.contains(p))
            .collect(),
        _ => Vec::new(),
    }
}

/// The folder whose "turn on" confirmation is open.
fn confirm_id() -> Id {
    Id::NULL.with("settings-plugin-confirm")
}

/// Whether the plugin's manifest can be run at all. One that cannot is never turned on.
fn loadable(info: &PluginInfo) -> bool {
    !matches!(
        info.status,
        Status::InvalidManifest(_) | Status::Incompatible
    )
}

/// Drops an open "turn on" confirmation whose plugin is gone or can no longer load.
pub fn forget_stale_confirm(ctx: &Context, plugins: &[PluginInfo]) {
    let Some(folder) = ctx.data(|d| d.get_temp::<String>(confirm_id())) else {
        return;
    };
    if !plugins.iter().any(|i| i.folder == folder && loadable(i)) {
        ctx.data_mut(|d| d.remove::<String>(confirm_id()));
    }
}

/// Where the host writes a plugin's stderr.
fn plugin_log(logs_dir: &Path, folder: &str) -> PathBuf {
    logs_dir.join("plugins").join(format!("{folder}.log"))
}

/// The consent dialog; `Some(true)` = allow and turn on, `Some(false)` = cancelled.
fn confirm_dialog(ctx: &Context, info: &PluginInfo) -> Option<bool> {
    let name = info
        .manifest
        .as_ref()
        .map_or(info.folder.as_str(), |m| m.label());
    let perms = info
        .manifest
        .as_ref()
        .map_or(&[][..], |m| m.permissions.as_slice());
    // Asked for since the owner last approved this plugin.
    let new = new_permissions(info);
    let title = format!("Turn on {name}?");
    Dialog::new("plugin-confirm", &title, "Allow and turn on").show(ctx, |ui| {
        if perms.is_empty() {
            ui.label("It asks for no permissions.");
        } else {
            ui.label("It will be allowed to:");
            for p in perms {
                if new.contains(p) {
                    ui.label(format!("{} (new)", permission_label(*p)));
                } else {
                    ui.label(permission_label(*p));
                }
            }
        }
    })
}
