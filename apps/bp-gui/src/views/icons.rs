//! Fluent System Icons (MIT, see `assets/icons/LICENSE-fluent.txt`), bundled as white
//! SVGs and tinted from the theme. One place for every view's icons.

use egui::{Color32, ImageSource, Rect, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Home,
    Album,
    Person,
    List,
    Sparkle,
    Search,
    Settings,
    ArrowLeft,
    Play,
    Shuffle,
    Speaker,
    MusicNote,
    Plug,
    Info,
    ChevronDown,
    Folder,
    Sync,
    Warning,
    Document,
    Shield,
    DataBars,
}

impl Icon {
    /// The icon's outline, or its filled form where it has one.
    fn source(self, filled: bool) -> ImageSource<'static> {
        use egui::include_image as svg;
        match (self, filled) {
            (Icon::Home, false) => svg!("../../assets/icons/home_regular.svg"),
            (Icon::Home, true) => svg!("../../assets/icons/home_filled.svg"),
            (Icon::Album, false) => svg!("../../assets/icons/album_regular.svg"),
            (Icon::Album, true) => svg!("../../assets/icons/album_filled.svg"),
            (Icon::Person, false) => svg!("../../assets/icons/person_regular.svg"),
            (Icon::Person, true) => svg!("../../assets/icons/person_filled.svg"),
            (Icon::List, false) => svg!("../../assets/icons/list_regular.svg"),
            (Icon::List, true) => svg!("../../assets/icons/list_filled.svg"),
            (Icon::Sparkle, false) => svg!("../../assets/icons/sparkle_regular.svg"),
            (Icon::Sparkle, true) => svg!("../../assets/icons/sparkle_filled.svg"),
            (Icon::Search, _) => svg!("../../assets/icons/search_regular.svg"),
            (Icon::Settings, _) => svg!("../../assets/icons/settings_regular.svg"),
            (Icon::ArrowLeft, _) => svg!("../../assets/icons/arrow_left_regular.svg"),
            (Icon::Play, _) => svg!("../../assets/icons/play_filled.svg"),
            (Icon::Shuffle, _) => svg!("../../assets/icons/arrow_shuffle_regular.svg"),
            (Icon::Speaker, _) => svg!("../../assets/icons/speaker_2_regular.svg"),
            (Icon::MusicNote, _) => svg!("../../assets/icons/music_note_2_regular.svg"),
            (Icon::Plug, _) => svg!("../../assets/icons/plug_connected_regular.svg"),
            (Icon::Info, _) => svg!("../../assets/icons/info_regular.svg"),
            (Icon::ChevronDown, _) => svg!("../../assets/icons/chevron_down_regular.svg"),
            (Icon::Folder, _) => svg!("../../assets/icons/folder_regular.svg"),
            (Icon::Sync, _) => svg!("../../assets/icons/arrow_sync_regular.svg"),
            (Icon::Warning, _) => svg!("../../assets/icons/warning_regular.svg"),
            (Icon::Document, _) => svg!("../../assets/icons/document_regular.svg"),
            (Icon::Shield, _) => svg!("../../assets/icons/shield_regular.svg"),
            (Icon::DataBars, _) => svg!("../../assets/icons/data_bar_vertical_regular.svg"),
        }
    }
}

/// The image's centre in its own 0..1 space, the pivot `paint_upside_down` turns on.
const IMAGE_CENTRE: egui::Vec2 = egui::Vec2::splat(0.5);

/// Paints `icon` turned upside down, such as the chevron of an open expander.
pub fn paint_upside_down(ui: &Ui, rect: Rect, icon: Icon, color: Color32) {
    egui::Image::new(icon.source(false))
        .tint(color)
        .rotate(std::f32::consts::PI, IMAGE_CENTRE)
        .paint_at(ui, rect);
}

/// Paints `icon` filling `rect` in `color`, filled or as its outline.
pub fn paint(ui: &Ui, rect: Rect, icon: Icon, filled: bool, color: Color32) {
    egui::Image::new(icon.source(filled))
        .tint(color)
        .paint_at(ui, rect);
}
