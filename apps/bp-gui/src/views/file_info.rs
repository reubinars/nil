//! File info: a read-only dialog showing what the library knows about a track's file or
//! an album's files. Each value is a read-only text field named by its row's label, and
//! a path is selectable text.

use egui::{Align2, FontId, Label, Rect, RichText, Sense, Ui, WidgetInfo, vec2};

use crate::art::{ArtKind, ArtLoader, ArtState};
use crate::backend::AlbumId;
use crate::theme::{
    FILE_INFO_ART_GAP, FILE_INFO_ART_RADIUS, FILE_INFO_ART_SIDE, FILE_INFO_FIELD_RADIUS,
    FILE_INFO_HEAD_GAP, FILE_INFO_KEY, FILE_INFO_KEY_GAP, FILE_INFO_PATH, FILE_INFO_PATH_SIZE,
    FILE_INFO_ROW_GAP, FILE_INFO_SECONDARY, FILE_INFO_SECONDARY_SIZE, FILE_INFO_SIZE,
    FILE_INFO_TITLE, FILE_INFO_TITLE_SIZE, FILE_INFO_VALUE, paint_focus_ring, semibold,
};
use crate::views::dialog::Dialog;
use crate::views::{paint_art_rounded, truncated};

pub const TITLE: &str = "File info";

/// What the dialog shows: whose files, and a row per value the library knows.
#[derive(Debug, Clone, PartialEq)]
pub struct FileInfoData {
    /// The track's or the album's title.
    pub title: String,
    /// The artist and album of a track, the artist of an album.
    pub subtitle: String,
    /// The album whose art is shown; `None` for a file outside the library.
    pub album: Option<AlbumId>,
    pub rows: Vec<InfoRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InfoRow {
    pub label: &'static str,
    pub value: String,
    /// A path or folder: monospace and selectable.
    pub path: bool,
}

/// Draws the dialog; `true` once it is closed.
pub fn show(ctx: &egui::Context, data: &FileInfoData, art: &mut ArtLoader) -> bool {
    Dialog::new("file_info", TITLE, "Close")
        .single()
        .show(ctx, |ui| {
            head(ui, data, art);
            ui.add_space(FILE_INFO_HEAD_GAP);
            rows(ui, &data.rows);
        })
        .is_some()
}

/// The art beside the title and subtitle.
fn head(ui: &mut Ui, data: &FileInfoData, art: &mut ArtLoader) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), FILE_INFO_ART_SIDE),
        Sense::hover(),
    );
    let cover = Rect::from_min_size(rect.min, egui::Vec2::splat(FILE_INFO_ART_SIDE));
    let state = match data.album {
        Some(id) => art.texture(ui.ctx(), id, ArtKind::Thumb),
        None => ArtState::Missing,
    };
    paint_art_rounded(
        ui.painter(),
        cover,
        &state,
        &data.title,
        FILE_INFO_ART_RADIUS,
    );
    let x = cover.right() + FILE_INFO_ART_GAP;
    let room = (rect.right() - x).max(0.0);
    let title = truncated(
        ui,
        &data.title,
        FontId::new(FILE_INFO_TITLE_SIZE, semibold()),
        FILE_INFO_TITLE,
        room,
    );
    let sub = truncated(
        ui,
        &data.subtitle,
        FontId::proportional(FILE_INFO_SECONDARY_SIZE),
        FILE_INFO_SECONDARY,
        room,
    );
    // A file outside the library has no subtitle; its title is centred alone.
    let sub = (!data.subtitle.is_empty()).then_some(sub);
    let sub_h = sub.as_ref().map_or(0.0, |g| g.size().y);
    let top = rect.center().y - (title.size().y + sub_h) / 2.0;
    let sub_top = top + title.size().y;
    ui.painter()
        .galley(egui::pos2(x, top), title, FILE_INFO_TITLE);
    if let Some(sub) = sub {
        ui.painter()
            .galley(egui::pos2(x, sub_top), sub, FILE_INFO_SECONDARY);
    }
}

/// Each row: its label in a column on the left, drawn, and its value on the right,
/// named by the label.
fn rows(ui: &mut Ui, rows: &[InfoRow]) {
    let key_font = FontId::proportional(FILE_INFO_SIZE);
    let key_w = rows
        .iter()
        .map(|r| {
            ui.painter()
                .layout_no_wrap(r.label.to_owned(), key_font.clone(), FILE_INFO_KEY)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    ui.spacing_mut().item_spacing.y = FILE_INFO_ROW_GAP;
    for row in rows {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = FILE_INFO_KEY_GAP;
            let (key, _) = ui.allocate_exact_size(
                vec2(key_w, ui.text_style_height(&egui::TextStyle::Body)),
                Sense::hover(),
            );
            ui.painter().text(
                key.left_top(),
                Align2::LEFT_TOP,
                row.label,
                key_font.clone(),
                FILE_INFO_KEY,
            );
            let text = if row.path {
                RichText::new(&row.value)
                    .font(FontId::monospace(FILE_INFO_PATH_SIZE))
                    .color(FILE_INFO_PATH)
            } else {
                RichText::new(&row.value)
                    .size(FILE_INFO_SIZE)
                    .color(FILE_INFO_VALUE)
            };
            let resp = ui.add(Label::new(text).wrap().selectable(row.path));
            // A label node takes its name from its value, so the value is also a
            // read-only text field named by its row, as in a Windows Properties
            // dialog, and like one it is a tab stop.
            let field = ui.interact(
                resp.rect,
                resp.id.with("field"),
                Sense::focusable_noninteractive(),
            );
            let (label, value) = (row.label, row.value.clone());
            field.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, label));
            ui.ctx().accesskit_node_builder(field.id, |b| {
                b.set_label(label);
                b.set_value(value);
                b.set_read_only();
            });
            if field.has_focus() {
                paint_focus_ring(ui.painter(), field.rect, FILE_INFO_FIELD_RADIUS);
            }
        });
    }
}
