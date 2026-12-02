//! Neutral dark theme, bundled fonts and CJK font fallback.
use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Id, Margin,
    Stroke, Vec2,
};
use std::path::PathBuf;
use std::sync::Arc;

pub const WINDOW: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
pub const BAR: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x0E);
pub const SURFACE: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);
pub const RAISED: Color32 = Color32::from_rgb(0x23, 0x23, 0x23);
pub const HOVER: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
/// Selected rows; brighter than HOVER so selected, hovered and playing differ.
pub const SELECTED: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
pub const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
pub const TEXT_2: Color32 = Color32::from_rgb(0xA8, 0xA8, 0xA8);
pub const TEXT_3: Color32 = Color32::from_rgb(0x8A, 0x8A, 0x8A);
pub const DISABLED: Color32 = Color32::from_rgb(0x5A, 0x5A, 0x5A);

// White at opacity `a` is written premultiplied, `(a, a, a, a)`, as egui's
// `from_white_alpha(a)` builds it, because that function is not `const`.

/// Secondary text on art rows (the queue, panel track lists) and over the Now Playing
/// backdrop.
pub const TEXT_DIM: Color32 = Color32::from_rgba_premultiplied(190, 190, 190, 190);
/// Text and icons on a primary button: a white pill, the play disc, a white button.
pub const TEXT_ON_PRIMARY: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
/// Error text under a field or a list.
pub const ERROR_TEXT: Color32 = Color32::from_rgb(0xE5, 0x73, 0x73);
/// An image drawn in its own colours, with no tint. Not a design colour: anything but
/// white tints every cover.
pub const UNTINTED: Color32 = Color32::WHITE;
/// Where an album has no art yet.
pub const ART_PLACEHOLDER: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);
/// The layers of the soft drop shadow, outermost first.
pub const SHADOW: [Color32; 3] = [
    Color32::from_black_alpha(14),
    Color32::from_black_alpha(24),
    Color32::from_black_alpha(36),
];

/// The bar's seek track, behind the played part.
pub const SEEK_TRACK_BAR: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);
/// Now Playing's seek track, over the backdrop.
pub const SEEK_TRACK_NOW_PLAYING: Color32 = Color32::from_rgba_premultiplied(56, 56, 56, 56);
/// The bottom of the wash under the bar; its top is clear.
pub const BAR_WASH: Color32 = Color32::from_black_alpha(235);
/// A transport button's icon, or the play disc's fill, under the pointer.
pub const TRANSPORT_HOVER: Color32 = Color32::WHITE;
/// The fatal-error line: inverted, with a black Retry button.
pub const FATAL_LINE: Color32 = Color32::WHITE;
pub const FATAL_LINE_TEXT: Color32 = Color32::BLACK;
pub const RETRY_FILL: Color32 = Color32::BLACK;
pub const RETRY_BORDER: Color32 = Color32::BLACK;
pub const RETRY_TEXT: Color32 = Color32::WHITE;

/// Now Playing's track title.
pub const NOW_PLAYING_TITLE: Color32 = Color32::WHITE;
/// The text in Now Playing's bit-perfect badge.
pub const NOW_PLAYING_BADGE_TEXT: Color32 = Color32::WHITE;
/// Now Playing's round close button.
pub const NOW_PLAYING_CLOSE: Color32 = Color32::from_black_alpha(76);
pub const NOW_PLAYING_CLOSE_HOVER: Color32 = Color32::from_black_alpha(120);
pub const NOW_PLAYING_CLOSE_ICON: Color32 = Color32::WHITE;

/// Art row fills, in the queue and in panel track lists: the current track, and a row
/// under the pointer.
pub const ART_ROW_CURRENT: Color32 = Color32::from_rgba_premultiplied(40, 40, 40, 40);
pub const ART_ROW_HOVER: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
/// The veil over a dimmed art row's art.
pub const ART_ROW_DIM_ART: Color32 = Color32::from_black_alpha(110);
/// An art row's title, before dimming.
pub const ART_ROW_TITLE: Color32 = Color32::WHITE;

/// The spectrum's bars: Now Playing's fade from top to bottom, and the bar's mini one.
pub const SPECTRUM_TOP: Color32 = Color32::from_rgba_premultiplied(242, 242, 242, 242);
pub const SPECTRUM_BOTTOM: Color32 = Color32::from_rgba_premultiplied(89, 89, 89, 89);
pub const SPECTRUM_MINI: Color32 = Color32::from_rgba_premultiplied(191, 191, 191, 191);

/// The outline of a secondary pill button.
pub const PILL_OUTLINE: Color32 = Color32::from_rgba_premultiplied(80, 80, 80, 80);
/// The outline of a format chip in an album header.
pub const FORMAT_CHIP_OUTLINE: Color32 = Color32::from_rgba_premultiplied(80, 80, 80, 80);
/// The outline of a format tag on an album tile.
pub const ALBUM_TAG_OUTLINE: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
/// The outline of an album tile's art under the pointer.
pub const ALBUM_TILE_HOVER: Color32 = Color32::WHITE;
/// The border of a Settings card.
pub const CARD_BORDER: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
/// The window's close button under the pointer, as on Windows.
pub const WINDOW_CLOSE_HOVER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

const SELECTION_GREY: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);

// Type scale: every font size in points, one token per role. Roles that share a size
// keep their own tokens, so one can change without the others.

/// A page's title, in bold.
pub const PAGE_TITLE_SIZE: f32 = 40.0;
/// The count beside a page's title.
pub const PAGE_COUNT_SIZE: f32 = 14.0;
/// A section's title in search results.
pub const SECTION_TITLE_SIZE: f32 = 22.0;
/// A heading a plugin puts in its panel.
pub const PANEL_HEADING_SIZE: f32 = 22.0;
/// The upper-case label over a panel's track list.
pub const PANEL_LABEL_SIZE: f32 = 12.0;
/// "No results" in search.
pub const NO_RESULTS_SIZE: f32 = 16.0;
/// The empty library's message and its Add music folder button.
pub const EMPTY_LIBRARY_TITLE_SIZE: f32 = 18.0;
pub const EMPTY_LIBRARY_BUTTON_SIZE: f32 = 14.0;
/// A playlist's name in the list of playlists.
pub const PLAYLIST_ROW_SIZE: f32 = 16.0;
/// The notes under a playlist's title: tracks not found, playing now.
pub const PLAYLIST_NOTE_SIZE: f32 = 14.0;

/// The album page's header: its title, the "ALBUM" label over it, the artist link,
/// the year, track count and length, and the format chip.
pub const ALBUM_TITLE_SIZE: f32 = 52.0;
pub const ALBUM_LABEL_SIZE: f32 = 12.0;
pub const ALBUM_ARTIST_SIZE: f32 = 18.0;
pub const ALBUM_FACTS_SIZE: f32 = 13.0;
pub const FORMAT_CHIP_SIZE: f32 = 12.0;
/// The album page's white Play pill.
pub const PLAY_BUTTON_SIZE: f32 = 14.0;
/// The "#  TITLE  FORMAT  TIME" header over an album's tracks.
pub const COLUMN_HEADER_SIZE: f32 = 11.0;

/// An album tile's caption and the format tag at its right.
pub const ALBUM_TILE_TITLE_SIZE: f32 = 13.0;
pub const ALBUM_TILE_ARTIST_SIZE: f32 = 12.0;
pub const ALBUM_TAG_SIZE: f32 = 10.0;
/// An artist tile's name and album count.
pub const ARTIST_TILE_NAME_SIZE: f32 = 14.0;
pub const ARTIST_TILE_ALBUMS_SIZE: f32 = 12.0;

/// A track row in a track list or on the album page: the title (semibold on the
/// current track), the artist, and the monospaced number, format and time.
pub const TRACK_ROW_TITLE_SIZE: f32 = 14.0;
pub const TRACK_ROW_ARTIST_SIZE: f32 = 13.0;
pub const TRACK_ROW_MONO_SIZE: f32 = 12.0;
/// A track in search results: the title, "artist · album" under it, and the
/// monospaced format and time.
pub const SEARCH_ROW_TITLE_SIZE: f32 = 14.0;
pub const SEARCH_ROW_SECONDARY_SIZE: f32 = 12.0;
pub const SEARCH_ROW_MONO_SIZE: f32 = 12.0;
/// An art row, in the queue and in panel track lists: the title, the artist under
/// it, and the time.
pub const ART_ROW_TITLE_SIZE: f32 = 14.0;
pub const ART_ROW_SECONDARY_SIZE: f32 = 12.0;
pub const ART_ROW_TIME_SIZE: f32 = 12.0;

/// A tab in the top bar.
pub const TAB_SIZE: f32 = 14.0;
/// The text on a pill button.
pub const PILL_SIZE: f32 = 14.0;
/// The label beside a switch.
pub const SWITCH_LABEL_SIZE: f32 = 14.0;
/// An item in a context menu.
pub const CONTEXT_MENU_ITEM_SIZE: f32 = 14.0;
/// The device list: its "OUTPUT" heading, an output's name, and a link row.
pub const DEVICE_LIST_HEADING_SIZE: f32 = 11.0;
pub const DEVICE_LIST_ROW_SIZE: f32 = 14.0;
pub const DEVICE_LIST_LINK_SIZE: f32 = 13.0;

/// A Settings card's heading, and a row's label in its left column.
pub const CARD_HEADING_SIZE: f32 = 18.0;
pub const SETTING_LABEL_SIZE: f32 = 13.0;
/// A rate a device supports, listed in Settings.
pub const DEVICE_FORMAT_SIZE: f32 = 12.0;
/// The end of a crashed plugin's stderr, in Settings.
pub const PLUGIN_STDERR_SIZE: f32 = 12.0;

/// The bar's track title, and "artist · album" under it.
pub const BAR_TITLE_SIZE: f32 = 14.0;
pub const BAR_SECONDARY_SIZE: f32 = 12.0;
/// "device · Idle" in the bar when nothing plays.
pub const BAR_IDLE_SIZE: f32 = 12.0;
/// The device button's name, in the bar.
pub const DEVICE_BUTTON_SIZE: f32 = 13.0;
/// The bar's position and length beside the seek line.
pub const BAR_TIME_SIZE: f32 = 11.0;
/// A notice in the bar and its Undo.
pub const BAR_NOTICE_SIZE: f32 = 12.0;
/// The bar's badge, and the format line or underrun count beside it.
pub const BAR_BADGE_SIZE: f32 = 11.0;
pub const BAR_FORMAT_SIZE: f32 = 11.0;
/// The signal path shown on hovering the badge.
pub const SIGNAL_PATH_SIZE: f32 = 12.0;
/// The fatal-error line's message.
pub const FATAL_LINE_SIZE: f32 = 12.0;

/// Now Playing's track title, and "artist · album" under it.
pub const NOW_PLAYING_TITLE_SIZE: f32 = 24.0;
pub const NOW_PLAYING_SECONDARY_SIZE: f32 = 15.0;
/// Now Playing's position and length beside the seek line.
pub const NOW_PLAYING_TIME_SIZE: f32 = 11.0;
/// Now Playing's bit-perfect badge, the format beside it, and the device name.
pub const NOW_PLAYING_BADGE_SIZE: f32 = 12.0;
pub const NOW_PLAYING_FORMAT_SIZE: f32 = 12.0;
pub const NOW_PLAYING_DEVICE_SIZE: f32 = 12.0;
/// The "QUEUE" header over the play queue on Now Playing.
pub const QUEUE_HEADER_SIZE: f32 = 12.0;
/// A notice on Now Playing and its Undo.
pub const NOW_PLAYING_NOTICE_SIZE: f32 = 12.0;

// Geometry: corner radii, spacing steps, and the frames and shadows. Each is a design
// value, so it lives here however many views use it. A widget internal (a view's own
// width or height, icon drawing coordinates, a drawn circle's size, a value worked out
// from another constant) is a named constant in its view instead.

/// Buttons, combo boxes, the rows inside a Settings card, and the bar's fatal-error
/// line and device button.
pub const WIDGET_RADIUS: u8 = 6;
/// Padding inside a button.
pub const BUTTON_PADDING: Vec2 = egui::vec2(14.0, 7.0);
/// Album art on an album tile and on the album page.
pub const ART_RADIUS: u8 = 6;
/// A track row in a list: an album page, a playlist, search results.
pub const LIST_ROW_RADIUS: u8 = 4;
/// A row in a popup: a context menu item, an output in the device list.
pub const MENU_ROW_RADIUS: u8 = 5;
/// Space between rows in a popup.
pub const MENU_ROW_SPACING: f32 = 2.0;
/// Space between a popup row's left edge and its text.
pub const MENU_ROW_PADDING: f32 = 10.0;
/// The height a separator takes in a popup, its line across the middle.
pub const MENU_SEPARATOR_HEIGHT: f32 = 9.0;
/// Space between a popup separator's ends and the popup's sides.
pub const MENU_SEPARATOR_INSET: f32 = 4.0;
/// Space between art rows, in the queue and in panel track lists.
pub const ART_ROW_SPACING: f32 = 2.0;
/// A format tag on an album tile, a format chip in an album header, a badge in the bar.
pub const TAG_RADIUS: u8 = 3;
/// The margin around a library page (everything but Now Playing), under the top bar.
pub const PAGE_MARGIN: Margin = Margin {
    left: 32,
    right: 32,
    top: 28,
    bottom: 0,
};
/// Space between a library page's heading and its content.
pub const HEADING_GAP: f32 = 24.0;
/// Space between a page title and the count beside it.
pub const PAGE_COUNT_GAP: f32 = 14.0;
/// Space between pill buttons in a row.
pub const PILL_SPACING: f32 = 10.0;
/// Space under a row of pill buttons, before the list they act on.
pub const PILLS_GAP: f32 = 16.0;
/// Space between a dialog's parts: its title, its body and its buttons.
pub const DIALOG_GAP: f32 = 12.0;
/// Space above the error line in a dialog.
pub const DIALOG_ERROR_GAP: f32 = 6.0;
/// Corners of a popup, such as the device list.
pub const POPUP_RADIUS: u8 = 8;
/// Space inside a popup's border.
pub const POPUP_MARGIN: Margin = Margin::same(6);
/// Space between a popup and the button that opened it.
pub const POPUP_GAP: f32 = 8.0;
/// How far each layer of the soft drop shadow reaches past what casts it, outermost
/// first. One grow per shadow colour: a length mismatch does not compile.
pub const SHADOW_GROWS: [f32; SHADOW.len()] = [6.0, 4.0, 2.0];
/// How far the soft drop shadow falls below what casts it.
pub const SHADOW_OFFSET: f32 = 4.0;

// Stroke widths of the chrome, one per kind of line. A stroke that draws an icon or a
// glyph is icon drawing: a named constant in its view.
/// A hairline rule: the top bar's bottom edge, a column header's and a playlist row's
/// divider, a popup's separator.
pub const RULE_WIDTH: f32 = 1.0;
/// An outline: a card, the capability grid, a chip, a tag, a pill, a button, and the
/// hover outline round a tile or a button.
pub const BORDER_WIDTH: f32 = 1.0;
/// A line through or under text: a link's hover underline, an unsupported format's
/// strike-through.
pub const TEXT_LINE_WIDTH: f32 = 1.0;
/// The line where a dragged row will land.
pub const DROP_LINE_WIDTH: f32 = 2.0;

// A switch.
/// Space between a switch's track and its label.
pub const SWITCH_LABEL_GAP: f32 = 8.0;

// Settings.
/// Space between the heading and the cards, and between cards.
pub const SETTINGS_CARD_GAP: f32 = 22.0;
/// Space above the version line under the last card.
pub const SETTINGS_VERSION_GAP: f32 = 16.0;
/// A card's corners, and the space inside its border.
pub const SETTINGS_CARD_RADIUS: u8 = 10;
pub const SETTINGS_CARD_MARGIN: Margin = Margin::symmetric(24, 22);
/// Space between a card's heading row and its body.
pub const SETTINGS_CARD_BODY_GAP: f32 = 14.0;
/// Space between the rows of the Audio card.
pub const SETTINGS_AUDIO_ROW_GAP: f32 = 16.0;
/// Space between the output device's combo box and Re-probe.
pub const SETTINGS_REPROBE_GAP: f32 = 8.0;
/// Space above the DoP switch.
pub const SETTINGS_DOP_GAP: f32 = 12.0;
/// The capability table's corners, the space inside its border, and between its cells.
pub const SETTINGS_CAP_GRID_RADIUS: u8 = 8;
pub const SETTINGS_CAP_GRID_MARGIN: Margin = Margin::same(12);
pub const SETTINGS_CAP_CELL_SPACING: Vec2 = egui::vec2(18.0, 8.0);
/// Space above the DSD rates, and after each.
pub const SETTINGS_DSD_GAP: f32 = 8.0;
pub const SETTINGS_DSD_SPACING: f32 = 10.0;
/// Space inside a library folder's row.
pub const SETTINGS_FOLDER_MARGIN: Margin = Margin::symmetric(12, 8);
/// Space between stacked parts of a card: folder rows, the parts of a plugin's row.
pub const SETTINGS_STACK_GAP: f32 = 6.0;
/// Space under a line that belongs with the next: a file that couldn't be read, the
/// plugin warning, a plugin's description.
pub const SETTINGS_LINE_GAP: f32 = 4.0;
/// Space above the data folder's fallback note.
pub const SETTINGS_NOTE_GAP: f32 = 8.0;
/// Space between the Plugins heading and its warning.
pub const SETTINGS_PLUGIN_WARNING_GAP: f32 = 12.0;
/// Space between plugin rows.
pub const SETTINGS_PLUGIN_ROW_GAP: f32 = 8.0;
/// Space inside a plugin's row.
pub const SETTINGS_PLUGIN_MARGIN: Margin = Margin::symmetric(12, 10);
/// Space between a confirmation dialog's title and its body.
pub const SETTINGS_DIALOG_TITLE_GAP: f32 = 8.0;

// The album grid and the empty library.
/// Space between tiles across.
pub const ALBUM_TILE_GAP: f32 = 20.0;
/// Space between rows.
pub const ALBUM_TILE_ROW_GAP: f32 = 24.0;
/// Space between a tile's art and its caption.
pub const ALBUM_CAPTION_GAP: f32 = 8.0;
/// Space between a tile's title and its artist.
pub const ALBUM_CAPTION_LINE_GAP: f32 = 2.0;
/// Space between a tile's caption text and its format tag.
pub const ALBUM_TAG_GAP: f32 = 8.0;
/// Space inside a tile's format tag, across and down.
pub const ALBUM_TAG_PADDING: Vec2 = egui::vec2(4.0, 1.0);
/// Space between the empty page's text and its button.
pub const EMPTY_LIBRARY_BUTTON_GAP: f32 = 16.0;

// The album page.
/// Space between the header and the track list, and between the cover and the text.
pub const ALBUM_HEADER_GAP: f32 = 32.0;
/// Space between the header's lines: title, artist, facts.
pub const ALBUM_HEADER_LINE_SPACING: f32 = 10.0;
/// Extra space between the facts and the Play button.
pub const ALBUM_PLAY_GAP: f32 = 8.0;
/// Space between the facts and their dots.
pub const ALBUM_FACT_SPACING: f32 = 8.0;
/// Space above a disc's label: less above the first.
pub const ALBUM_FIRST_DISC_GAP: f32 = 8.0;
pub const ALBUM_DISC_GAP: f32 = 18.0;
/// Space between a disc's label and its tracks.
pub const ALBUM_DISC_LABEL_GAP: f32 = 6.0;
/// Space under the column header's divider.
pub const ALBUM_COLUMN_HEADER_GAP: f32 = 4.0;
/// Space inside a format chip, around its text.
pub const FORMAT_CHIP_PADDING: Vec2 = egui::vec2(5.0, 2.0);
/// Space inside the Play pill, left of its triangle and right of its text.
pub const ALBUM_PLAY_PADDING: f32 = 24.0;
/// Space between the Play pill's triangle and its text.
pub const ALBUM_PLAY_ICON_GAP: f32 = 8.0;

// Artist tiles.
/// Space between tiles in a row of artists.
pub const ARTIST_ROW_GAP: f32 = 20.0;
/// Space between a tile's circle and its name.
pub const ARTIST_CAPTION_GAP: f32 = 10.0;
/// Space between a tile's name and its album count.
pub const ARTIST_CAPTION_LINE_GAP: f32 = 2.0;

// The bar.
/// Space between the bar's left and right groups and the window's edges.
pub const BAR_SIDE_PAD: f32 = 20.0;
/// The corners of the playing track's art.
pub const BAR_ART_RADIUS: u8 = 4;
/// The ends of the seek line.
pub const BAR_SEEK_RADIUS: u8 = 2;
/// Space between the playing track's art and its title.
pub const BAR_ART_GAP: f32 = 12.0;
/// Space between the bar's centre line and the title above it.
pub const BAR_TITLE_GAP: f32 = 1.0;
/// Space between the bar's centre line and the artist line below it.
pub const BAR_ARTIST_GAP: f32 = 2.0;
/// Space between the right group's parts: the spectrum, the badge and the device button.
pub const BAR_RIGHT_GAP: f32 = 14.0;
/// Space either side of the centre: the transport and the seek line.
pub const BAR_CENTRE_GAP: f32 = 24.0;
/// Space between the transport's buttons.
pub const BAR_TRANSPORT_GAP: f32 = 16.0;
/// Space between the seek line and the times either side of it.
pub const BAR_TIME_GAP: f32 = 10.0;
/// Space between the bar's centre line and the badge above it, and the format below it.
pub const BAR_BADGE_LINE_GAP: f32 = 3.0;
/// Space inside a filled badge, around its text.
pub const BAR_BADGE_PADDING: Vec2 = egui::vec2(6.0, 1.0);
/// Space inside the fatal error line, left of its text and between the text and Retry.
pub const FATAL_LINE_PADDING: f32 = 8.0;
/// Space right of Retry in the fatal error line.
pub const FATAL_RETRY_INSET: f32 = 6.0;

// Now Playing.
/// The corners of the cover.
pub const NOW_PLAYING_COVER_RADIUS: u8 = 8;
/// Space between the queue and the pills under it.
pub const NOW_PLAYING_SAVE_STRIP_GAP: f32 = 12.0;
/// Space between the window's edges and the cover column and queue: left and right,
/// above, and below.
pub const NOW_PLAYING_MARGIN: Margin = Margin {
    left: 64,
    right: 64,
    top: 56,
    bottom: 28,
};
/// Space between the cover column and the queue.
pub const NOW_PLAYING_COLUMN_GAP: f32 = 64.0;
/// Space under the cover, before the title.
pub const NOW_PLAYING_COVER_GAP: f32 = 16.0;
/// Space between the title and the artist line.
pub const NOW_PLAYING_TITLE_GAP: f32 = 2.0;
/// Space between the column's sections: text, spectrum, seek, transport and badge.
pub const NOW_PLAYING_SECTION_GAP: f32 = 14.0;
/// Space between the times under the seek line and the transport.
pub const NOW_PLAYING_SEEK_GAP: f32 = 12.0;
/// Space between the format badge and the format.
pub const NOW_PLAYING_BADGE_GAP: f32 = 10.0;
/// Space left of the queue's header text, and right of its notice.
pub const QUEUE_HEADER_INSET: f32 = 12.0;
/// Space between the queue's notice and its header text.
pub const QUEUE_NOTICE_GAP: f32 = 24.0;
/// Space between a notice and its Undo.
pub const NOTICE_UNDO_GAP: f32 = 12.0;

// A playlist's page.
/// Space between a playlist's heading and the note under it.
pub const PLAYLIST_NOTE_GAP: f32 = 4.0;
/// Space under a playlist's heading and notes, before its pills.
pub const PLAYLIST_HEADER_GAP: f32 = 16.0;
/// Space inside a row of the playlists list, left and right of its name.
pub const PLAYLIST_ROW_PADDING: f32 = 12.0;

// The top bar.
/// Space between the bar's groups: the edge, the wordmark, the arrows and the tabs.
pub const TOP_BAR_GROUP_GAP: f32 = 24.0;
/// Space between the Back and Forward arrows.
pub const TOP_BAR_ARROW_SPACING: f32 = 4.0;
/// Space between tabs.
pub const TOP_BAR_TAB_SPACING: f32 = 24.0;
/// Space between the window controls and the gear.
pub const TOP_BAR_CONTROLS_GAP: f32 = 16.0;
/// Space between the gear and the search field.
pub const TOP_BAR_TOOL_SPACING: f32 = 12.0;
/// Space inside the search field, left and right of the text.
pub const SEARCH_FIELD_MARGIN: Margin = Margin::symmetric(12, 0);

// Pill buttons.
/// Space inside a pill, left and right of its text.
pub const PILL_PADDING: f32 = 20.0;

// Track rows: on a playlist's page, the album page and in search results.
/// Space between a row's edges and its first and last columns.
pub const ROW_INSET: f32 = 12.0;
/// Space between a row's columns: title, artist, format and duration.
pub const ROW_COLUMN_GAP: f32 = 12.0;
/// Space between a track row's number and its title.
pub const TRACK_ROW_NUMBER_GAP: f32 = 6.0;
/// Space between a search row's title and the line under it, from the row's middle.
pub const SEARCH_ROW_LINE_GAP: f32 = 1.0;

// Search results.
/// Space between rows of album tiles.
pub const SEARCH_ALBUM_ROW_GAP: f32 = 16.0;
/// Space above and below a section title.
pub const SEARCH_SECTION_ABOVE: f32 = 28.0;
pub const SEARCH_SECTION_BELOW: f32 = 14.0;

// A plugin's panel.
/// Space between a panel's elements on its own page, and in its Settings entry.
pub const PANEL_ELEMENT_SPACING: f32 = 12.0;
pub const PANEL_SETTINGS_ELEMENT_SPACING: f32 = 8.0;

// Art rows, in the queue and in panel track lists.
/// The corners of a row's fill.
pub const ART_ROW_RADIUS: u8 = 6;
/// The corners of the art in a row, and of the veil over it.
pub const ART_ROW_THUMB_RADIUS: u8 = 3;
/// Space inside a row: across, to its art and its time; down, to its art.
pub const ART_ROW_PADDING: Vec2 = egui::vec2(12.0, 7.0);
/// Space between a row's art and its text.
pub const ART_ROW_THUMB_GAP: f32 = 14.0;
/// Space between a row's title and the line under it, from the row's middle.
pub const ART_ROW_LINE_GAP: f32 = 1.0;

/// The frame of a popup, such as the device list.
pub fn popup_frame() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(POPUP_RADIUS))
        .inner_margin(POPUP_MARGIN)
}

pub const CJK_CANDIDATES: [&str; 3] = [
    r"C:\Windows\Fonts\YuGothM.ttc",
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\malgun.ttf",
];

const INTER: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");
const MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

/// Inter SemiBold, for headings and emphasis.
pub fn semibold() -> FontFamily {
    FontFamily::Name("inter-semibold".into())
}

/// Inter Bold, for page and album titles.
pub fn bold() -> FontFamily {
    FontFamily::Name("inter-bold".into())
}

/// The candidates that exist as files, in the given order.
pub fn fallback_font_paths(candidates: &[PathBuf]) -> Vec<PathBuf> {
    candidates.iter().filter(|p| p.is_file()).cloned().collect()
}

/// The bundled families, each followed by the CJK fallbacks that could be read.
pub fn font_definitions(cjk: &[PathBuf]) -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    let families = [
        ("inter", INTER, FontFamily::Proportional),
        ("jetbrains-mono", MONO, FontFamily::Monospace),
        ("inter-semibold", INTER_SEMIBOLD, semibold()),
        ("inter-bold", INTER_BOLD, bold()),
    ];
    for (name, bytes, family) in &families {
        fonts
            .font_data
            .insert((*name).into(), Arc::new(FontData::from_static(bytes)));
        fonts.families.insert(family.clone(), vec![(*name).into()]);
    }
    for (i, path) in cjk.iter().enumerate() {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let name = format!("cjk-fallback-{i}");
        fonts
            .font_data
            .insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
        for (_, _, family) in &families {
            fonts.families.get_mut(family).unwrap().push(name.clone());
        }
    }
    fonts
}

/// WCAG contrast ratio between two opaque colours.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.039_28 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `target`, eased over `secs` from whatever this `id` showed before.
pub fn animated_color(ctx: &Context, id: Id, target: Color32, secs: f32) -> Color32 {
    let ch = |i: usize, v: u8| {
        ctx.animate_value_with_time(id.with(i), f32::from(v), secs)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(ch(0, target.r()), ch(1, target.g()), ch(2, target.b()))
}

/// Install the neutral dark visuals and the fonts.
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.panel_fill = WINDOW;
    v.window_fill = SURFACE;
    v.extreme_bg_color = RAISED;
    v.faint_bg_color = SURFACE;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.selection.bg_fill = SELECTION_GREY;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.hyperlink_color = TEXT;
    v.text_cursor.stroke.color = Color32::WHITE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_2);
    // Buttons and combo boxes: raised grey, lighter on hover, rounded corners.
    let rounded = CornerRadius::same(WIDGET_RADIUS);
    for (w, fill) in [
        (&mut v.widgets.inactive, RAISED),
        (&mut v.widgets.hovered, HOVER),
        (&mut v.widgets.active, HOVER),
        (&mut v.widgets.open, HOVER),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.corner_radius = rounded;
        w.bg_stroke = Stroke::new(1.0, BORDER);
        w.fg_stroke = Stroke::new(1.0, TEXT);
    }
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| s.spacing.button_padding = BUTTON_PADDING);

    let candidates: Vec<PathBuf> = CJK_CANDIDATES.iter().map(PathBuf::from).collect();
    ctx.set_fonts(font_definitions(&fallback_font_paths(&candidates)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
    #[test]
    fn fallback_fonts_skip_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let present = dir.path().join("a.ttf");
        std::fs::write(&present, b"x").unwrap();
        let missing = dir.path().join("b.ttf");
        assert_eq!(
            fallback_font_paths(&[missing, present.clone()]),
            vec![present]
        );
    }
    #[test]
    fn visuals_use_the_neutral_tokens() {
        let ctx = egui::Context::default();
        apply(&ctx);
        let v = ctx.global_style().visuals.clone();
        assert_eq!(v.panel_fill, WINDOW);
        assert_eq!(v.override_text_color, Some(TEXT));
    }

    #[test]
    fn inter_and_mono_are_first_in_their_families() {
        let defs = font_definitions(&[]);
        assert_eq!(defs.families[&FontFamily::Proportional][0], "inter");
        assert_eq!(defs.families[&FontFamily::Monospace][0], "jetbrains-mono");
        assert_eq!(defs.families[&semibold()][0], "inter-semibold");
        assert_eq!(defs.families[&bold()][0], "inter-bold");
    }

    /// The views and the shell, read from disk so a new view is guarded without
    /// being listed.
    fn ui_sources() -> Vec<(String, String)> {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![src.join("app.rs")];
        for entry in std::fs::read_dir(src.join("views")).expect("views folder") {
            let path = entry.expect("view file").path();
            if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
        files
            .into_iter()
            .map(|path| {
                let source = std::fs::read_to_string(&path).expect("view source");
                let name = path.strip_prefix(&src).expect("under src");
                (name.display().to_string(), source)
            })
            .collect()
    }

    /// Calls `visit` with the tokens of `source` and of every bracketed group in it,
    /// each group once, with whether each token sits in a `const` item. Comments are
    /// gone and a string or char is one literal, so neither is read as code, and a
    /// call reads the same however it is spaced or wrapped.
    fn each_sequence(source: &str, mut visit: impl FnMut(&[TokenTree], &[bool])) {
        let stream: TokenStream = source.parse().expect("the source tokenizes");
        walk(stream, false, &mut visit);
    }

    fn walk(stream: TokenStream, in_const: bool, visit: &mut impl FnMut(&[TokenTree], &[bool])) {
        let seq: Vec<TokenTree> = stream.into_iter().collect();
        let mut statement_const = in_const;
        let consts: Vec<bool> = seq
            .iter()
            .enumerate()
            .map(|(i, t)| {
                if const_item(&seq, i).is_some() {
                    statement_const = true;
                }
                let this = statement_const;
                if is_punct(t, ';') {
                    statement_const = in_const;
                }
                this
            })
            .collect();
        visit(&seq, &consts);
        for (t, &in_const) in seq.iter().zip(&consts) {
            if let TokenTree::Group(g) = t {
                walk(g.stream(), in_const, visit);
            }
        }
    }

    /// The name of the const item that starts at token `i`: `const NAME: ..`.
    /// `const fn`, `*const T` and a `<const N: usize>` generic parameter are not
    /// named values.
    fn const_item(seq: &[TokenTree], i: usize) -> Option<String> {
        let generic = i
            .checked_sub(1)
            .is_some_and(|p| is_punct(&seq[p], '<') || is_punct(&seq[p], ','));
        match seq.get(i..i + 3)? {
            [kw, TokenTree::Ident(name), colon]
                if is_ident(kw, "const") && !generic && is_punct(colon, ':') =>
            {
                Some(name.to_string())
            }
            _ => None,
        }
    }

    fn is_ident(t: &TokenTree, name: &str) -> bool {
        matches!(t, TokenTree::Ident(i) if i == name)
    }

    fn is_punct(t: &TokenTree, c: char) -> bool {
        matches!(t, TokenTree::Punct(p) if p.as_char() == c)
    }

    /// Where a token starts, as (line, column), the line counted from one.
    fn position(t: &TokenTree) -> (usize, usize) {
        let start = t.span().start();
        (start.line, start.column)
    }

    /// The name after `ty::` when the tokens at `i` are that path.
    fn path_after(seq: &[TokenTree], i: usize, ty: &str) -> Option<String> {
        match seq.get(i..i + 4)? {
            [head, a, b, TokenTree::Ident(name)]
                if is_ident(head, ty) && is_punct(a, ':') && is_punct(b, ':') =>
            {
                Some(name.to_string())
            }
            _ => None,
        }
    }

    /// The tokens inside `t` when it is a group with `delimiter`.
    fn group(t: Option<&TokenTree>, delimiter: Delimiter) -> Option<Vec<TokenTree>> {
        match t? {
            TokenTree::Group(g) if g.delimiter() == delimiter => {
                Some(g.stream().into_iter().collect())
            }
            _ => None,
        }
    }

    /// A call's arguments or a struct's fields: `tokens` split at their commas.
    fn split_commas(tokens: &[TokenTree]) -> Vec<&[TokenTree]> {
        tokens.split(|t| is_punct(t, ',')).collect()
    }

    /// Findings in source order, as `line N: what`.
    fn report(mut found: Vec<((usize, usize), String)>) -> Vec<String> {
        found.sort();
        found
            .into_iter()
            .map(|((line, _), what)| format!("line {line}: {what}"))
            .collect()
    }

    /// Where `source` builds a colour from raw values or names one of egui's fixed
    /// colours. `TRANSPARENT` (no fill) and `PLACEHOLDER` (the galley's own colour)
    /// are not colours of the design, so they stay allowed.
    fn raw_colours(source: &str) -> Vec<String> {
        let mut found = Vec::new();
        each_sequence(source, |seq, _| {
            for (i, t) in seq.iter().enumerate() {
                for ty in ["Color32", "Rgba", "Hsva", "Hsla"] {
                    if let Some(name) = path_after(seq, i, ty)
                        && !["TRANSPARENT", "PLACEHOLDER"].contains(&name.as_str())
                    {
                        found.push((position(t), format!("{ty}::{name}")));
                    }
                }
                if is_ident(t, "hex_color") && seq.get(i + 1).is_some_and(|b| is_punct(b, '!')) {
                    found.push((position(t), "hex_color!".to_string()));
                }
            }
        });
        report(found)
    }

    #[test]
    fn the_colour_guard_finds_raw_colours_and_allows_the_rest() {
        let source = "let a = Color32::from_rgb(1, 2, 3);\n\
                      let b = egui::Color32::WHITE;\n\
                      let e = egui::hex_color!(\"#123456\");\n\
                      let c = Color32::TRANSPARENT; // Color32::BLACK in a comment\n\
                      let d: Color32 = theme::TEXT;\n\
                      painter.galley(pos, g, Color32::PLACEHOLDER);";
        assert_eq!(
            raw_colours(source),
            [
                "line 1: Color32::from_rgb",
                "line 2: Color32::WHITE",
                "line 3: hex_color!",
            ]
        );
    }

    #[test]
    fn the_colour_guard_skips_strings_and_comments_and_reads_spaced_paths() {
        let source = "let s = \"Color32::RED\"; /* Color32::BLUE */\n\
                      let r = r\"\\\"; // Color32::GREEN\n\
                      if c == '\"' { x } // Color32::RED\n\
                      let a = Color32 :: WHITE;\n\
                      let b = egui::Color32::\n    from_gray(9);";
        assert_eq!(
            raw_colours(source),
            ["line 4: Color32::WHITE", "line 5: Color32::from_gray"]
        );
    }

    #[test]
    fn the_guard_reads_the_shell_and_every_view() {
        let names: Vec<String> = ui_sources()
            .into_iter()
            .map(|(n, _)| n.replace('\\', "/"))
            .collect();
        for file in ["app.rs", "views/mod.rs", "views/bar.rs"] {
            assert!(names.iter().any(|n| n == file), "{file} missing");
        }
    }

    #[test]
    fn views_and_the_shell_take_every_colour_from_the_theme() {
        for (file, source) in ui_sources() {
            let raw = raw_colours(&source);
            assert!(
                raw.is_empty(),
                "{file} builds colours itself; name them in the theme: {raw:?}"
            );
        }
    }

    /// Whether `tokens` hold a number other than zero that is not a factor after `/`
    /// or `*`, looking into brackets. A geometry site inside is skipped: its numbers
    /// are reported there, once.
    fn holds_size(tokens: &[TokenTree]) -> bool {
        let mut i = 0;
        while i < tokens.len() {
            if let Some(site) = geometry_site(tokens, i) {
                i = site.end;
                continue;
            }
            let factor = i > 0 && (is_punct(&tokens[i - 1], '/') || is_punct(&tokens[i - 1], '*'));
            match &tokens[i] {
                TokenTree::Literal(l) if !factor && is_size(&l.to_string()) => return true,
                TokenTree::Group(g) if holds_size(&g.stream().into_iter().collect::<Vec<_>>()) => {
                    return true;
                }
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Whether a literal is a number other than zero. A type suffix (`0_f32`) is not
    /// part of the value, and `0x00` is zero while `0x08` is not.
    fn is_size(literal: &str) -> bool {
        const INT: [&str; 10] = [
            "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize",
        ];
        if !literal.starts_with(|c: char| c.is_ascii_digit()) {
            return false;
        }
        let (digits, suffixes): (&str, &[&str]) = match literal.get(..2) {
            Some("0x" | "0o" | "0b") => (&literal[2..], &INT),
            _ => (literal, &[INT.as_slice(), &["f32", "f64"]].concat()),
        };
        let value = suffixes
            .iter()
            .find_map(|suffix| digits.strip_suffix(suffix))
            .unwrap_or(digits);
        !value.chars().all(|c| "0_.".contains(c))
    }

    /// Whether `tokens` open with a number.
    /// Zero is a number here: a font has no size of nothing. A minus sign or a
    /// bracket around the number does not hide it.
    fn starts_with_size(tokens: &[TokenTree]) -> bool {
        let tokens = match tokens.first() {
            Some(t) if is_punct(t, '-') => &tokens[1..],
            _ => tokens,
        };
        match tokens {
            [TokenTree::Group(g)] if g.delimiter() == Delimiter::Parenthesis => {
                starts_with_size(&g.stream().into_iter().collect::<Vec<_>>())
            }
            [TokenTree::Literal(l), ..] => l.to_string().starts_with(|c: char| c.is_ascii_digit()),
            _ => false,
        }
    }

    /// Where `source` gives a font a number for its size instead of a type scale
    /// token, in a constructor, `.size(..)` or a `FontId { size, .. }` literal. A size
    /// worked out from a layout (`rect.width() * 0.28`) is not a
    /// number, and `.size()` with no argument is a galley's size, so both stay
    /// allowed.
    fn raw_font_sizes(source: &str) -> Vec<String> {
        let mut found = Vec::new();
        each_sequence(source, |seq, _| {
            for (i, t) in seq.iter().enumerate() {
                let constructor = path_after(seq, i, "FontId")
                    .filter(|c| ["proportional", "monospace", "new"].contains(&c.as_str()))
                    .and_then(|c| {
                        Some((
                            format!("FontId::{c}("),
                            group(seq.get(i + 4), Delimiter::Parenthesis)?,
                        ))
                    });
                let method = (is_punct(t, '.')
                    && seq.get(i + 1).is_some_and(|m| is_ident(m, "size")))
                .then(|| group(seq.get(i + 2), Delimiter::Parenthesis))
                .flatten()
                .map(|args| (".size(".to_string(), args));
                if let Some((call, args)) = constructor.or(method)
                    && starts_with_size(&args)
                {
                    found.push((position(t), call));
                }
                // A `FontId { size: .., family }` literal names its size in a field.
                if is_ident(t, "FontId")
                    && let Some(fields) = group(seq.get(i + 1), Delimiter::Brace)
                    && split_commas(&fields).into_iter().any(|field| {
                        matches!(field, [name, colon, value @ ..]
                            if is_ident(name, "size") && is_punct(colon, ':') && starts_with_size(value))
                    })
                {
                    found.push((position(t), "FontId { size".to_string()));
                }
            }
        });
        report(found)
    }

    #[test]
    fn the_font_size_guard_finds_numeric_sizes_and_allows_the_rest() {
        let source = "let a = FontId::proportional(12.0);\n\
                      let b = egui::FontId::monospace(11.0);\n\
                      let c = FontId::new(14.0, semibold());\n\
                      ui.label(RichText::new(t).size(22.0));\n\
                      let d = FontId::new(\n    52.0,\n    bold(),\n);\n\
                      let e = FontId::proportional(ROW_SECONDARY); // FontId::new(9.0, x)\n\
                      let f = FontId::new(rect.width() * 0.28, bold());\n\
                      let h = galley.size().y + RichText::new(t).size(PAGE_TITLE);\n\
                      let i = FontId { size: 13.0, family: semibold() };\n\
                      let j = FontId { size: BAR_TITLE_SIZE, family };";
        assert_eq!(
            raw_font_sizes(source),
            [
                "line 1: FontId::proportional(",
                "line 2: FontId::monospace(",
                "line 3: FontId::new(",
                "line 4: .size(",
                "line 5: FontId::new(",
                "line 12: FontId { size",
            ]
        );
    }

    #[test]
    fn the_font_size_guard_reads_literals_however_they_are_written() {
        let source = "let s = \"FontId::new(9.0, x)\"; /* .size(8.0) */\n\
                      let a = FontId{size:13.0,family};\n\
                      let b = FontId { family: { f }, size: 13.0 };\n\
                      let c = egui::FontId::\n    proportional(12.0);\n\
                      ui.label(RichText::new(t).size (22.0));\n\
                      let r = img.size(vec2(16.0, 16.0));\n\
                      t.size((22.0)); FontId::new(-12.0, x);\n\
                      FontId::new(0.0, x);";
        assert_eq!(
            raw_font_sizes(source),
            [
                "line 2: FontId { size",
                "line 3: FontId { size",
                "line 4: FontId::proportional(",
                "line 6: .size(",
                "line 8: .size(",
                "line 8: FontId::new(",
                "line 9: FontId::new(",
            ]
        );
    }

    #[test]
    fn views_and_the_shell_take_every_font_size_from_the_type_scale() {
        for (file, source) in ui_sources() {
            let raw = raw_font_sizes(&source);
            assert!(
                raw.is_empty(),
                "{file} sizes fonts itself; name the sizes in the type scale: {raw:?}"
            );
        }
    }

    #[test]
    fn contrast_matches_wcag() {
        assert!((contrast(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 0.01);
        assert!(contrast(TEXT_3, WINDOW) >= 4.5);
        assert!(contrast(TEXT_2, BAR) >= 4.5);
    }

    /// Where `source` writes a corner radius, a spacing step, a margin or a shadow as a
    /// raw number, including the radius given to `rect_filled`, `rect_stroke`,
    /// `circle_filled`, `circle_stroke`, `shadow` or `paint_art_rounded`, and a
    /// popup's `gap`. Zero (no space, square corners) and a factor after `/` or `*` (half
    /// a height) are not sizes of the design, so they stay allowed, as does the value
    /// of a named constant.
    ///
    /// A radius or spacing given as a bare constant declared in the same file is
    /// reported too: a design value belongs in the theme. A constant worked into a
    /// sum or a product (`PILL_HEIGHT / 2.0`, `LABEL_W + gap`) is a widget internal
    /// and stays allowed.
    ///
    /// `file` is the source's path under `src`, either slash.
    fn raw_geometry(file: &str, source: &str) -> Vec<String> {
        let file = file.replace('\\', "/");
        let declared: Vec<String> = declared_consts(source)
            .into_iter()
            .filter(|name| !ICON_CORNER_RADII.contains(&(file.as_str(), name.as_str())))
            .collect();
        let mut found = Vec::new();
        each_sequence(source, |seq, consts| {
            for (i, t) in seq.iter().enumerate() {
                let Some(site) = geometry_site(seq, i).filter(|_| !consts[i]) else {
                    continue;
                };
                if holds_size(&site.value) {
                    found.push((position(t), site.label));
                } else if site.kind == SiteKind::Corner && casts_to_u8(&site.value) {
                    found.push((
                        position(t),
                        format!("{} casts the radius with as u8", site.label),
                    ));
                } else if site.kind != SiteKind::Circle
                    && let Some(name) = bare_const(&site.value, &declared)
                {
                    found.push((
                        position(t),
                        format!("{} names {name} from this file", site.label),
                    ));
                }
            }
        });
        report(found)
    }

    /// Corner radii of icon drawing and spectrum maths: widget internals, so their
    /// views keep them, by file and name. A circle's radius is a part's size and stays
    /// in its view too.
    const ICON_CORNER_RADII: [(&str, &str); 3] = [
        ("views/spectrum.rs", "MINI_BAR_RADIUS"),
        ("views/bar.rs", "DAC_ICON_RADIUS"),
        ("views/window_controls.rs", "GLYPH_RADIUS"),
    ];

    /// The theme's public constants: its tokens.
    fn theme_tokens() -> Vec<String> {
        let mut names = Vec::new();
        each_sequence(include_str!("theme.rs"), |seq, _| {
            names.extend((1..seq.len()).filter_map(|i| {
                is_ident(&seq[i - 1], "pub")
                    .then(|| const_item(seq, i))
                    .flatten()
            }));
        });
        names
    }

    /// Where `source` binds a `let` or a `const` to one of `tokens` and nothing
    /// else, bare or through a `theme` path: a second name for a theme token.
    fn renamed_tokens(source: &str, tokens: &[String]) -> Vec<String> {
        let mut found = Vec::new();
        each_sequence(source, |seq, _| {
            for (i, t) in seq.iter().enumerate() {
                let name = match const_item(seq, i) {
                    Some(name) => name,
                    None if is_ident(t, "let") => {
                        let skip = usize::from(seq.get(i + 1).is_some_and(|m| is_ident(m, "mut")));
                        match seq.get(i + 1 + skip) {
                            Some(TokenTree::Ident(name)) => name.to_string(),
                            _ => continue,
                        }
                    }
                    None => continue,
                };
                let rest = &seq[i..];
                let Some(eq) = rest.iter().position(|t| {
                    matches!(t, TokenTree::Punct(p) if p.as_char() == '=' && p.spacing() == Spacing::Alone)
                }) else {
                    continue;
                };
                let end = rest
                    .iter()
                    .position(|t| is_punct(t, ';'))
                    .unwrap_or(rest.len());
                if eq > end {
                    continue;
                }
                if let Some(token) = token_value(&rest[eq + 1..end], tokens) {
                    found.push((position(t), format!("{name} renames {token}")));
                }
            }
        });
        report(found)
    }

    /// The token `value` is when it is one of `tokens` alone: `GAP`, `theme::GAP` or
    /// `crate::theme::GAP`.
    fn token_value(value: &[TokenTree], tokens: &[String]) -> Option<String> {
        let (TokenTree::Ident(last), path) = value.split_last()? else {
            return None;
        };
        let name = last.to_string();
        let through_theme = path.is_empty()
            || (path.len() >= 3
                && is_ident(&path[path.len() - 3], "theme")
                && path[path.len() - 2..].iter().all(|t| is_punct(t, ':'))
                && path
                    .iter()
                    .all(|t| matches!(t, TokenTree::Ident(_) | TokenTree::Punct(_))));
        (through_theme && tokens.contains(&name)).then_some(name)
    }

    /// Whether `tokens` hold `as u8`, looking into brackets. A geometry site inside is
    /// skipped: it is reported there, once.
    fn casts_to_u8(tokens: &[TokenTree]) -> bool {
        let mut i = 0;
        while i < tokens.len() {
            if let Some(site) = geometry_site(tokens, i) {
                i = site.end;
                continue;
            }
            match &tokens[i] {
                t if is_ident(t, "as") && tokens.get(i + 1).is_some_and(|u| is_ident(u, "u8")) => {
                    return true;
                }
                TokenTree::Group(g) if casts_to_u8(&g.stream().into_iter().collect::<Vec<_>>()) => {
                    return true;
                }
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// The names of the `const` items `source` declares, at any depth.
    fn declared_consts(source: &str) -> Vec<String> {
        let mut names = Vec::new();
        each_sequence(source, |seq, _| {
            names.extend((0..seq.len()).filter_map(|i| const_item(seq, i)));
        });
        names
    }

    /// The first of `declared` that `tokens` name on its own, not through a path
    /// (`theme::GAP`) and not as an operand of `+`, `-`, `*` or `/`, looking into
    /// brackets. A geometry site inside is skipped: it is reported there, once.
    fn bare_const(tokens: &[TokenTree], declared: &[String]) -> Option<String> {
        let arithmetic = |t: Option<&TokenTree>| {
            t.is_some_and(|t| ['+', '-', '*', '/'].iter().any(|&c| is_punct(t, c)))
        };
        let mut i = 0;
        while i < tokens.len() {
            if let Some(site) = geometry_site(tokens, i) {
                i = site.end;
                continue;
            }
            match &tokens[i] {
                TokenTree::Ident(name)
                    if declared.iter().any(|d| name == d)
                        && !(i > 0 && is_punct(&tokens[i - 1], ':'))
                        && !arithmetic(i.checked_sub(1).and_then(|p| tokens.get(p)))
                        && !arithmetic(tokens.get(i + 1)) =>
                {
                    return Some(name.to_string());
                }
                TokenTree::Group(g) => {
                    if let Some(name) =
                        bare_const(&g.stream().into_iter().collect::<Vec<_>>(), declared)
                    {
                        return Some(name);
                    }
                }
                _ => {}
            }
            i += 1;
        }
        None
    }

    /// A place that sets geometry: what to call it, the token after it, and the
    /// tokens that give the size.
    struct GeometrySite {
        label: String,
        end: usize,
        value: Vec<TokenTree>,
        kind: SiteKind,
    }

    /// What a geometry site sets.
    #[derive(Clone, Copy, PartialEq)]
    enum SiteKind {
        /// A corner radius, a `u8` in egui.
        Corner,
        /// A painted circle's radius, an `f32`.
        Circle,
        /// A spacing step, a margin or a shadow.
        Other,
    }

    /// The geometry site that starts at token `i` of `seq`, if any. A definition
    /// (`fn shadow(..)`, `struct Margin {..}`, a body after `-> Margin`) is not one.
    fn geometry_site(seq: &[TokenTree], i: usize) -> Option<GeometrySite> {
        let site = |label: String, end: usize, value: Vec<TokenTree>, kind: SiteKind| {
            Some(GeometrySite {
                label,
                end,
                value,
                kind,
            })
        };
        let paren = |j: usize| group(seq.get(j), Delimiter::Parenthesis);
        for (ty, constructor) in [
            ("CornerRadius", "same"),
            ("Margin", "same"),
            ("Margin", "symmetric"),
        ] {
            if path_after(seq, i, ty).as_deref() == Some(constructor)
                && let Some(args) = paren(i + 4)
            {
                let kind = if ty == "CornerRadius" {
                    SiteKind::Corner
                } else {
                    SiteKind::Other
                };
                return site(format!("{ty}::{constructor}("), i + 5, args, kind);
            }
        }
        if is_punct(&seq[i], '.')
            && let Some(TokenTree::Ident(method)) = seq.get(i + 1)
            && ["spacing", "gap"].contains(&method.to_string().as_str())
            && let Some(args) = paren(i + 2)
        {
            return site(format!(".{method}("), i + 3, args, SiteKind::Other);
        }
        let TokenTree::Ident(name) = &seq[i] else {
            return None;
        };
        let name = name.to_string();
        // Step back over a path (`egui::Margin`) to what comes before it.
        let mut before = i.checked_sub(1);
        while let Some(p) = before
            && p >= 2
            && is_punct(&seq[p], ':')
            && is_punct(&seq[p - 1], ':')
            && matches!(seq[p - 2], TokenTree::Ident(_))
        {
            before = (p - 2).checked_sub(1);
        }
        let defined = before.is_some_and(|p| {
            ["fn", "struct", "enum", "impl", "for"]
                .iter()
                .any(|k| is_ident(&seq[p], k))
                || (p > 0 && is_punct(&seq[p - 1], '-') && is_punct(&seq[p], '>'))
        });
        if defined {
            return None;
        }
        if ["CornerRadius", "Margin", "Shadow"].contains(&name.as_str())
            && let Some(fields) = group(seq.get(i + 1), Delimiter::Brace)
        {
            let kind = if name == "CornerRadius" {
                SiteKind::Corner
            } else {
                SiteKind::Other
            };
            return site(format!("{name} {{"), i + 2, fields, kind);
        }
        if name == "item_spacing" {
            return item_spacing_statement(seq, i);
        }
        // Only the corner radius among a painter call's arguments is guarded; the
        // rest are rects, art and colours. A call whose name ends in a guarded one
        // (`drop_shadow`, `button_corner_radius`) is guarded the same way.
        let (radius_arg, kind) = [
            ("rect_filled", Some(1), SiteKind::Corner),
            ("rect_stroke", Some(1), SiteKind::Corner),
            ("circle_filled", Some(1), SiteKind::Circle),
            ("circle_stroke", Some(1), SiteKind::Circle),
            ("shadow", Some(2), SiteKind::Corner),
            ("paint_art_rounded", Some(4), SiteKind::Corner),
            ("corner_radius", None, SiteKind::Corner),
            ("add_space", None, SiteKind::Other),
            ("inner_margin", None, SiteKind::Other),
            ("outer_margin", None, SiteKind::Other),
        ]
        .into_iter()
        .find(|(guarded, _, _)| name.ends_with(guarded))
        .map(|(_, arg, kind)| (arg, kind))?;
        let args = paren(i + 1)?;
        let value = match radius_arg {
            Some(n) => split_commas(&args)
                .get(n)
                .map_or(Vec::new(), |a| a.to_vec()),
            None => args,
        };
        site(format!("{name}("), i + 2, value, kind)
    }

    /// `item_spacing` at `i`, set or read: the site runs to the end of the
    /// statement, match arm or field, or of the closure or call it sits in.
    fn item_spacing_statement(seq: &[TokenTree], i: usize) -> Option<GeometrySite> {
        let end = seq[i + 1..]
            .iter()
            .position(|t| is_punct(t, ';') || is_punct(t, ','))
            .map_or(seq.len(), |n| i + 1 + n);
        Some(GeometrySite {
            label: "item_spacing".to_string(),
            end,
            value: seq[i + 1..end].to_vec(),
            kind: SiteKind::Other,
        })
    }

    #[test]
    fn the_geometry_guard_finds_raw_sizes_and_allows_the_rest() {
        let source = "p.rect_filled(r, CornerRadius::same(4), HOVER);\n\
                      ui.add_space(16.0); // add_space(theme::GAP) in a comment\n\
                      ui.spacing_mut().item_spacing.y = 10.0;\n\
                      let m = Margin {\n    left: 32,\n    right: GUTTER,\n};\n\
                      frame.inner_margin(Margin::symmetric(12, 0)).corner_radius(ROW_RADIUS);\n\
                      let s = Shadow { offset: [0, 4], blur: 8, spread: 0, color };\n\
                      ui.add_space(SECTION_GAP);\n\
                      ui.spacing_mut().item_spacing.y = 0.0;\n\
                      let r = CornerRadius::same((PILL_HEIGHT / 2.0) as u8);\n\
                      ui.add_space(LABEL_W + ui.spacing().item_spacing.x);\n\
                      let z = CornerRadius::ZERO; let m = Margin::same(PAD);\n\
                      frame.corner_radius(6);\n\
                      const CARD_MARGIN: Margin = Margin::symmetric(24, 22);\n\
                      pub(crate) const SEARCH: egui::Margin = egui::Margin::same(12);\n\
                      ui.spacing_mut().item_spacing.y =\n    10.0;\n\
                      frame.inner_margin(12).outer_margin(GAP);\n\
                      Grid::new(\"caps\").spacing(vec2(18.0, 8.0)).show(ui, |ui| {});\n\
                      p.rect_filled(rect, 4.0, HOVER); p.rect_filled(rect, 0.0, HOVER);\n\
                      p.rect_stroke(r, ROW_RADIUS, Stroke::new(1.0, BORDER), inside);\n\
                      ui.label(\"https://x\"); ui.add_space(9.0);\n\
                      shadow(p, rect, 6.0); paint_art_rounded(p, r, &s, t, 4.0);\n\
                      ui.horizontal(|ui| ui.spacing_mut().item_spacing.x = 4.0);\n\
                      ui.add_space(GAP);\n\
                      if c == '\"' { x } // Color32::RED, add_space(8.0)\n\
                      ui.label(\"a\\\\\"); // add_space(8.0)\n\
                      CornerRadius::same(0x08); ui.add_space(0_f32);\n\
                      popup.gap(8.0); p.circle_filled(c, 6.0, TEXT); p.circle_stroke(c, R, s);";
        assert_eq!(
            raw_geometry("views/test.rs", source),
            [
                "line 1: CornerRadius::same(",
                "line 2: add_space(",
                "line 3: item_spacing",
                "line 4: Margin {",
                "line 8: Margin::symmetric(",
                "line 9: Shadow {",
                "line 12: CornerRadius::same( casts the radius with as u8",
                "line 15: corner_radius(",
                "line 18: item_spacing",
                "line 20: inner_margin(",
                "line 21: .spacing(",
                "line 22: rect_filled(",
                "line 24: add_space(",
                "line 25: shadow(",
                "line 25: paint_art_rounded(",
                "line 26: item_spacing",
                "line 30: CornerRadius::same(",
                "line 31: .gap(",
                "line 31: circle_filled(",
            ]
        );
    }

    #[test]
    fn the_geometry_guard_finds_a_corner_radius_cast_to_u8() {
        let source = "frame.corner_radius(CornerRadius::same((H / 2.0) as u8));\n\
                      p.rect_filled(r, (H / 2.0) as u8, fill);\n\
                      shadow(p, r, R as u8); paint_art_rounded(p, r, &s, t, R as u8);\n\
                      p.rect_filled(r, H / 2.0, fill); frame.corner_radius(H / 2.0);\n\
                      frame.inner_margin(Margin::same(W as i8)); let n = w as u8;";
        assert_eq!(
            raw_geometry("views/test.rs", source),
            [
                "line 1: CornerRadius::same( casts the radius with as u8",
                "line 2: rect_filled( casts the radius with as u8",
                "line 3: shadow( casts the radius with as u8",
                "line 3: paint_art_rounded( casts the radius with as u8",
            ]
        );
    }

    #[test]
    fn the_geometry_guard_reads_tokens_not_text() {
        let source = "ui.add_space(8.0 + ui.spacing().item_spacing.x);\n\
                      match k { A => ui.spacing_mut().item_spacing.x = GAP, B => w = 8.0, }\n\
                      CornerRadius::same(0x00); let s = \"Margin::same(4)\"; /* add_space(8.0) */\n\
                      ui.add_space (8.0);\n\
                      let m = egui::Margin::\n    symmetric(12, 0);\n\
                      if ui.spacing().item_spacing.x == 4.0 {}\n\
                      const fn pad() -> Margin { Margin::same(4) }";
        assert_eq!(
            raw_geometry("views/test.rs", source),
            [
                "line 1: add_space(",
                "line 4: add_space(",
                "line 5: Margin::symmetric(",
                "line 7: item_spacing",
                "line 8: Margin::same(",
            ]
        );
    }

    #[test]
    fn the_geometry_guard_keeps_what_the_line_scan_caught() {
        let source = "match k { A => Margin { left: 4, ..m }, B => shadow(p, r, 6.0) }\n\
                      fn f<const N: usize>() {} fn g() { ui.add_space(8.0); }\n\
                      s.item_spacing.x += 4.0; s.item_spacing.y=-4.0;\n\
                      let sp = Spacing { item_spacing: vec2(8.0, 4.0), ..sp };\n\
                      ui.spacing_mut().item_spacing.x = f32::from(Margin::same(6).left);\n\
                      if a > shadow(p, r, 6.0) {}\n\
                      fn raw() -> *const u8 { p } fn v(ui: &mut Ui) { ui.add_space(8.0); }\n\
                      const unsafe fn a() {} fn v2(ui: &mut Ui) { ui.add_space(8.0); }\n\
                      ui.spacing_mut().item_spacing[0] = 4.0;\n\
                      fn pad() -> egui::Margin { let w = 16.0; Margin::same(PAD) }\n\
                      impl From<X> for egui::Margin { fn from(x: X) -> Self { if w > 2 {} m } }\n\
                      drop_shadow(p, r, 6.0); button_corner_radius(4);\n\
                      let sp = ui.spacing().item_spacing + vec2(4.0, 0.0);";
        assert_eq!(
            raw_geometry("views/test.rs", source),
            [
                "line 1: Margin {",
                "line 1: shadow(",
                "line 2: add_space(",
                "line 3: item_spacing",
                "line 3: item_spacing",
                "line 4: item_spacing",
                "line 5: Margin::same(",
                "line 6: shadow(",
                "line 7: add_space(",
                "line 8: add_space(",
                "line 9: item_spacing",
                "line 12: drop_shadow(",
                "line 12: button_corner_radius(",
                "line 13: item_spacing",
            ]
        );
    }

    #[test]
    fn the_geometry_guard_finds_a_view_const_given_as_a_radius_or_spacing() {
        let source = "const CARD_RADIUS: u8 = 10;\n\
                      const CARD_GAP: f32 = 22.0;\n\
                      const PILL_HEIGHT: f32 = 36.0;\n\
                      const LABEL_W: f32 = 120.0;\n\
                      const CELL: Vec2 = vec2(18.0, 8.0);\n\
                      fn v(ui: &mut Ui) {\n\
                      frame.corner_radius(CornerRadius::same(CARD_RADIUS));\n\
                      ui.add_space(CARD_GAP);\n\
                      p.rect_filled(r, PILL_HEIGHT / 2.0, HOVER);\n\
                      ui.add_space(LABEL_W + ui.spacing().item_spacing.x);\n\
                      Grid::new(\"g\").spacing(CELL);\n\
                      ui.spacing_mut().item_spacing = vec2(CARD_GAP, 0.0);\n\
                      ui.add_space(theme::CARD_GAP); ui.add_space(OTHER_GAP);\n\
                      const KNOB_RADIUS: f32 = 6.0; const GLYPH_RADIUS: u8 = 1;\n\
                      p.circle_filled(c, KNOB_RADIUS, TEXT); p.circle_stroke(c, KNOB_RADIUS, s);\n\
                      p.rect_stroke(r, GLYPH_RADIUS, s, inside);\n\
                      }";
        assert_eq!(
            raw_geometry("views/test.rs", source),
            [
                "line 7: CornerRadius::same( names CARD_RADIUS from this file",
                "line 8: add_space( names CARD_GAP from this file",
                "line 11: .spacing( names CELL from this file",
                "line 12: item_spacing names CARD_GAP from this file",
                "line 16: rect_stroke( names GLYPH_RADIUS from this file",
            ]
        );
    }

    #[test]
    fn an_icon_corner_radius_is_allowed_only_in_its_own_view() {
        let source = "const GLYPH_RADIUS: u8 = 1;\n\
                      fn v() { p.rect_stroke(r, GLYPH_RADIUS, s, inside); }";
        assert!(raw_geometry("views/window_controls.rs", source).is_empty());
        assert!(raw_geometry("views\\window_controls.rs", source).is_empty());
        assert_eq!(
            raw_geometry("views/bar.rs", source),
            ["line 2: rect_stroke( names GLYPH_RADIUS from this file"]
        );
    }

    #[test]
    fn views_and_the_shell_take_every_radius_spacing_and_shadow_from_a_name() {
        let found: Vec<String> = ui_sources()
            .into_iter()
            .filter_map(|(file, source)| {
                let raw = raw_geometry(&file, &source);
                (!raw.is_empty()).then(|| format!("{file}: {raw:?}"))
            })
            .collect();
        assert!(
            found.is_empty(),
            "a corner radius, spacing step, margin or shadow is a design value: name it \
             in the theme, not as a number or a view constant. A view keeps only its \
             widget internals.\n{}",
            found.join("\n")
        );
    }

    /// Where `source` writes a layout offset as a bare number: a number given to a
    /// point, a size, a rect's shrink, expand or move, a stroke's width, a widget's
    /// width or height, or a closure the file defines (a glyph's `at(x, y)`).
    /// A test module's numbers are its fixtures, not layout, so it is left out.
    fn raw_offsets(source: &str) -> Vec<String> {
        let code = outside_tests(source);
        let closures = local_closures(code.clone());
        let mut found = Vec::new();
        walk(code, false, &mut |seq: &[TokenTree], consts: &[bool]| {
            for (i, t) in seq.iter().enumerate() {
                if consts[i] {
                    continue;
                }
                if let Some(args) = closure_call(seq, i, &closures)
                    && split_commas(&args).iter().any(|arg| is_bare_number(arg))
                {
                    found.push((position(t), format!("{t}(")));
                }
                if let Some((label, args, guarded)) = offset_call(seq, i)
                    && split_commas(&args)
                        .iter()
                        .enumerate()
                        .any(|(n, arg)| guarded.is_none_or(|g| g == n) && is_bare_number(arg))
                {
                    found.push((position(t), label));
                }
                if let Some(label) = offset_operand(seq, i) {
                    found.push((position(t), label));
                }
            }
        });
        report(found)
    }

    /// The names `code` binds to a closure: `let at = |x, y| ..`, `let f = move || ..`.
    fn local_closures(code: TokenStream) -> Vec<String> {
        let mut names = Vec::new();
        walk(code, false, &mut |seq: &[TokenTree], _: &[bool]| {
            for i in 0..seq.len() {
                let Some([TokenTree::Ident(name), eq, rest @ ..]) = seq.get(i + 1..i + 5) else {
                    continue;
                };
                let opens = |t: &TokenTree| is_punct(t, '|');
                let closure = match rest {
                    [m, bar] if is_ident(m, "move") => opens(bar),
                    [bar, _] => opens(bar),
                    _ => false,
                };
                if is_ident(&seq[i], "let") && is_punct(eq, '=') && closure {
                    names.push(name.to_string());
                }
            }
        });
        names
    }

    /// The arguments when token `i` calls one of `closures`: a name, not a method or
    /// a path's tail, followed by its arguments.
    fn closure_call(seq: &[TokenTree], i: usize, closures: &[String]) -> Option<Vec<TokenTree>> {
        let TokenTree::Ident(name) = &seq[i] else {
            return None;
        };
        let after_dot_or_path = i > 0 && (is_punct(&seq[i - 1], '.') || is_punct(&seq[i - 1], ':'));
        if after_dot_or_path || !closures.contains(&name.to_string()) {
            return None;
        }
        group(seq.get(i + 1), Delimiter::Parenthesis)
    }

    /// The tokens of `source` without its `#[cfg(test)]` items.
    fn outside_tests(source: &str) -> TokenStream {
        let seq: Vec<TokenTree> = source
            .parse::<TokenStream>()
            .expect("the source tokenizes")
            .into_iter()
            .collect();
        let mut kept = Vec::new();
        let mut i = 0;
        while i < seq.len() {
            let cfg_test = is_punct(&seq[i], '#')
                && group(seq.get(i + 1), Delimiter::Bracket).is_some_and(|attr| {
                    attr.iter().map(|t| t.to_string()).collect::<String>() == "cfg(test)"
                });
            if cfg_test {
                // Skip the attribute and the item it guards, up to its body or `;`.
                i += 2;
                while i < seq.len()
                    && !is_punct(&seq[i], ';')
                    && group(seq.get(i), Delimiter::Brace).is_none()
                {
                    i += 1;
                }
                i += 1;
                continue;
            }
            kept.push(seq[i].clone());
            i += 1;
        }
        kept.into_iter().collect()
    }

    /// How the float at token `i` takes part in arithmetic as an offset or a scale:
    /// `+ 24.0`, `3.0 *`, `+= 4.0`. Halving (`/ 2.0`), doubling (`2.0 * r`, a
    /// circle's diameter) and a fraction's complement (`1.0 - t`) are not offsets,
    /// and nor is integer maths (`index + 1`) or a number on its own.
    fn offset_operand(seq: &[TokenTree], i: usize) -> Option<String> {
        let TokenTree::Literal(l) = &seq[i] else {
            return None;
        };
        let text = l.to_string();
        let float = !text.starts_with("0x")
            && (text.contains('.') || text.ends_with("f32") || text.ends_with("f64"));
        if !float || !is_size(&text) {
            return None;
        }
        let value = text.trim_end_matches("f32").trim_end_matches('_');
        let before = operator_before(seq, i);
        let after = operator_after(seq, i);
        // `/ 2.0`, `* 2.0` and `2.0 *` halve or double; `2.0 /` divides into 2.0.
        let halving = value == "2.0"
            && (matches!(before.as_deref(), Some("*" | "/")) || after.as_deref() == Some("*"));
        match (before, after) {
            _ if halving => None,
            (Some(op), _) => Some(format!("{op} {text}")),
            (None, Some(op)) if value == "1.0" && op == "-" => None,
            (None, Some(op)) => Some(format!("{text} {op}")),
            (None, None) => None,
        }
    }

    /// The arithmetic operator just before token `i`, with its `=` when it assigns
    /// (`+=`). A `-` with no operand before it is a sign, not an operator.
    fn operator_before(seq: &[TokenTree], i: usize) -> Option<String> {
        let binary = |j: usize| {
            j > 0
                && ['+', '-', '*', '/'].iter().any(|&c| is_punct(&seq[j], c))
                && !matches!(seq[j - 1], TokenTree::Punct(_))
        };
        let j = i.checked_sub(1)?;
        if binary(j) {
            return Some(seq[j].to_string());
        }
        let k = j.checked_sub(1)?;
        (is_punct(&seq[j], '=') && binary(k)).then(|| format!("{}=", seq[k]))
    }

    /// The arithmetic operator just after token `i`. `->` is not one.
    fn operator_after(seq: &[TokenTree], i: usize) -> Option<String> {
        let t = seq.get(i + 1)?;
        let arrow = is_punct(t, '-') && seq.get(i + 2).is_some_and(|n| is_punct(n, '>'));
        (['+', '-', '*', '/'].iter().any(|&c| is_punct(t, c)) && !arrow).then(|| t.to_string())
    }

    /// The call at token `i` that takes a point, a size, an offset, a stroke width,
    /// a widget's width or height, or `truncated`'s width, with its arguments and the
    /// one that is guarded (`None`: all of them).
    fn offset_call(seq: &[TokenTree], i: usize) -> Option<(String, Vec<TokenTree>, Option<usize>)> {
        let paren = |j: usize| group(seq.get(j), Delimiter::Parenthesis);
        for ty in ["Vec2", "Pos2"] {
            if let Some(name) = path_after(seq, i, ty)
                && ["new", "splat"].contains(&name.as_str())
            {
                return Some((format!("{ty}::{name}("), paren(i + 4)?, None));
            }
        }
        // A stroke's width is its first argument; its colour is the colour guard's.
        if path_after(seq, i, "Stroke").as_deref() == Some("new") {
            return Some(("Stroke::new(".to_string(), paren(i + 4)?, Some(0)));
        }
        let TokenTree::Ident(name) = &seq[i] else {
            return None;
        };
        let name = name.to_string();
        let method = i > 0 && is_punct(&seq[i - 1], '.');
        // A widget's own width or height, set or capped: a widget internal to name.
        let dimension = ["", "min_", "max_", "desired_"]
            .iter()
            .flat_map(|pre| ["width", "height"].map(|d| format!("{pre}{d}")))
            .any(|d| name == d || name == format!("set_{d}"));
        if method && dimension {
            return Some((format!("{name}("), paren(i + 1)?, None));
        }
        // The width `truncated` cuts its text at, its last argument.
        if name == "truncated" && !method {
            return Some((format!("{name}("), paren(i + 1)?, Some(4)));
        }
        let offset = ["vec2", "pos2"].contains(&name.as_str())
            || (method
                && ["shrink", "shrink2", "expand", "expand2", "translate"]
                    .contains(&name.as_str()));
        if !offset {
            return None;
        }
        Some((format!("{name}("), paren(i + 1)?, None))
    }

    /// Whether an argument is a number other than zero, signed or not.
    fn is_bare_number(arg: &[TokenTree]) -> bool {
        let arg = match arg.first() {
            Some(t) if is_punct(t, '-') => &arg[1..],
            _ => arg,
        };
        matches!(arg, [TokenTree::Literal(l)] if is_size(&l.to_string()))
    }

    #[test]
    fn the_offset_guard_finds_numbers_given_to_a_point_or_size() {
        let source = "let a = vec2(10.0, 4.0); let b = pos2(0.0, 0.0);\n\
                      let c = Pos2::new(x, cy - H / 2.0); let d = egui::Vec2::new(-4.0, 0.0);\n\
                      let e = Vec2::splat(6.0); let f = r.shrink(4.0).expand2(vec2(0.0, H));\n\
                      let g = r.translate(OFFSET); let h = vec2(W, W); r.shrink2(Vec2::ZERO);\n\
                      let i = pos2(1, 0); r.expand(2.0);";
        assert_eq!(
            raw_offsets(source),
            [
                "line 1: vec2(",
                "line 2: Vec2::new(",
                "line 3: Vec2::splat(",
                "line 3: shrink(",
                "line 5: pos2(",
                "line 5: expand(",
            ]
        );
    }

    #[test]
    fn the_offset_guard_finds_a_number_added_to_a_coordinate() {
        let source = "let x = rect.left() + 24.0; let y = cy - 7.0;\n\
                      let w = 24.0 + label.size().x; let t = 3.0 * d; y += 4.0;\n\
                      let c = Pos2::new(x, cy - H / 2.0); let n = index + 1;\n\
                      let r = 2.0 * h; let s = h * 2.0; let z = x + 0.0; let m = -4.0;\n\
                      let q = w / 3.0; let a = s.x.max(1.0); fn f() -> f32 { 1.0 }\n\
                      let v = vec2(x + 4.0, -2.0);\n\
                      let a = PI * (1.0 - t); let b = x - 1.0; let c = 1.0 + t;\n\
                      let d = w + 2.0 / n; let e = x - 2.0 * p;";
        assert_eq!(
            raw_offsets(source),
            [
                "line 1: + 24.0",
                "line 1: - 7.0",
                "line 2: 24.0 +",
                "line 2: 3.0 *",
                "line 2: += 4.0",
                "line 5: / 3.0",
                "line 6: vec2(",
                "line 6: + 4.0",
                "line 7: - 1.0",
                "line 7: 1.0 +",
                "line 8: + 2.0",
            ]
        );
    }

    #[test]
    fn the_offset_guard_skips_named_values_and_tests() {
        let source = "const CHECK: [Vec2; 2] = [vec2(-5.0, 0.0), vec2(5.0, -4.0)];\n\
                      const ROW: f32 = BASE + 4.0;\n\
                      fn v() { let x = r.left() + 4.0; }\n\
                      #[cfg(test)]\n\
                      mod tests { fn t() { assert_eq!(side(vec2(1280.0, 800.0)), 380.0); } }";
        assert_eq!(raw_offsets(source), ["line 3: + 4.0"]);
    }

    #[test]
    fn the_offset_guard_finds_a_bare_stroke_width() {
        let source = "let a = Stroke::new(1.5, TEXT);\n\
                      let b = egui::Stroke::new(RULE_WIDTH, BORDER);\n\
                      let c = Stroke::new(GLYPH_STROKE * s, color); let d = Stroke::NONE;\n\
                      let e = egui::Stroke::new(2.0, TEXT);";
        assert_eq!(
            raw_offsets(source),
            ["line 1: Stroke::new(", "line 4: Stroke::new("]
        );
    }

    #[test]
    fn the_offset_guard_finds_a_bare_width_argument() {
        let source = "ui.set_width(360.0); ui.set_width(DIALOG_W);\n\
                      combo.width(300.0); let w = rect.width();\n\
                      edit.desired_width(280.0).desired_width(f32::INFINITY);\n\
                      ui.set_min_width(INPUT_W); ui.set_max_width(120.0);\n\
                      let g = truncated(ui, text, font, TEXT, 60.0);\n\
                      let h = truncated(ui, \"60.0\", font, TEXT, TIME_MAX_W);";
        assert_eq!(
            raw_offsets(source),
            [
                "line 1: set_width(",
                "line 2: width(",
                "line 3: desired_width(",
                "line 4: set_max_width(",
                "line 5: truncated(",
            ]
        );
    }

    #[test]
    fn the_offset_guard_finds_a_number_given_to_a_local_closure() {
        let source = "let at = |x: f32, y: f32| rect.min + vec2(x * s, y * s);\n\
                      p.add(at(14.0, STEM_TOP)); p.add(at(STEM_X, BASELINE));\n\
                      let bar = move |x| x; p.rect_filled(bar(-4.0), R, c); bar(-HALF_GAP);\n\
                      let n = (1..9).map(|i| i + 2); f(6.0); r.at(6.0);";
        assert_eq!(raw_offsets(source), ["line 2: at(", "line 3: bar("]);
    }

    #[test]
    fn views_and_the_shell_name_every_layout_offset() {
        let found: Vec<String> = ui_sources()
            .into_iter()
            .filter_map(|(file, source)| {
                let raw = raw_offsets(&source);
                (!raw.is_empty()).then(|| format!("{file}: {raw:?}"))
            })
            .collect();
        assert!(
            found.is_empty(),
            "a layout offset is a spacing step or a widget internal: name it in the \
             theme or as a constant in its view, not as a number.\n{}",
            found.join("\n")
        );
    }

    #[test]
    fn the_rename_guard_finds_a_view_name_for_a_theme_token() {
        let tokens = ["GAP".to_string(), "TEXT".to_string()];
        let source = "let gap = GAP;\n\
                      let mut fg: Color32 = TEXT;\n\
                      const ROW_GAP: f32 = theme::GAP;\n\
                      let w = GAP + 4.0; let t = TRACK; let g = gap;\n\
                      if a == GAP { x(GAP); }\n\
                      fn v() { let c = crate::theme::TEXT; }";
        assert_eq!(
            renamed_tokens(source, &tokens),
            [
                "line 1: gap renames GAP",
                "line 2: fg renames TEXT",
                "line 3: ROW_GAP renames GAP",
                "line 6: c renames TEXT",
            ]
        );
    }

    #[test]
    fn the_theme_tokens_are_its_public_consts() {
        let tokens = theme_tokens();
        for name in ["SWITCH_LABEL_GAP", "TEXT_ON_PRIMARY", "ART_RADIUS"] {
            assert!(tokens.iter().any(|t| t == name), "{name}");
        }
        assert!(!tokens.iter().any(|t| t == "ICON_CORNER_RADII"));
    }

    #[test]
    fn views_and_the_shell_name_each_theme_token_by_its_own_name() {
        let tokens = theme_tokens();
        let found: Vec<String> = ui_sources()
            .into_iter()
            .filter_map(|(file, source)| {
                let renamed = renamed_tokens(&source, &tokens);
                (!renamed.is_empty()).then(|| format!("{file}: {renamed:?}"))
            })
            .collect();
        assert!(
            found.is_empty(),
            "a view binding that only holds a theme token is a second name for it: use \
             the token where the value is used.\n{}",
            found.join("\n")
        );
    }

    #[test]
    fn the_shell_takes_the_popup_frame_from_the_theme() {
        let (_, app) = ui_sources()
            .into_iter()
            .find(|(n, _)| n == "app.rs")
            .expect("app.rs");
        let popups: Vec<&str> = app
            .match_indices("Popup::from_response(")
            .map(|(at, _)| {
                let rest = &app[at..];
                &rest[..rest.find(".show(").expect("popup is shown")]
            })
            .collect();
        assert!(!popups.is_empty(), "app.rs shows no popup");
        for popup in popups {
            assert!(
                popup.contains("theme::popup_frame()") && !popup.contains("Frame::new()"),
                "app.rs builds a popup frame itself: {popup}"
            );
        }
    }
}
