//! A plugin's panel: the declarative elements it sent, drawn in nil's theme.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use std::sync::Arc;

use egui::{
    Align, CornerRadius, FontId, Galley, Key, Layout, Rect, Response, RichText, Role, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
use serde_json::Value;

use crate::art::ArtLoader;
use crate::backend::{Album, AlbumId};
use crate::fmt::duration;
use crate::plugins::panel::{Element, Panel, PanelTrack};
use crate::state::size_class::SizeClass;
use crate::theme::{
    ALBUM_ACTION_SPACING, ALBUM_ACTIONS_GAP, ALBUM_META, ALBUM_META_GAP, ALBUM_META_SIZE,
    ART_ROW_SPACING, BODY_SIZE, BORDER_WIDTH, DISABLED, PANEL_HEADING_SIZE, RULE_WIDTH, TEXT,
    TEXT_2, TEXT_3, bold, paint_focus_ring, semibold,
};
use crate::theme::{PANEL_ELEMENT_SPACING, PANEL_SETTINGS_ELEMENT_SPACING};
use crate::theme::{
    PROMPT_DISABLED_OPACITY, PROMPT_FIELD, PROMPT_FIELD_FOCUSED, PROMPT_FIELD_GAP,
    PROMPT_FIELD_HEIGHT, PROMPT_FIELD_ICON, PROMPT_FIELD_ICON_COLOR, PROMPT_FIELD_MAX_WIDTH,
    PROMPT_FIELD_OUTLINE, PROMPT_FIELD_PAD_LEFT, PROMPT_FIELD_PAD_RIGHT, PROMPT_FIELD_RADIUS,
    PROMPT_FIELD_SIZE, PROMPT_FROM, PROMPT_FROM_GAP, PROMPT_FROM_SIZE, PROMPT_HERO_GAP,
    PROMPT_ON_CHIP, PROMPT_ON_CHIP_PADDING, PROMPT_ON_CHIP_RADIUS, PROMPT_ON_CHIP_SIZE,
    PROMPT_ON_GAP, PROMPT_PILL, PROMPT_PILL_HEIGHT, PROMPT_PILL_HOVER, PROMPT_PILL_ON,
    PROMPT_PILL_ON_HOVER, PROMPT_PILL_ON_TEXT, PROMPT_PILL_OUTLINE, PROMPT_PILL_PADDING,
    PROMPT_PILL_RADIUS, PROMPT_PILL_SIZE, PROMPT_PILL_SPACING, PROMPT_PILL_TEXT,
    PROMPT_PILL_TEXT_HOVER, PROMPT_RESULT_RULE, PROMPT_RESULT_TOP, PROMPT_SPINNER,
    PROMPT_SPINNER_GAP, PROMPT_SUBMIT, PROMPT_SUBMIT_HEIGHT, PROMPT_SUBMIT_HOVER,
    PROMPT_SUBMIT_PADDING, PROMPT_SUBMIT_PRESSED, PROMPT_SUBMIT_RADIUS, PROMPT_SUBMIT_SIZE,
    PROMPT_SUBMIT_TEXT, prompt_hero_bottom, prompt_hero_top, prompt_title_size,
};
use crate::views::album_page::{button_with, cover_and_rows, title};
use crate::views::art_row::{self, ArtRow, ROW_H};
use crate::views::icons::{self, Icon};
use crate::views::playlists::mosaic_cover;
use crate::views::track_list::{TrackListAction, TrackRow, pill};

/// A progress bar's widest.
const PROGRESS_MAX_W: f32 = 240.0;
/// A text input's width, its submit pill beside it.
const INPUT_W: f32 = 280.0;

/// What a plugin's panel keeps between frames.
#[derive(Debug, Default)]
pub struct PanelState {
    /// The text typed so far into each input, by element id.
    pub inputs: HashMap<String, String>,
}

impl PanelState {
    /// The plugin sent `new` in place of `old`. Typed text survives while an input's id
    /// does; an input whose `value` the plugin changed starts again from that value.
    pub fn sync(&mut self, old: Option<&Panel>, new: &Panel) {
        let mut before = HashMap::new();
        if let Some(old) = old {
            input_values(&old.elements, &mut before);
        }
        let mut now = HashMap::new();
        input_values(&new.elements, &mut now);
        self.inputs.retain(|id, _| now.contains_key(id.as_str()));
        for (id, value) in now {
            if before.get(id).is_none_or(|b| *b != value) {
                self.inputs.insert(id.to_owned(), value.to_owned());
            }
        }
    }
}

fn input_values<'a>(elements: &'a [Element], out: &mut HashMap<&'a str, &'a str>) {
    for e in elements {
        match e {
            Element::Input { id, value, .. } => {
                out.insert(id, value);
            }
            Element::Row { children } => input_values(children, out),
            _ => {}
        }
    }
}

pub enum PanelAction {
    /// The user used the element `id`: a `panel.event` for the plugin.
    Event { id: String, value: Option<Value> },
    /// The user acted on a list of tracks; nil handles it itself. Carries the rows
    /// and the list's name.
    Tracks(TrackListAction, Vec<TrackRow>, String),
}

/// How a plugin's tab page is laid out, chosen by the app model from its elements.
#[derive(Debug)]
pub enum PanelLayout<'a> {
    /// The first interactive element is an input: the prompt-first page.
    Prompt(PromptLayout<'a>),
    /// Any other panel: its elements in a stack, in order.
    Stack,
}

/// Where each element of a prompt-first panel goes. Every element is in one place.
#[derive(Debug)]
pub struct PromptLayout<'a> {
    /// Drawn above the field.
    pub headings: Vec<&'a Element>,
    /// The first input: the large field, with its submit button.
    pub input: &'a Element,
    /// The buttons and toggles, as pills under the field: those of the panel and those
    /// of rows that hold nothing else.
    pub pills: Vec<&'a Element>,
    /// The text and progress, centred under the pills.
    pub status: Vec<&'a Element>,
    /// The tracks elements, each a playlist-style block, stacked under the rest.
    pub results: Vec<&'a Element>,
    /// Anything else (other inputs, mixed rows, unknown elements), stacked under the
    /// status.
    pub rest: Vec<&'a Element>,
}

/// What a tracks element's playlist-style block shows besides its rows.
#[derive(Debug, Clone, PartialEq)]
pub struct TracksBlock {
    pub name: String,
    /// "3 tracks · 15 min".
    pub meta: String,
    /// The albums of its cover mosaic.
    pub covers: Vec<AlbumId>,
}

/// A plugin's tab page.
pub struct PanelData<'a> {
    pub panel: &'a Panel,
    pub layout: PanelLayout<'a>,
    /// The plugin is working (its panel shows a progress): the prompt's field, submit
    /// button and pills are disabled.
    pub busy: bool,
    /// Each tracks element's block, in the order they are drawn.
    pub blocks: Vec<TracksBlock>,
    /// A new result came while the page is open at Medium: scroll to its block.
    pub scroll_to_result: bool,
    /// The page heading: the plugin's label.
    pub title: String,
    /// The track now playing.
    pub playing: Option<&'a Path>,
    /// The library album of each listed track that has one.
    pub albums: HashMap<PathBuf, Album>,
    /// The window's size class.
    pub size_class: SizeClass,
}

/// What drawing a panel's elements needs besides the elements.
struct Draw<'d, 'p> {
    /// None in a settings panel, which has no inputs.
    state: Option<&'d mut PanelState>,
    /// None in a settings panel, which has no track lists and keeps the old controls.
    page: Option<&'d mut Page<'p>>,
}

/// A plugin's tab page, which draws its track lists as blocks and its buttons and
/// toggles as pills.
struct Page<'p> {
    data: &'p PanelData<'p>,
    art: &'p mut ArtLoader,
    /// The panel's tracks elements in document order: the order of `data.blocks`.
    tracks: Vec<&'p Element>,
}

/// The plugin's tab: the prompt-first page, or its title as the page heading over the
/// elements in a stack.
pub fn show(
    ui: &mut Ui,
    data: &PanelData,
    state: &mut PanelState,
    art: &mut ArtLoader,
) -> Option<PanelAction> {
    let mut tracks = Vec::new();
    tracks_elements(&data.panel.elements, &mut tracks);
    let mut page = Page { data, art, tracks };
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = PANEL_ELEMENT_SPACING;
            let action = match &data.layout {
                PanelLayout::Prompt(p) => prompt(ui, p, state, &mut page),
                PanelLayout::Stack => {
                    crate::views::heading(ui, &data.title, None);
                    let mut d = Draw {
                        state: Some(state),
                        page: Some(&mut page),
                    };
                    elements(ui, &data.panel.elements, &mut d)
                }
            };
            ui.add_space(crate::views::bar::CLEARANCE);
            action
        })
        .inner
}

/// A plugin's settings panel, inside its Settings entry: the elements only, no scroll
/// area or heading. It holds no inputs or track lists, so only events come back.
pub fn show_settings(ui: &mut Ui, panel: &Panel) -> Option<PanelAction> {
    let mut d = Draw {
        state: None,
        page: None,
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = PANEL_SETTINGS_ELEMENT_SPACING;
        elements(ui, &panel.elements, &mut d)
    })
    .inner
}

/// The `panel.event` params for element `id`: `{id, value?}`.
pub fn event_params(id: String, value: Option<Value>) -> Value {
    let mut params = serde_json::json!({ "id": id });
    if let Some(v) = value {
        params["value"] = v;
    }
    params
}

fn tracks_elements<'a>(list: &'a [Element], out: &mut Vec<&'a Element>) {
    for e in list {
        match e {
            Element::Tracks { .. } => out.push(e),
            Element::Row { children } => tracks_elements(children, out),
            _ => {}
        }
    }
}

/// The prompt-first page: centred, the title, the headings, the field, the pills and
/// the status; then anything else, then each result's block.
fn prompt(
    ui: &mut Ui,
    p: &PromptLayout,
    state: &mut PanelState,
    page: &mut Page,
) -> Option<PanelAction> {
    let mut action = None;
    let width = ui.ctx().content_rect().width();
    let enabled = !page.data.busy;
    let mut plain = Draw {
        state: None,
        page: None,
    };
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = PROMPT_HERO_GAP;
        ui.add_space(prompt_hero_top(width));
        hero_title(ui, &page.data.title, width);
        for h in &p.headings {
            element(ui, h, &mut plain);
        }
        if let Element::Input {
            id,
            placeholder,
            value,
            submit_label,
        } = p.input
        {
            let field = Field {
                id,
                placeholder,
                value,
                submit_label,
            };
            action = field_input(ui, state, &field, enabled);
        }
        if let Some(a) = pills(ui, &p.pills, enabled) {
            action = Some(a);
        }
        for e in &p.status {
            status(ui, e, &mut plain);
        }
        ui.add_space(prompt_hero_bottom(width));
    });
    let mut d = Draw {
        state: Some(state),
        page: Some(page),
    };
    // Whatever else the panel holds waits with the field while the plugin is busy.
    ui.add_enabled_ui(enabled, |ui| {
        for e in &p.rest {
            if let Some(a) = element(ui, e, &mut d) {
                action = Some(a);
            }
        }
    });
    for e in &p.results {
        if let Some(a) = element(ui, e, &mut d) {
            action = Some(a);
        }
    }
    action
}

/// The page's title, centred over the field.
fn hero_title(ui: &mut Ui, text: &str, window_width: f32) {
    let font = FontId::new(prompt_title_size(window_width), bold());
    let galley = ui
        .painter()
        .layout(text.to_owned(), font, TEXT, ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
    ui.painter().galley(rect.min, galley, TEXT);
}

/// A status line under the pills, centred: text, or a progress with its label.
fn status(ui: &mut Ui, e: &Element, d: &mut Draw) {
    match e {
        Element::Progress { value: None, label } => {
            let galley =
                ui.painter()
                    .layout_no_wrap(label.clone(), FontId::proportional(BODY_SIZE), TEXT_2);
            let size = vec2(
                PROMPT_SPINNER + PROMPT_SPINNER_GAP + galley.size().x,
                galley.size().y.max(PROMPT_SPINNER),
            );
            ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = PROMPT_SPINNER_GAP;
                ui.add(egui::Spinner::new().size(PROMPT_SPINNER));
                ui.label(RichText::new(label).color(TEXT_2));
            });
        }
        _ => {
            element(ui, e, d);
        }
    }
}

fn elements(ui: &mut Ui, list: &[Element], d: &mut Draw) -> Option<PanelAction> {
    let mut action = None;
    for e in list {
        if let Some(a) = element(ui, e, d) {
            action = Some(a);
        }
    }
    action
}

fn element(ui: &mut Ui, e: &Element, d: &mut Draw) -> Option<PanelAction> {
    match e {
        Element::Heading { text, muted } => {
            let color = if *muted { TEXT_2 } else { TEXT };
            ui.label(
                RichText::new(text)
                    .size(PANEL_HEADING_SIZE)
                    .family(bold())
                    .color(color),
            );
        }
        Element::Text { text, muted } => {
            let color = if *muted { TEXT_2 } else { TEXT };
            ui.label(RichText::new(text).color(color));
        }
        Element::Input {
            id,
            placeholder,
            value,
            submit_label,
        } => {
            // A settings panel refuses inputs when it is parsed.
            let state = d.state.as_deref_mut()?;
            return input(ui, state, id, placeholder, value, submit_label);
        }
        Element::Button { .. } | Element::Toggle { .. } if d.page.is_some() => {
            return pill_element(ui, e, ui.is_enabled());
        }
        Element::Button { id, label, enabled } => {
            let clicked = if *enabled {
                pill(ui, label, label, false).clicked()
            } else {
                ui.add_enabled(
                    false,
                    egui::Button::new(RichText::new(label).color(DISABLED)),
                )
                .clicked()
            };
            if clicked {
                return Some(PanelAction::Event {
                    id: id.clone(),
                    value: None,
                });
            }
        }
        Element::Toggle { id, label, value } => {
            let mut on = *value;
            if crate::views::switch(ui, &mut on, label).changed() {
                return Some(PanelAction::Event {
                    id: id.clone(),
                    value: Some(Value::Bool(on)),
                });
            }
        }
        Element::Progress { value, label } => match value {
            Some(v) => {
                let width = ui.available_width().min(PROGRESS_MAX_W);
                ui.add(egui::ProgressBar::new(*v).desired_width(width).text(label));
            }
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(label).color(TEXT_2));
                });
            }
        },
        Element::Tracks { items, .. } => {
            // A settings panel refuses track lists when it is parsed.
            let page = d.page.as_deref_mut()?;
            return block(ui, e, items, page);
        }
        Element::Row { children } => {
            return ui.horizontal(|ui| elements(ui, children, d)).inner;
        }
        Element::Unsupported { .. } => {
            ui.label(RichText::new("unsupported element").color(TEXT_3));
        }
    }
    None
}

/// The pills under the field, centred, wrapping onto more lines when they do not fit.
/// A row's buttons and toggles join the others.
fn pills(ui: &mut Ui, list: &[&Element], enabled: bool) -> Option<PanelAction> {
    let mut flat = Vec::new();
    for e in list {
        match e {
            Element::Row { children } => flat.extend(children),
            _ => flat.push(*e),
        }
    }
    let avail = ui.available_width();
    let mut lines: Vec<(Vec<&Element>, f32)> = Vec::new();
    for e in flat {
        let w = pill_width(ui, e);
        match lines.last_mut() {
            Some((line, line_w)) if *line_w + PROMPT_PILL_SPACING + w <= avail => {
                line.push(e);
                *line_w += PROMPT_PILL_SPACING + w;
            }
            _ => lines.push((vec![e], w)),
        }
    }
    let mut action = None;
    for (line, line_w) in lines {
        let size = vec2(line_w, PROMPT_PILL_HEIGHT);
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = PROMPT_PILL_SPACING;
            for e in line {
                if let Some(a) = pill_element(ui, e, enabled) {
                    action = Some(a);
                }
            }
        });
    }
    action
}

/// A button or toggle as a pill; `enabled` is false while the plugin is busy.
fn pill_element(ui: &mut Ui, e: &Element, enabled: bool) -> Option<PanelAction> {
    match e {
        Element::Button {
            id,
            label,
            enabled: own,
        } => prompt_pill(ui, label, None, enabled && *own)
            .clicked()
            .then(|| PanelAction::Event {
                id: id.clone(),
                value: None,
            }),
        Element::Toggle { id, label, value } => prompt_pill(ui, label, Some(*value), enabled)
            .clicked()
            .then(|| PanelAction::Event {
                id: id.clone(),
                value: Some(Value::Bool(!value)),
            }),
        _ => None,
    }
}

/// The text of a pill, and its "On" chip when it is a toggle that is on.
fn pill_galleys(ui: &Ui, label: &str, on: bool) -> (Arc<Galley>, Option<Arc<Galley>>) {
    let p = ui.painter();
    let text = p.layout_no_wrap(
        label.to_owned(),
        FontId::proportional(PROMPT_PILL_SIZE),
        PROMPT_PILL_TEXT,
    );
    let chip = on.then(|| {
        p.layout_no_wrap(
            "On".to_owned(),
            FontId::new(PROMPT_ON_CHIP_SIZE, semibold()),
            PROMPT_PILL_ON_TEXT,
        )
    });
    (text, chip)
}

fn pill_size(text: &Galley, chip: Option<&Galley>) -> f32 {
    let chip_w = chip.map_or(0.0, |c| {
        PROMPT_ON_GAP + c.size().x + 2.0 * PROMPT_ON_CHIP_PADDING.x
    });
    2.0 * PROMPT_PILL_PADDING + text.size().x + chip_w
}

fn pill_width(ui: &Ui, e: &Element) -> f32 {
    let (label, on) = match e {
        Element::Button { label, .. } => (label, false),
        Element::Toggle { label, value, .. } => (label, *value),
        _ => return 0.0,
    };
    let (text, chip) = pill_galleys(ui, label, on);
    pill_size(&text, chip.as_deref())
}

/// A pill under the field: a button, or with `on` a switch that shows "On" and the
/// accent fill when it is on.
fn prompt_pill(ui: &mut Ui, label: &str, on: Option<bool>, enabled: bool) -> Response {
    let checked = on == Some(true);
    let (text, chip) = pill_galleys(ui, label, checked);
    let width = pill_size(&text, chip.as_deref());
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, PROMPT_PILL_HEIGHT), sense);
    resp.widget_info(|| match on {
        Some(v) => WidgetInfo::selected(Role::CheckBox, enabled, v, label),
        None => WidgetInfo::labeled(Role::Button, enabled, label),
    });
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let hovered = enabled && resp.hovered();
    let (fill, fg) = match (checked, hovered) {
        (true, false) => (PROMPT_PILL_ON, PROMPT_PILL_ON_TEXT),
        (true, true) => (PROMPT_PILL_ON_HOVER, PROMPT_PILL_ON_TEXT),
        (false, false) => (PROMPT_PILL, PROMPT_PILL_TEXT),
        (false, true) => (PROMPT_PILL_HOVER, PROMPT_PILL_TEXT_HOVER),
    };
    let mut p = ui.painter().clone();
    if !enabled {
        p.multiply_opacity(PROMPT_DISABLED_OPACITY);
    }
    let radius = CornerRadius::same(PROMPT_PILL_RADIUS);
    p.rect_filled(rect, radius, fill);
    if !checked {
        p.rect_stroke(
            rect,
            radius,
            Stroke::new(BORDER_WIDTH, PROMPT_PILL_OUTLINE),
            StrokeKind::Inside,
        );
    }
    let text_pos = pos2(
        rect.left() + PROMPT_PILL_PADDING,
        rect.center().y - text.size().y / 2.0,
    );
    let text_right = text_pos.x + text.size().x;
    p.galley_with_override_text_color(text_pos, text, fg);
    if let Some(chip) = chip {
        let chip_rect = Rect::from_min_size(
            pos2(
                text_right + PROMPT_ON_GAP,
                rect.center().y - chip.size().y / 2.0 - PROMPT_ON_CHIP_PADDING.y,
            ),
            chip.size() + 2.0 * PROMPT_ON_CHIP_PADDING,
        );
        p.rect_filled(
            chip_rect,
            CornerRadius::same(PROMPT_ON_CHIP_RADIUS),
            PROMPT_ON_CHIP,
        );
        p.galley(chip_rect.min + PROMPT_ON_CHIP_PADDING, chip, fg);
    }
    if resp.has_focus() {
        paint_focus_ring(&p, rect, PROMPT_PILL_RADIUS);
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// The prompt's input.
struct Field<'a> {
    id: &'a str,
    placeholder: &'a str,
    value: &'a str,
    submit_label: &'a str,
}

/// The large rounded field: a sparkle, the text, and the submit button inside its right
/// end. Focused it is brighter, with no ring. Enter or the button sends the text.
fn field_input(
    ui: &mut Ui,
    state: &mut PanelState,
    f: &Field,
    enabled: bool,
) -> Option<PanelAction> {
    let text = state
        .inputs
        .entry(f.id.to_owned())
        .or_insert_with(|| f.value.to_owned());
    let width = ui.available_width().min(PROMPT_FIELD_MAX_WIDTH);
    let (rect, _) = ui.allocate_exact_size(vec2(width, PROMPT_FIELD_HEIGHT), Sense::hover());
    let mut p = ui.painter().clone();
    if !enabled {
        p.multiply_opacity(PROMPT_DISABLED_OPACITY);
    }
    let radius = CornerRadius::same(PROMPT_FIELD_RADIUS);
    // The fill goes under everything, once the text's focus is known.
    let fill = p.add(egui::Shape::Noop);
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(BORDER_WIDTH, PROMPT_FIELD_OUTLINE),
        StrokeKind::Inside,
    );
    let icon = Rect::from_min_size(
        pos2(
            rect.left() + PROMPT_FIELD_PAD_LEFT,
            rect.center().y - PROMPT_FIELD_ICON / 2.0,
        ),
        Vec2::splat(PROMPT_FIELD_ICON),
    );
    icons::paint(ui, icon, Icon::Sparkle, false, PROMPT_FIELD_ICON_COLOR);

    let label = p.layout_no_wrap(
        f.submit_label.to_owned(),
        FontId::new(PROMPT_SUBMIT_SIZE, semibold()),
        PROMPT_SUBMIT_TEXT,
    );
    let submit_w = label.size().x + 2.0 * PROMPT_SUBMIT_PADDING;
    let submit = Rect::from_min_size(
        pos2(
            rect.right() - PROMPT_FIELD_PAD_RIGHT - submit_w,
            rect.center().y - PROMPT_SUBMIT_HEIGHT / 2.0,
        ),
        vec2(submit_w, PROMPT_SUBMIT_HEIGHT),
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let submit_resp = ui.interact(submit, ui.scope_id().with(("panel_submit", f.id)), sense);
    submit_resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, f.submit_label));
    let held = enabled && submit_resp.is_pointer_button_down_on();
    let submit_fill = match (held, enabled && submit_resp.hovered()) {
        (true, _) => PROMPT_SUBMIT_PRESSED,
        (_, true) => PROMPT_SUBMIT_HOVER,
        _ => PROMPT_SUBMIT,
    };
    let submit_radius = CornerRadius::same(PROMPT_SUBMIT_RADIUS);
    p.rect_filled(submit, submit_radius, submit_fill);
    p.galley(
        submit.center() - label.size() / 2.0,
        label,
        PROMPT_SUBMIT_TEXT,
    );
    if submit_resp.has_focus() {
        paint_focus_ring(&p, submit, PROMPT_SUBMIT_RADIUS);
    }

    let text_rect = Rect::from_min_max(
        pos2(icon.right() + PROMPT_FIELD_GAP, rect.top()),
        pos2(submit.left() - PROMPT_FIELD_GAP, rect.bottom()),
    );
    let edit = TextEdit::singleline(text)
        .id_salt(("panel_input", f.id))
        .frame(egui::Frame::NONE)
        .font(FontId::proportional(PROMPT_FIELD_SIZE))
        .text_color(TEXT)
        .hint_text(RichText::new(f.placeholder).color(TEXT_3))
        .desired_width(text_rect.width());
    let resp = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(text_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| ui.add_enabled(enabled, edit),
        )
        .inner;
    ui.ctx()
        .accesskit_node_builder(resp.id, |b| b.set_label(f.placeholder));
    let focused = resp.has_focus();
    let ground = if focused {
        PROMPT_FIELD_FOCUSED
    } else {
        PROMPT_FIELD
    };
    p.set(fill, egui::Shape::rect_filled(rect, radius, ground));
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    (enabled && (enter || submit_resp.clicked())).then(|| PanelAction::Event {
        id: f.id.to_owned(),
        value: Some(Value::String(text.clone())),
    })
}

/// A tracks element as a playlist-style block: a line over it, then laid out as an
/// album page (its covers' mosaic, "From <plugin>", its name, "3 tracks · 15 min" and
/// Play all, Queue all and Save as playlist), then its rows.
fn block(ui: &mut Ui, e: &Element, items: &[PanelTrack], page: &mut Page) -> Option<PanelAction> {
    let k = page
        .tracks
        .iter()
        .position(|t| std::ptr::eq(*t, e))
        .unwrap_or(0);
    let data = page.data;
    let fallback = TracksBlock {
        name: "Tracks".into(),
        meta: crate::views::count(items.len(), "track", "tracks"),
        covers: Vec::new(),
    };
    let b = data.blocks.get(k).unwrap_or(&fallback);
    let art = &mut *page.art;
    let action = ui
        .push_id(("panel_tracks", k), |ui| {
            let (rule, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), RULE_WIDTH), Sense::hover());
            ui.painter().rect_filled(rule, 0.0, PROMPT_RESULT_RULE);
            if k == 0 && data.scroll_to_result {
                ui.scroll_to_rect(rule, Some(Align::Min));
            }
            ui.add_space(PROMPT_RESULT_TOP);
            cover_and_rows(
                ui,
                data.size_class,
                art,
                |ui, art, side| mosaic_cover(ui, art, &b.covers, &b.name, side),
                |ui, width| block_info(ui, &data.title, b, width),
                |ui, art| rows(ui, items, data, art),
            )
        })
        .inner;
    action.map(|a| PanelAction::Tracks(a, items.iter().map(row).collect(), b.name.clone()))
}

/// "From <plugin>", the block's name, its count and length, and its buttons.
fn block_info(ui: &mut Ui, from: &str, b: &TracksBlock, width: f32) -> Option<TrackListAction> {
    let mut action = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.label(
        RichText::new(format!("From {from}"))
            .size(PROMPT_FROM_SIZE)
            .color(PROMPT_FROM),
    );
    ui.add_space(PROMPT_FROM_GAP);
    title(ui, &b.name, width);
    ui.add_space(ALBUM_META_GAP);
    ui.label(
        RichText::new(&b.meta)
            .size(ALBUM_META_SIZE)
            .color(ALBUM_META),
    );
    ui.add_space(ALBUM_ACTIONS_GAP);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(ALBUM_ACTION_SPACING);
        if button_with(ui, Some(Icon::Play), "Play all", "Play all", true).clicked() {
            action = Some(TrackListAction::PlayAll);
        }
        if button_with(ui, None, "Queue all", "Queue all", false).clicked() {
            action = Some(TrackListAction::QueueAll);
        }
        if button_with(ui, None, "Save as playlist", "Save as playlist", false).clicked() {
            action = Some(TrackListAction::SaveAs);
        }
    });
    action
}

/// A row with art per track, like the Now Playing queue. Double-click or Enter plays
/// from a row.
fn rows(
    ui: &mut Ui,
    items: &[PanelTrack],
    data: &PanelData,
    art: &mut ArtLoader,
) -> Option<TrackListAction> {
    let mut action = None;
    ui.spacing_mut().item_spacing.y = ART_ROW_SPACING;
    for (i, t) in items.iter().enumerate() {
        let (rect, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &t.title));
        let enter = resp.has_focus() && ui.input(|inp| inp.key_pressed(Key::Enter));
        if !t.missing && (resp.double_clicked() || enter) {
            action = Some(TrackListAction::PlayFrom(i));
        }
        if !ui.is_rect_visible(rect) {
            continue;
        }
        let time = t.duration_s.map_or_else(String::new, |s| {
            duration(std::time::Duration::from_secs_f64(s))
        });
        let r = ArtRow {
            title: &t.title,
            artist: &t.artist,
            time: &time,
            album: data.albums.get(&t.path),
            current: data.playing == Some(t.path.as_path()),
            selected: false,
            dim: t.missing,
        };
        art_row::paint(ui, rect, resp.hovered(), &r, art);
    }
    action
}

/// A text input with its submit pill beside it, in a stack.
fn input(
    ui: &mut Ui,
    state: &mut PanelState,
    id: &str,
    placeholder: &str,
    value: &str,
    submit_label: &str,
) -> Option<PanelAction> {
    let text = state
        .inputs
        .entry(id.to_owned())
        .or_insert_with(|| value.to_owned());
    let mut send = false;
    ui.horizontal(|ui| {
        let edit = TextEdit::singleline(text)
            .id_salt(("panel_input", id))
            .hint_text(RichText::new(placeholder).color(TEXT_3))
            .desired_width(INPUT_W);
        let resp = ui.add(edit);
        ui.ctx()
            .accesskit_node_builder(resp.id, |b| b.set_label(placeholder));
        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            send = true;
        }
        if pill(ui, submit_label, submit_label, true).clicked() {
            send = true;
        }
    });
    send.then(|| PanelAction::Event {
        id: id.to_owned(),
        value: Some(Value::String(text.clone())),
    })
}

fn row(t: &PanelTrack) -> TrackRow {
    TrackRow {
        path: t.path.clone(),
        title: t.title.clone(),
        artist: t.artist.clone(),
        duration_s: t.duration_s,
        missing: t.missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::panel::parse;
    use serde_json::json;

    fn panel(value: &str) -> Panel {
        parse(&json!({"elements": [
            {"type": "row", "children": [
                {"type": "input", "id": "q", "placeholder": "p", "submit_label": "Go", "value": value},
            ]},
        ]}))
        .unwrap()
    }

    #[test]
    fn typed_text_survives_while_the_plugin_value_is_unchanged() {
        let mut s = PanelState::default();
        let a = panel("x");
        s.sync(None, &a);
        assert_eq!(s.inputs["q"], "x");
        s.inputs.insert("q".into(), "typed".into());
        s.sync(Some(&a), &panel("x"));
        assert_eq!(s.inputs["q"], "typed");
        s.sync(Some(&a), &panel("y"));
        assert_eq!(s.inputs["q"], "y");
    }

    #[test]
    fn a_vanished_input_is_forgotten() {
        let mut s = PanelState::default();
        let a = panel("x");
        s.sync(None, &a);
        s.sync(Some(&a), &Panel { elements: vec![] });
        assert!(s.inputs.is_empty());
    }
}
