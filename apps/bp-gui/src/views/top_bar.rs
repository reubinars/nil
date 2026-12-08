//! The title bar, all icons: the nil wordmark and Back on the left; the page icons in
//! the middle (Home, Albums, Artists, Playlists, then each plugin's), the current one
//! filled with a dot under it; search, Settings and the window's caption buttons on the
//! right. Its empty space moves the window.

use egui::{Align2, Context, Id, Rect, Response, Role, Sense, Ui, UiBuilder, WidgetInfo};
use egui::{Vec2, pos2, vec2};

use crate::state::nav::Tab;
use crate::state::size_class::SizeClass;
use crate::theme::{HOVER, MOTION_FAST, MOTION_NORMAL, TEXT, TEXT_3, ease_decelerate, ease_point};
use crate::theme::{
    PAGE_DOT, PAGE_DOT_LIFT, PAGE_DOT_RADIUS, PAGE_ICON_GAP, SEARCH_FIELD, SEARCH_FIELD_FOCUSED,
    SEARCH_FIELD_PADDING, TITLE_BAR_BUTTON_GAP, TITLE_BAR_BUTTON_RADIUS, TITLE_BAR_GROUP_GAP,
    TITLE_BAR_ICON, TITLE_BAR_INSET, glide, paint_focus_ring, search_open_width,
};
use crate::views::icons::{self, Icon};
use crate::views::{window_controls, wordmark};

/// A title-bar button: the wordmark's box, Back, search while closed and Settings.
const BUTTON: Vec2 = vec2(40.0, 36.0);
/// A page icon's button, a little wider.
const PAGE_BUTTON: Vec2 = vec2(44.0, 36.0);
/// The side of an icon's box.
const ICON_SIDE: f32 = 20.0;
const WORDMARK_HEIGHT: f32 = 20.0;
/// The dot under the current page's icon.
const DOT: Vec2 = vec2(16.0, 3.0);
/// The open search field's height.
const SEARCH_HEIGHT: f32 = 32.0;
/// How far Back slides in from as it fades in.
const BACK_SLIDE: f32 = 6.0;

pub struct TopBarData {
    pub tab: Option<Tab>,
    /// One tab per plugin panel, after Playlists: (plugin folder name, label).
    pub plugins: Vec<(String, String)>,
    /// Back shows off Home, while there is a page to go back to.
    pub show_back: bool,
    pub settings_open: bool,
    /// The search field's text: what was typed, else the search page's query.
    pub query: String,
    /// The window's size class.
    pub size_class: SizeClass,
}

pub enum TopBarAction {
    Back,
    Tab(Tab),
    /// The search field's text changed to this.
    QueryChanged(String),
    /// The search field got the keyboard.
    SearchFocused,
    /// The suggestions flyout closed itself: a click outside it, or the keyboard left.
    SuggestionsClosed,
    /// Suggestion row `i` was clicked.
    Suggestion(usize),
    Settings,
}

/// The search field's id, for `Ctrl+F`.
pub fn search_id() -> Id {
    Id::unique("top_bar_search")
}

pub fn show(ui: &mut Ui, data: &TopBarData, query: &mut String) -> Option<TopBarAction> {
    let mut action = None;
    let bar = ui.max_rect();
    window_controls::drag_area(ui, bar);
    let ctx = ui.ctx().clone();
    let at = |x: f32, size: Vec2| Rect::from_min_size(pos2(x, bar.center().y - size.y / 2.0), size);

    // Left: the wordmark, then Back.
    let mark = at(bar.left() + TITLE_BAR_INSET, BUTTON);
    wordmark::show_in(ui, mark, WORDMARK_HEIGHT);
    let back = at(mark.right() + TITLE_BAR_BUTTON_GAP, BUTTON);
    if back_button(ui, back, data.show_back).is_some_and(|r| r.clicked()) {
        action = Some(TopBarAction::Back);
    }

    // Right: the caption buttons, Settings, then search opening leftwards.
    let caps = Rect::from_min_max(
        pos2(bar.right() - window_controls::WIDTH, bar.top()),
        bar.right_bottom(),
    );
    window_controls::buttons(ui, caps);
    let settings = at(caps.left() - TITLE_BAR_GROUP_GAP - BUTTON.x, BUTTON);
    let resp = icon_button(ui, settings, Icon::Settings, "Settings", data.settings_open);
    if resp.clicked() {
        action = Some(TopBarAction::Settings);
    }
    let search_right = settings.left() - TITLE_BAR_BUTTON_GAP;
    let search_width = search_width(&ctx, query);
    let field = search(ui, search_right, search_width, bar.center().y, query);
    if field.changed() {
        action = Some(TopBarAction::QueryChanged(query.clone()));
    } else if field.gained_focus() {
        action = Some(TopBarAction::SearchFocused);
    }
    let search_left = search_right - search_width;

    // Middle: the page icons, centred in the window while they fit between the sides.
    let mut tabs = vec![
        (Tab::Home, Icon::Home, "Home"),
        (Tab::Albums, Icon::Album, "Albums"),
        (Tab::Artists, Icon::Person, "Artists"),
        (Tab::Playlists, Icon::List, "Playlists"),
    ];
    for (id, label) in &data.plugins {
        tabs.push((Tab::Plugin(id.clone()), Icon::Sparkle, label.as_str()));
    }
    let step = PAGE_BUTTON.x + PAGE_ICON_GAP;
    let width = step * tabs.len() as f32 - PAGE_ICON_GAP;
    let min_left = back.right() + TITLE_BAR_GROUP_GAP;
    let max_left = search_left - TITLE_BAR_GROUP_GAP - width;
    let left = (bar.center().x - width / 2.0).min(max_left).max(min_left);
    // While the open search field leaves no room, the page icons step aside.
    if left <= max_left {
        let mut current = None;
        for (i, (tab, icon, label)) in tabs.into_iter().enumerate() {
            let rect = at(left + step * i as f32, PAGE_BUTTON);
            let selected = data.tab.as_ref() == Some(&tab);
            if selected {
                current = Some(i);
            }
            if page_button(ui, rect, icon, label, selected).clicked() {
                action = Some(TopBarAction::Tab(tab));
            }
        }
        page_dot(ui, current, |i| at(left + step * i, PAGE_BUTTON));
    }
    action
}

/// The dot under the current page's icon: it slides from icon to icon, and fades out
/// while no page icon is current (Settings, search, an album).
fn page_dot(ui: &Ui, current: Option<usize>, button_at: impl Fn(f32) -> Rect) {
    let ctx = ui.ctx();
    let id = Id::unique("title_bar_page_dot");
    let last = ctx.data(|d| d.get_temp::<f32>(id.with("last")));
    let Some(target) = current.map(|i| i as f32).or(last) else {
        return;
    };
    ctx.data_mut(|d| d.insert_temp(id.with("last"), target));
    let at = glide(ctx, id, target, MOTION_NORMAL, ease_point);
    let shown =
        ctx.animate_bool_with_time(id.with("shown"), current.is_some(), MOTION_FAST.secs(ctx));
    if shown <= 0.0 {
        return;
    }
    let button = button_at(at);
    let centre = pos2(
        button.center().x,
        button.bottom() - PAGE_DOT_LIFT - DOT.y / 2.0,
    );
    ui.painter().rect_filled(
        Rect::from_center_size(centre, DOT),
        PAGE_DOT_RADIUS,
        PAGE_DOT.gamma_multiply(shown),
    );
}

/// A title-bar button's hover fill, its icon and its focus ring. `bright` draws the icon
/// in TEXT, as under the pointer.
fn paint_button(ui: &Ui, rect: Rect, resp: &Response, icon: Icon, filled: bool, bright: bool) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, TITLE_BAR_BUTTON_RADIUS, HOVER);
    }
    let color = if bright || resp.hovered() {
        TEXT
    } else {
        TITLE_BAR_ICON
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIDE));
    icons::paint(ui, icon_rect, icon, filled, color);
    if resp.has_focus() {
        paint_focus_ring(p, rect, TITLE_BAR_BUTTON_RADIUS);
    }
}

/// An icon button with `label` for screen readers and as its tooltip.
fn icon_button(ui: &mut Ui, rect: Rect, icon: Icon, label: &str, bright: bool) -> Response {
    let resp = ui.interact(
        rect,
        ui.scope_id().with(("title_bar", label)),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    paint_button(ui, rect, &resp, icon, false, bright);
    resp.on_hover_text(label)
}

/// A page icon: a tab, selected (and filled) while its page is current.
fn page_button(ui: &mut Ui, rect: Rect, icon: Icon, label: &str, selected: bool) -> Response {
    let resp = ui.interact(
        rect,
        ui.scope_id().with(("title_bar_page", label)),
        Sense::click(),
    );
    resp.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Tab, true, label);
        info.selected = Some(selected);
        info
    });
    paint_button(ui, rect, &resp, icon, selected, selected);
    resp.on_hover_text(label)
}

/// Back, fading and sliding in off Home; gone (`None`) while hidden.
fn back_button(ui: &mut Ui, rect: Rect, show: bool) -> Option<Response> {
    let ctx = ui.ctx().clone();
    let id = ui.scope_id().with("title_bar_back");
    let shown = ctx.animate_bool_with_time(id, show, MOTION_FAST.secs(&ctx));
    if !show {
        // Fading out: drawn, but no longer a control.
        if shown > 0.0 {
            let rect = rect.translate(vec2(-BACK_SLIDE * (1.0 - shown), 0.0));
            let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIDE));
            icons::paint(
                ui,
                icon_rect,
                Icon::ArrowLeft,
                false,
                TITLE_BAR_ICON.gamma_multiply(shown),
            );
        }
        return None;
    }
    let rect = rect.translate(vec2(-BACK_SLIDE * (1.0 - shown), 0.0));
    let resp = ui.interact(rect, id.with("button"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Back"));
    paint_button(ui, rect, &resp, Icon::ArrowLeft, false, false);
    Some(resp.on_hover_text("Back"))
}

/// Whether the search field is open: while the user types in it, or holds a query.
fn search_open(ctx: &Context, query: &str) -> bool {
    !query.is_empty() || ctx.memory(|m| m.has_focus(search_id()))
}

/// The search field's width this frame, opening and closing over MOTION_NORMAL.
fn search_width(ctx: &Context, query: &str) -> f32 {
    let target = if search_open(ctx, query) {
        search_open_width(ctx.content_rect().width())
    } else {
        BUTTON.x
    };
    glide(
        ctx,
        Id::unique("title_bar_search_width"),
        target,
        MOTION_NORMAL,
        ease_decelerate,
    )
}

/// The search field's rect as last drawn, for the suggestions flyout under it.
pub fn search_rect(ctx: &Context) -> Option<Rect> {
    ctx.data(|d| d.get_temp(search_rect_id()))
}

fn search_rect_id() -> Id {
    Id::unique("top_bar_search_rect")
}

/// Search: a lens that opens into a field `width` wide, its right edge at `right`.
/// Returns the text edit's response.
fn search(ui: &mut Ui, right: f32, width: f32, centre_y: f32, query: &mut String) -> Response {
    let ctx = ui.ctx().clone();
    let open = search_open(&ctx, query);
    let rect = Rect::from_min_max(
        pos2(right - width, centre_y - SEARCH_HEIGHT / 2.0),
        pos2(right, centre_y + SEARCH_HEIGHT / 2.0),
    );
    let focused = ctx.memory(|m| m.has_focus(search_id()));
    let opened = width > BUTTON.x;
    if opened {
        let fill = if focused {
            SEARCH_FIELD_FOCUSED
        } else {
            SEARCH_FIELD
        };
        ui.painter()
            .rect_filled(rect, TITLE_BAR_BUTTON_RADIUS, fill);
    }

    // The lens: a click opens the field and puts the cursor in it.
    let lens = Rect::from_min_size(rect.min, vec2(BUTTON.x, rect.height()));
    let lens_resp = ui.interact(
        lens,
        ui.scope_id().with("title_bar_search_lens"),
        Sense::click(),
    );
    // Focus is asked for once the field is drawn: asked for now, the field would give it
    // up this same frame to a click outside its own rect.
    let lens_clicked = lens_resp.clicked();
    let lit = lens_resp.hovered() && !opened;
    if lit {
        ui.painter()
            .rect_filled(lens, TITLE_BAR_BUTTON_RADIUS, HOVER);
    }
    let icon_color = if lit { TEXT } else { TITLE_BAR_ICON };
    let icon_rect = Rect::from_center_size(lens.center(), Vec2::splat(ICON_SIDE));
    icons::paint(ui, icon_rect, Icon::Search, false, icon_color);
    lens_resp.on_hover_text("Search (Ctrl+F)");

    // The field: always there, so Ctrl+F and Tab reach it; clipped to the open width.
    let text = Rect::from_min_max(
        pos2(lens.right(), rect.top()),
        pos2(
            (rect.right() - SEARCH_FIELD_PADDING).max(lens.right()),
            rect.bottom(),
        ),
    );
    let mut edit = egui::TextEdit::singleline(query)
        .id(search_id())
        .frame(egui::Frame::NONE)
        .align(Align2::LEFT_CENTER)
        .desired_width(text.width());
    if open {
        edit = edit.hint_text(egui::RichText::new("Search artists, albums, tracks").color(TEXT_3));
    }
    let resp = ui
        .scope_builder(UiBuilder::new().max_rect(text), |ui| {
            ui.set_clip_rect(text.intersect(ui.clip_rect()));
            ui.add_sized(text.size(), edit)
        })
        .inner;
    if lens_clicked {
        resp.request_focus();
    }
    ctx.accesskit_node_builder(resp.id, |b| b.set_label("Search"));
    // Focus shows as the brighter fill and the caret, with no ring (the approved mockup).
    ctx.data_mut(|d| d.insert_temp(search_rect_id(), rect));
    resp
}
