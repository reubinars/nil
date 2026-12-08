//! The suggestions flyout under the title bar's search field, as wide as the field:
//! matching artists, albums and tracks with their art, each group under its label,
//! then "See all results".

use egui::{Align2, Context, CornerRadius, FontId, Id, Order, Pos2, Rect, Response, Role};
use egui::{Sense, Ui, WidgetInfo, vec2};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::state::search::Suggestion;
use crate::theme::{CONTROL_RADIUS, HOVER, POPUP_GAP, TEXT, TEXT_2, TEXT_3};
use crate::theme::{SEARCH_ROW_SECONDARY_SIZE, SEARCH_ROW_TITLE_SIZE};
use crate::theme::{
    SUGGESTION_ART, SUGGESTION_ART_GAP, SUGGESTION_GROUP_ABOVE, SUGGESTION_GROUP_BELOW,
    SUGGESTION_GROUP_SIZE, SUGGESTION_INSET, SUGGESTION_LINE_GAP, SUGGESTION_ROW_HEIGHT,
    SUGGESTION_SELECTED, SUGGESTIONS_MAX_HEIGHT,
};
use crate::theme::{paint_focus_ring, popup_frame};
use crate::views::icons::{self, Icon};
use crate::views::{paint_art_rounded, truncated};

/// The side of the "See all" row's lens.
const LENS: f32 = 18.0;

/// What the flyout draws.
pub struct SuggestionsData<'a> {
    /// The text the rows were found for.
    pub query: &'a str,
    pub items: &'a [Suggestion],
    /// The row Up and Down moved to.
    pub selected: Option<usize>,
}

pub enum SuggestionsAction {
    /// Row `i` was clicked.
    Pick(usize),
    /// A click landed outside the flyout and the field, or the keyboard moved to
    /// another control.
    Closed,
}

/// The flyout's area id.
fn area_id() -> Id {
    Id::unique("search_suggestions")
}

/// The flyout under `field`, the search field's rect; `field_focused` says whether
/// the field has the keyboard.
pub fn show(
    ctx: &Context,
    field: Rect,
    field_focused: bool,
    data: &SuggestionsData,
    art: &mut ArtLoader,
) -> Option<SuggestionsAction> {
    let mut action = None;
    let mut row_focused = false;
    let area = egui::Area::new(area_id())
        .order(Order::Foreground)
        .fixed_pos(field.left_bottom() + vec2(0.0, POPUP_GAP))
        .show(ctx, |ui| {
            let frame = popup_frame();
            let inner = field.width() - frame.total_margin().sum().x;
            ui.set_width(inner);
            frame.show(ui, |ui| {
                ui.set_width(inner);
                let list = ui.interact(ui.max_rect(), area_id().with("list"), Sense::hover());
                list.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Suggestions"));
                egui::ScrollArea::vertical()
                    .max_height(SUGGESTIONS_MAX_HEIGHT)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let mut group = None;
                        for (i, item) in data.items.iter().enumerate() {
                            if let Some(label) = group_label(item)
                                && group != Some(label)
                            {
                                group_title(ui, label);
                                group = Some(label);
                            }
                            if matches!(item, Suggestion::All) {
                                if group.is_none() {
                                    none_row(ui);
                                }
                                ui.add_space(SUGGESTION_GROUP_BELOW);
                                ui.separator();
                            }
                            let selected = data.selected == Some(i);
                            let resp = row(ui, item, data.query, selected, art);
                            if selected {
                                resp.scroll_to_me(None);
                            }
                            row_focused |= resp.has_focus();
                            if resp.clicked() {
                                action = Some(SuggestionsAction::Pick(i));
                            }
                        }
                    });
            });
        });
    if action.is_none() {
        let outside = |p: Pos2| !area.response.rect.contains(p) && !field.contains(p);
        let clicked_outside =
            ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(outside));
        // A press on a row takes the keyboard from the field before its click lands,
        // so only focus on some other control counts as leaving.
        let focus_elsewhere =
            ctx.memory(|m| m.focused().is_some()) && !(field_focused || row_focused);
        if clicked_outside || focus_elsewhere {
            action = Some(SuggestionsAction::Closed);
        }
    }
    action
}

/// The label of the group `item` is in; "See all" has none.
fn group_label(item: &Suggestion) -> Option<&'static str> {
    match item {
        Suggestion::Artist(_) => Some("Artists"),
        Suggestion::Album(_) => Some("Albums"),
        Suggestion::Track(..) => Some("Tracks"),
        Suggestion::All => None,
    }
}

fn group_title(ui: &mut Ui, title: &str) {
    ui.add_space(SUGGESTION_GROUP_ABOVE);
    let galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        FontId::proportional(SUGGESTION_GROUP_SIZE),
        TEXT_3,
    );
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, title));
    ui.painter()
        .galley(rect.min + vec2(SUGGESTION_INSET, 0.0), galley, TEXT_3);
    ui.add_space(SUGGESTION_GROUP_BELOW);
}

/// Nothing in the library matches.
fn none_row(ui: &mut Ui) {
    let text = "No matches in your library";
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ui.available_width(), SUGGESTION_ROW_HEIGHT),
        Sense::hover(),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().text(
        Pos2::new(rect.left() + SUGGESTION_INSET, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(SEARCH_ROW_SECONDARY_SIZE),
        TEXT_3,
    );
}

/// A row: the art, the name over what it is, and a key hint on the selected row.
fn row(
    ui: &mut Ui,
    item: &Suggestion,
    query: &str,
    selected: bool,
    art: &mut ArtLoader,
) -> Response {
    let (title, sub, hint) = match item {
        Suggestion::Artist(t) => {
            let n = t.albums;
            let albums = if n == 1 { "album" } else { "albums" };
            (t.name.clone(), format!("Artist · {n} {albums}"), "Open")
        }
        Suggestion::Album(a) => (a.title.clone(), format!("Album · {}", a.artist), "Open"),
        Suggestion::Track(t, a) => (
            t.title.clone(),
            format!("{} · {}", a.artist, a.title),
            "Play",
        ),
        Suggestion::All => (
            format!("See all results for “{}”", query.trim()),
            String::new(),
            "Enter",
        ),
    };
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ui.available_width(), SUGGESTION_ROW_HEIGHT),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, true, &title));
    // An option is selected, not toggled, which is what `WidgetInfo::selected` gives.
    ui.ctx()
        .accesskit_node_builder(resp.id, |b| b.set_selected(selected));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let p = ui.painter();
    let radius = CornerRadius::same(CONTROL_RADIUS);
    if selected {
        p.rect_filled(rect, radius, SUGGESTION_SELECTED);
    } else if resp.hovered() {
        p.rect_filled(rect, radius, HOVER);
    }
    let art_rect = Rect::from_center_size(
        Pos2::new(
            rect.left() + SUGGESTION_INSET + SUGGESTION_ART / 2.0,
            rect.center().y,
        ),
        vec2(SUGGESTION_ART, SUGGESTION_ART),
    );
    match item {
        Suggestion::Artist(t) => {
            let state = match t.covers.first().copied() {
                Some(album) => art.texture(ui.ctx(), album, ArtKind::Thumb),
                None => ArtState::Missing,
            };
            paint_art_rounded(p, art_rect, &state, &t.name, SUGGESTION_ART / 2.0);
        }
        Suggestion::Album(a) | Suggestion::Track(_, a) => {
            let state = art.texture(ui.ctx(), a.id, ArtKind::Thumb);
            paint_art_rounded(p, art_rect, &state, &a.title, CONTROL_RADIUS);
        }
        Suggestion::All => {
            let lens = Rect::from_center_size(art_rect.center(), vec2(LENS, LENS));
            icons::paint(ui, lens, Icon::Search, false, TEXT_2);
        }
    }
    let x = art_rect.right() + SUGGESTION_ART_GAP;
    let hint_font = FontId::proportional(SEARCH_ROW_SECONDARY_SIZE);
    let hint_w = if selected {
        let g = p.layout_no_wrap(hint.to_owned(), hint_font.clone(), TEXT_2);
        g.size().x + SUGGESTION_ART_GAP
    } else {
        0.0
    };
    let width = (rect.right() - SUGGESTION_INSET - hint_w - x).max(0.0);
    let line1 = truncated(
        ui,
        &title,
        FontId::proportional(SEARCH_ROW_TITLE_SIZE),
        TEXT,
        width,
    );
    let cy = rect.center().y;
    if sub.is_empty() {
        p.galley(Pos2::new(x, cy - line1.size().y / 2.0), line1, TEXT);
    } else {
        let line2 = truncated(
            ui,
            &sub,
            FontId::proportional(SEARCH_ROW_SECONDARY_SIZE),
            TEXT_2,
            width,
        );
        let top = cy - (line1.size().y + SUGGESTION_LINE_GAP + line2.size().y) / 2.0;
        let below = top + line1.size().y + SUGGESTION_LINE_GAP;
        p.galley(Pos2::new(x, top), line1, TEXT);
        p.galley(Pos2::new(x, below), line2, TEXT_2);
    }
    if selected {
        p.text(
            Pos2::new(rect.right() - SUGGESTION_INSET, cy),
            Align2::RIGHT_CENTER,
            hint,
            hint_font,
            TEXT_2,
        );
    }
    if resp.has_focus() {
        paint_focus_ring(p, rect, CONTROL_RADIUS);
    }
    resp
}
