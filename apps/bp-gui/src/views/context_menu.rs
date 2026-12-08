//! The context menu shared by every track and album row, and the row interaction that
//! opens it: selection clicks, activation and keyboard access.

use std::path::PathBuf;

use egui::containers::menu::{MenuConfig, MenuState, SubMenu, SubMenuButton};
use egui::{
    Color32, CornerRadius, Event, FontId, Key, Popup, Pos2, Rect, Response, Role, Sense,
    SetOpenCommand, Stroke, StrokeKind, Style, Ui, Vec2, WidgetInfo, vec2,
};

use crate::backend::AlbumId;
use crate::state::selection::{Click, ListId, Selection};
use crate::theme::{
    BORDER_WIDTH, CONTEXT_MENU_ITEM_SIZE, DISABLED, HOVER, MENU_ROW_RADIUS, PRESSED, RULE_WIDTH,
    SHADOW_FLYOUT, STROKE, SURFACE_RADIUS, TEXT, TEXT_2,
};
use crate::theme::{
    DIALOG_STROKE, FLYOUT, FLYOUT_ITEM_HEIGHT, FLYOUT_ITEM_INSET, FLYOUT_ITEM_PADDING,
    FLYOUT_MARGIN, FLYOUT_MAX_W, FLYOUT_MIN_W, FLYOUT_SEPARATOR_GAP, FLYOUT_SUBMENU_GAP,
    FOCUS_RING, FOCUS_RING_WIDTH, MORE_BUTTON_SIZE, paint_focus_ring,
};
use crate::views::truncated;

const NO_DEVICE: &str = "No output device. Turn on or connect your DAC.";
/// The box a submenu's arrow is drawn in, and its centre's distance from the row's
/// right edge.
const ARROW_SIDE: f32 = 14.0;
const ARROW_INSET: f32 = 16.0;
/// The "…" button's three dots: their radius and the distance between their centres.
const MORE_DOT_RADIUS: f32 = 1.5;
const MORE_DOT_PITCH: f32 = 5.0;

/// What a menu choice acts on.
pub enum MenuTarget {
    Tracks(Vec<PathBuf>),
    Album(AlbumId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuPlace {
    Track {
        search: bool,
    },
    Album,
    PlaylistRow,
    /// A queue row: `upcoming` = how many of the rows chosen are after the current track,
    /// `play_next` = whether Play next would change the queue.
    QueueRow {
        upcoming: usize,
        play_next: bool,
    },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MenuAction {
    Play,
    PlayNext,
    Queue,
    AddTo(String),
    AddToNew,
    Remove,
    GoToAlbum,
    GoToArtist,
    FileInfo,
}

#[derive(Clone, Copy)]
pub struct MenuSpec<'a> {
    pub place: MenuPlace,
    pub count: usize,
    pub playlists: &'a [String],
    pub exclude: Option<&'a str>,
    pub device_ready: bool,
}

pub struct Item {
    pub label: String,
    /// `None` is the "Add to playlist" submenu.
    pub action: Option<MenuAction>,
    pub enabled: bool,
    pub hover: Option<&'static str>,
}

impl Item {
    fn new(label: &str, action: Option<MenuAction>) -> Item {
        Item {
            label: label.to_owned(),
            action,
            enabled: true,
            hover: None,
        }
    }

    /// An item that needs an output device.
    fn device(label: &str, action: MenuAction, ready: bool) -> Item {
        Item {
            enabled: ready,
            hover: (!ready).then_some(NO_DEVICE),
            ..Item::new(label, Some(action))
        }
    }
}

/// The items for `spec`, in order.
pub fn items(spec: &MenuSpec) -> Vec<Item> {
    let ready = spec.device_ready;
    let one = spec.count <= 1;
    let queue_label = if one {
        "Add to queue".to_owned()
    } else {
        format!("Add {} tracks to queue", spec.count)
    };
    let submenu = Item::new("Add to playlist", None);
    let go_album = Item::new("Go to album", Some(MenuAction::GoToAlbum));
    let go_artist = Item::new("Go to artist", Some(MenuAction::GoToArtist));
    let info = || Item::new("File info", Some(MenuAction::FileInfo));
    let mut v = Vec::new();
    match spec.place {
        MenuPlace::Track { search } => {
            v.push(Item::device("Play", MenuAction::Play, ready));
            v.push(Item::device("Play next", MenuAction::PlayNext, ready));
            v.push(Item::device(&queue_label, MenuAction::Queue, ready));
            v.push(submenu);
            if one {
                if search {
                    v.push(go_album);
                }
                v.push(go_artist);
                v.push(info());
            }
        }
        MenuPlace::Album => {
            v.push(Item::device("Play album", MenuAction::Play, ready));
            v.push(Item::device("Add album to queue", MenuAction::Queue, ready));
            v.push(submenu);
            v.push(go_artist);
            v.push(info());
        }
        MenuPlace::PlaylistRow => {
            v.push(Item::device("Play from here", MenuAction::Play, ready));
            v.push(Item::device("Play next", MenuAction::PlayNext, ready));
            v.push(Item::device(&queue_label, MenuAction::Queue, ready));
            v.push(submenu);
            let remove = if one {
                "Remove from playlist".to_owned()
            } else {
                format!("Remove {} tracks", spec.count)
            };
            v.push(Item::new(&remove, Some(MenuAction::Remove)));
            if one {
                v.push(info());
            }
        }
        MenuPlace::QueueRow {
            upcoming,
            play_next,
        } => {
            v.push(Item::device("Play from here", MenuAction::Play, ready));
            // Queue edits need no device: they only reorder what is queued.
            if play_next {
                v.push(Item::new("Play next", Some(MenuAction::PlayNext)));
            }
            v.push(submenu);
            if upcoming > 0 {
                let remove = if upcoming == 1 {
                    "Remove from queue".to_owned()
                } else {
                    format!("Remove {upcoming} tracks")
                };
                v.push(Item::new(&remove, Some(MenuAction::Remove)));
            }
            if one {
                v.push(go_album);
                v.push(go_artist);
                v.push(info());
            }
        }
    }
    v
}

/// The "Add to playlist" submenu: `New playlist…`, then the playlists minus `exclude`.
pub fn submenu_items(spec: &MenuSpec) -> Vec<Item> {
    let mut v = vec![Item::new("New playlist…", Some(MenuAction::AddToNew))];
    v.extend(
        spec.playlists
            .iter()
            .filter(|p| spec.exclude != Some(p.as_str()))
            .map(|p| Item::new(p, Some(MenuAction::AddTo(p.clone())))),
    );
    v
}

/// The Fluent flyout over egui's menu style: its fill, corners, outline and shadow.
/// Every menu and submenu takes it.
pub fn flyout_style(style: &mut Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.menu_margin = FLYOUT_MARGIN;
    style.visuals.menu_corner_radius = CornerRadius::same(SURFACE_RADIUS);
    style.visuals.window_fill = FLYOUT;
    style.visuals.window_stroke = Stroke::new(BORDER_WIDTH, DIALOG_STROKE);
    style.visuals.popup_shadow = SHADOW_FLYOUT;
}

/// The menu flyout that `response`'s right-click opens.
pub fn popup(response: &Response) -> Popup<'_> {
    Popup::context_menu(response).style(flyout_style)
}

/// Draws the items inside an open menu `ui`; the choice, if one was made.
pub fn show(ui: &mut Ui, spec: &MenuSpec) -> Option<MenuAction> {
    show_focused(ui, spec, false)
}

/// [`show`], with the first item taking focus when `focus_first`: the menu was just
/// opened from the keyboard.
fn show_focused(ui: &mut Ui, spec: &MenuSpec, focus_first: bool) -> Option<MenuAction> {
    // Esc with the submenu open closes only the submenu, back on its item.
    let submenu_open = MenuState::from_ui(ui, |s, _| s.open_item.is_some());
    let close_submenu =
        submenu_open && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
    if close_submenu {
        MenuState::from_ui(ui, |s, _| s.open_item = None);
    }

    let items = items(spec);
    let subs = submenu_items(spec);
    let width = menu_width(ui, items.iter());
    let sub_width = menu_width(ui, subs.iter());
    let mut chosen = None;
    ui.set_width(width);
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut first = true;
    for item in &items {
        let resp = item_row(ui, item, width, item.action.is_none());
        if focus_first && first && item.enabled {
            resp.request_focus();
            first = false;
        }
        match item.action.clone() {
            Some(action) => {
                if resp.clicked() && item.enabled {
                    chosen = Some(action);
                }
            }
            None => {
                if close_submenu {
                    resp.request_focus();
                }
                let config = MenuConfig::new()
                    .style(flyout_style)
                    .submenu_gap(FLYOUT_SUBMENU_GAP);
                let sub = SubMenu::new().config(config).show(ui, &resp, |ui| {
                    ui.set_width(sub_width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let mut picked = None;
                    for (i, sub) in subs.iter().enumerate() {
                        if item_row(ui, sub, sub_width, false).clicked() {
                            picked = sub.action.clone();
                        }
                        if i == 0 {
                            separator(ui, sub_width);
                        }
                    }
                    picked
                });
                if let Some(Some(a)) = sub.map(|s| s.inner) {
                    chosen = Some(a);
                    ui.close();
                }
            }
        }
    }
    chosen
}

/// Draws `labels` as the items of an open menu `ui`, all enabled; the index of the one
/// chosen, if any.
pub(crate) fn plain(ui: &mut Ui, labels: &[&str]) -> Option<usize> {
    let items: Vec<Item> = labels.iter().map(|l| Item::new(l, None)).collect();
    let width = menu_width(ui, items.iter());
    ui.set_width(width);
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut chosen = None;
    for (i, item) in items.iter().enumerate() {
        if item_row(ui, item, width, false).clicked() {
            chosen = Some(i);
        }
    }
    chosen
}

/// The menu's width: its widest label, held between the flyout's narrowest and widest.
fn menu_width<'a>(ui: &Ui, items: impl Iterator<Item = &'a Item>) -> f32 {
    let font = FontId::proportional(CONTEXT_MENU_ITEM_SIZE);
    let widest = items
        .map(|i| {
            ui.painter()
                .layout_no_wrap(i.label.clone(), font.clone(), TEXT)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    let chrome = 2.0 * (FLYOUT_ITEM_INSET + FLYOUT_ITEM_PADDING) + ARROW_INSET + ARROW_SIDE;
    (widest + chrome).clamp(FLYOUT_MIN_W, FLYOUT_MAX_W)
}

fn separator(ui: &mut Ui, width: f32) {
    let height = 2.0 * FLYOUT_SEPARATOR_GAP + RULE_WIDTH;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(RULE_WIDTH, STROKE),
    );
}

fn item_row(ui: &mut Ui, item: &Item, width: f32, arrow: bool) -> Response {
    let sense = if item.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (full, resp) = ui.allocate_exact_size(vec2(width, FLYOUT_ITEM_HEIGHT), sense);
    let rect = full.shrink2(vec2(FLYOUT_ITEM_INSET, 0.0));
    let enabled = item.enabled;
    resp.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, &item.label));
    let radius = CornerRadius::same(MENU_ROW_RADIUS);
    let p = ui.painter();
    if enabled {
        let fill = if resp.is_pointer_button_down_on() {
            Some(PRESSED)
        } else if resp.hovered() || resp.has_focus() {
            Some(HOVER)
        } else {
            None
        };
        if let Some(fill) = fill {
            p.rect_filled(rect, radius, fill);
        }
        if resp.has_focus() {
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(FOCUS_RING_WIDTH, FOCUS_RING),
                StrokeKind::Inside,
            );
        }
    }
    let color = if enabled { TEXT } else { DISABLED };
    let room = rect.width() - 2.0 * FLYOUT_ITEM_PADDING - if arrow { ARROW_INSET } else { 0.0 };
    let galley = truncated(
        ui,
        &item.label,
        FontId::proportional(CONTEXT_MENU_ITEM_SIZE),
        color,
        room.max(0.0),
    );
    ui.painter().galley(
        Pos2::new(
            rect.left() + FLYOUT_ITEM_PADDING,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color,
    );
    if arrow {
        // The bundled font has no chevron, so draw the triangle.
        let at = Rect::from_center_size(
            Pos2::new(rect.right() - ARROW_INSET, rect.center().y),
            Vec2::splat(ARROW_SIDE),
        );
        ui.painter().add(SubMenuButton::arrow_shape(at, color));
    }
    match item.hover {
        Some(text) => resp.on_hover_text(text),
        None => resp,
    }
}

pub enum RowAction {
    Select(usize, Click),
    Activate(usize),
    Secondary(usize),
    Menu(Vec<usize>, MenuAction),
    /// Rows dragged in an open playlist and dropped: `rows` are the shown file indices
    /// moved, `gap` the shown position they go in front of (`shown.len()` = the end).
    Drop {
        rows: Vec<usize>,
        gap: usize,
    },
}

/// A row as [`row`] takes it: its response, its title, and where its "…" More options
/// button ends on the right.
pub struct RowWidget<'a> {
    pub response: &'a Response,
    pub title: &'a str,
    /// The x of the button's right edge: left of the row's trailing columns.
    pub more_right: f32,
}

/// The row is hovered, the pointer over its "…" button included.
pub fn row_hovered(ui: &Ui, response: &Response) -> bool {
    response.hovered() || ui.rect_contains_pointer(response.rect)
}

/// Wires one row's response: primary click selects, double-click or Enter while focused
/// activates, secondary click reports `Secondary` (the app calls `Selection::secondary`),
/// Shift+F10 or the Menu key while focused, or its "…" button, opens the menu, and a menu
/// choice is returned with the rows it acts on. `spec.count` is filled in here.
pub fn row(
    ui: &mut Ui,
    widget: RowWidget<'_>,
    list: &ListId,
    shown: &[usize],
    row: usize,
    selection: &Selection,
    mut spec: MenuSpec,
) -> Option<RowAction> {
    let response = widget.response;
    let target = selection.target(list, shown, row);
    spec.count = target.len();

    let (modifiers, enter, menu_key) = response.ctx.input(|i| {
        (
            i.modifiers,
            i.key_pressed(Key::Enter),
            i.key_pressed(Key::Menu)
                // The key event's own modifiers: the input's may already be reset.
                || i.events.iter().any(|e| {
                    matches!(
                        e,
                        Event::Key { key: Key::F10, pressed: true, modifiers, .. }
                            if modifiers.shift
                    )
                }),
        )
    });
    let ctx = &response.ctx;
    let popup_id = Popup::default_response_id(response);
    let more = more_button(ui, &widget, Popup::is_id_open(ctx, popup_id));
    // Enter or Space on the focused button: the menu opens on its first item.
    let more_key = more.clicked() && more.has_focus() && keyboard_click(ui);
    let keyboard_menu = response.has_focus() && menu_key;
    // A menu opened from the keyboard sits below the row, and one from the "…" button
    // below the button, not at the pointer; the spot is kept for as long as that menu
    // stays open.
    let anchor_id = popup_id.with("keyboard_anchor");
    if keyboard_menu {
        ctx.data_mut(|d| d.insert_temp(anchor_id, response.rect.left_bottom()));
    } else if more.clicked() {
        ctx.data_mut(|d| d.insert_temp(anchor_id, more.rect.left_bottom()));
    } else if response.secondary_clicked() {
        ctx.data_mut(|d| d.remove::<Pos2>(anchor_id));
    }
    let mut popup = popup(response);
    if keyboard_menu || more.clicked() {
        popup = popup.open_memory(SetOpenCommand::Bool(true));
    }
    if let Some(pos) = ctx.data(|d| d.get_temp::<Pos2>(anchor_id)) {
        popup = popup.anchor(pos);
    }
    let chosen = popup
        .show(|ui| show_focused(ui, &spec, keyboard_menu || more_key))
        .and_then(|r| r.inner);
    if !Popup::is_id_open(ctx, popup_id) {
        ctx.data_mut(|d| d.remove::<Pos2>(anchor_id));
    }
    if let Some(action) = chosen {
        return Some(RowAction::Menu(target, action));
    }

    if response.double_clicked() || (response.has_focus() && enter) {
        Some(RowAction::Activate(row))
    } else if response.secondary_clicked() || keyboard_menu || more.clicked() {
        Some(RowAction::Secondary(row))
    } else if response.clicked() {
        Some(RowAction::Select(
            row,
            Click::from_modifiers(modifiers.command, modifiers.shift),
        ))
    } else {
        None
    }
}

/// Enter or Space was pressed this pass: what clicks a focused button.
fn keyboard_click(ui: &Ui) -> bool {
    ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space))
}

/// The row's "…" More options button, shown while the row is hovered, the button has
/// focus or the row's menu is `open`.
fn more_button(ui: &mut Ui, widget: &RowWidget<'_>, open: bool) -> Response {
    let row = widget.response.rect;
    let rect = Rect::from_center_size(
        Pos2::new(widget.more_right - MORE_BUTTON_SIZE / 2.0, row.center().y),
        Vec2::splat(MORE_BUTTON_SIZE),
    );
    let resp = ui.interact(rect, widget.response.id.with("more"), Sense::click());
    resp.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            format!("More options for {}", widget.title),
        )
    });
    let shown = open || resp.has_focus() || ui.rect_contains_pointer(row);
    if !shown || !ui.is_rect_visible(rect) {
        return resp;
    }
    let p = ui.painter();
    let radius = CornerRadius::same(MENU_ROW_RADIUS);
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, radius, PRESSED);
    } else if resp.hovered() {
        p.rect_filled(rect, radius, HOVER);
    }
    let color = if resp.hovered() { TEXT } else { TEXT_2 };
    paint_more_dots(p, rect.center(), color);
    if resp.has_focus() {
        paint_focus_ring(ui.painter(), rect, MENU_ROW_RADIUS);
    }
    resp
}

/// The "…" of a More options button, centred on `c`.
pub(crate) fn paint_more_dots(p: &egui::Painter, c: Pos2, color: Color32) {
    for k in [-1.0, 0.0, 1.0] {
        p.circle_filled(c + vec2(k * MORE_DOT_PITCH, 0.0), MORE_DOT_RADIUS, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(place: MenuPlace, count: usize) -> MenuSpec<'static> {
        MenuSpec {
            place,
            count,
            playlists: &[],
            exclude: None,
            device_ready: true,
        }
    }

    fn labels(s: &MenuSpec) -> Vec<String> {
        items(s).into_iter().map(|i| i.label).collect()
    }

    #[test]
    fn track_items_in_an_album() {
        assert_eq!(
            labels(&spec(MenuPlace::Track { search: false }, 1)),
            [
                "Play",
                "Play next",
                "Add to queue",
                "Add to playlist",
                "Go to artist",
                "File info"
            ]
        );
    }

    #[test]
    fn search_track_has_go_to_album() {
        assert_eq!(
            labels(&spec(MenuPlace::Track { search: true }, 1)),
            [
                "Play",
                "Play next",
                "Add to queue",
                "Add to playlist",
                "Go to album",
                "Go to artist",
                "File info"
            ]
        );
    }

    #[test]
    fn several_tracks_say_how_many() {
        assert_eq!(
            labels(&spec(MenuPlace::Track { search: true }, 5)),
            [
                "Play",
                "Play next",
                "Add 5 tracks to queue",
                "Add to playlist"
            ]
        );
    }

    #[test]
    fn playlist_row_items() {
        assert_eq!(
            labels(&spec(MenuPlace::PlaylistRow, 1)),
            [
                "Play from here",
                "Play next",
                "Add to queue",
                "Add to playlist",
                "Remove from playlist",
                "File info"
            ]
        );
        assert_eq!(
            labels(&spec(MenuPlace::PlaylistRow, 5)),
            [
                "Play from here",
                "Play next",
                "Add 5 tracks to queue",
                "Add to playlist",
                "Remove 5 tracks"
            ]
        );
    }

    #[test]
    fn queue_row_items() {
        let row = |upcoming, play_next| MenuPlace::QueueRow {
            upcoming,
            play_next,
        };
        assert_eq!(
            labels(&spec(row(0, false), 1)),
            [
                "Play from here",
                "Add to playlist",
                "Go to album",
                "Go to artist",
                "File info"
            ]
        );
        assert_eq!(
            labels(&spec(row(1, true), 1)),
            [
                "Play from here",
                "Play next",
                "Add to playlist",
                "Remove from queue",
                "Go to album",
                "Go to artist",
                "File info"
            ]
        );
        assert_eq!(
            labels(&spec(row(2, false), 3)),
            ["Play from here", "Add to playlist", "Remove 2 tracks"]
        );
    }

    #[test]
    fn queue_row_edits_need_no_device() {
        let mut s = spec(
            MenuPlace::QueueRow {
                upcoming: 1,
                play_next: true,
            },
            1,
        );
        s.device_ready = false;
        for i in items(&s) {
            let device = i.action == Some(MenuAction::Play);
            assert_eq!(i.enabled, !device, "{}", i.label);
        }
    }

    #[test]
    fn album_items() {
        assert_eq!(
            labels(&spec(MenuPlace::Album, 1)),
            [
                "Play album",
                "Add album to queue",
                "Add to playlist",
                "Go to artist",
                "File info"
            ]
        );
    }

    #[test]
    fn device_items_disabled_without_a_device() {
        for place in [
            MenuPlace::Track { search: true },
            MenuPlace::Album,
            MenuPlace::PlaylistRow,
            MenuPlace::QueueRow {
                upcoming: 0,
                play_next: false,
            },
        ] {
            let mut s = spec(place, 1);
            s.device_ready = false;
            for i in items(&s) {
                let device = matches!(
                    i.action,
                    Some(MenuAction::Play | MenuAction::PlayNext | MenuAction::Queue)
                );
                assert_eq!(i.enabled, !device, "{}", i.label);
                assert_eq!(
                    i.hover,
                    device.then_some("No output device. Turn on or connect your DAC."),
                    "{}",
                    i.label
                );
            }
        }
    }

    #[test]
    fn submenu_lists_new_then_playlists_without_the_open_one() {
        let names = ["A".to_string(), "B".to_string(), "C".to_string()];
        let mut s = spec(MenuPlace::PlaylistRow, 1);
        s.playlists = &names;
        s.exclude = Some("B");
        let got: Vec<_> = submenu_items(&s).into_iter().map(|i| i.action).collect();
        assert_eq!(
            got,
            [
                Some(MenuAction::AddToNew),
                Some(MenuAction::AddTo("A".into())),
                Some(MenuAction::AddTo("C".into()))
            ]
        );
        assert_eq!(submenu_items(&s)[0].label, "New playlist…");
    }
}
