//! The Fluent dark theme: role tokens, fluid sizes, motion, the drawn Mica window base,
//! bundled fonts and CJK font fallback.
use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Id, Margin,
    Shadow, Stroke, Vec2,
};
use std::path::PathBuf;
use std::sync::Arc;

// White at opacity `a` is written premultiplied, `(a, a, a, a)`, as egui's
// `from_white_alpha(a)` builds it, because that function is not `const`.

// Fluent roles. nil is dark only: the window is near-black (ADR 0001) and every fill
// over it is white at a low opacity, so it reads the same on any ground.

/// The window base: where real Mica is not available nil draws its own (ADR 0001).
pub const WINDOW: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
/// The brightest part of the drawn Mica's luminosity layer, at the window's top left.
pub const MICA_GLOW: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
/// The drawn Mica's noise: white at 3.5%.
pub const MICA_NOISE: Color32 = Color32::from_rgba_premultiplied(9, 9, 9, 9);
/// The tint laid over real Mica so it stays near-black (ADR 0001): #0C0C0C at 88%.
pub const MICA_TINT: Color32 = Color32::from_rgba_premultiplied(11, 11, 11, 224);
/// The bar, a step darker than the window.
pub const BAR: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x0E);
/// Popups and dialogs: the flyout layer. A shade darker than Fluent's #2C2C2C so
/// TEXT_3 keeps 4.5:1 on it.
pub const SURFACE: Color32 = Color32::from_rgb(0x27, 0x27, 0x27);
/// A card's fill: white at 2.5%.
pub const CARD: Color32 = Color32::from_rgba_premultiplied(6, 6, 6, 6);
/// A control at rest: a field, a round button. White at 6%.
pub const RAISED: Color32 = Color32::from_rgba_premultiplied(15, 15, 15, 15);
/// A control under the pointer: white at 9%.
pub const RAISED_HOVER: Color32 = Color32::from_rgba_premultiplied(23, 23, 23, 23);
/// A row or a subtle button under the pointer: white at 6%.
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(15, 15, 15, 15);
/// A row or a subtle button held down: white at 3.5%.
pub const PRESSED: Color32 = Color32::from_rgba_premultiplied(9, 9, 9, 9);
/// Selected rows: white at 8%, brighter than HOVER so selected, hovered and playing
/// differ, and dim enough that TEXT_3 keeps 4.5:1 on it.
pub const SELECTED: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
/// Rules and borders: white at 8%.
pub const STROKE: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
/// Outlines that must read as a control's edge: white at 14%.
pub const STROKE_STRONG: Color32 = Color32::from_rgba_premultiplied(36, 36, 36, 36);
pub const BORDER: Color32 = STROKE;
pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
pub const TEXT_2: Color32 = Color32::from_rgb(0xA8, 0xA8, 0xA8);
/// A shade lighter than Fluent's #8E8E8E so it keeps 4.5:1 on a selected row.
pub const TEXT_3: Color32 = Color32::from_rgb(0x92, 0x92, 0x92);
pub const DISABLED: Color32 = Color32::from_rgb(0x5A, 0x5A, 0x5A);
/// The accent: nil's is white, with its hovered and pressed shades.
pub const ACCENT: Color32 = Color32::WHITE;
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xE4, 0xE4, 0xE4);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0xCD, 0xCD, 0xCD);
/// Text and icons on the accent.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);

/// Secondary text on art rows (the queue, panel track lists) and over the Now Playing
/// backdrop.
pub const TEXT_DIM: Color32 = Color32::from_rgba_premultiplied(190, 190, 190, 190);
/// Text and icons on a primary button: a white pill, the play disc, a white button.
pub const TEXT_ON_PRIMARY: Color32 = ON_ACCENT;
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

/// Now Playing's seek track, over the backdrop.
pub const SEEK_TRACK_NOW_PLAYING: Color32 = Color32::from_rgba_premultiplied(56, 56, 56, 56);
/// The fatal-error line: inverted, with a black Retry button.
pub const FATAL_LINE: Color32 = Color32::WHITE;
pub const FATAL_LINE_TEXT: Color32 = Color32::BLACK;
pub const RETRY_FILL: Color32 = Color32::BLACK;
pub const RETRY_BORDER: Color32 = Color32::BLACK;
pub const RETRY_TEXT: Color32 = Color32::WHITE;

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

/// Now Playing's spectrum bars, fading from top to bottom.
pub const SPECTRUM_TOP: Color32 = Color32::from_rgba_premultiplied(242, 242, 242, 242);
pub const SPECTRUM_BOTTOM: Color32 = Color32::from_rgba_premultiplied(89, 89, 89, 89);

/// The outline of a secondary pill button.
pub const PILL_OUTLINE: Color32 = STROKE_STRONG;
/// The outline of a format chip in an album header.
pub const FORMAT_CHIP_OUTLINE: Color32 = STROKE_STRONG;
/// The outline of a format tag on an album tile.
pub const ALBUM_TAG_OUTLINE: Color32 = STROKE_STRONG;
/// The outline of an album tile's art under the pointer.
pub const ALBUM_TILE_HOVER: Color32 = Color32::WHITE;
/// The window's close button under the pointer: Fluent's close-hover red.
pub const WINDOW_CLOSE_HOVER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

const SELECTION_GREY: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);

// Type scale: every font size in points, one token per role. Roles that share a size
// keep their own tokens, so one can change without the others. Most roles take a step
// of Fluent's ramp; titles that scale with the window are `title_size` and
// `display_size`.

/// Fluent's caption: small labels, column headers, times and formats.
pub const CAPTION_SIZE: f32 = 12.0;
/// Fluent's body: rows, buttons, menu items.
pub const BODY_SIZE: f32 = 14.0;
/// Fluent's subtitle: section headings.
pub const SUBTITLE_SIZE: f32 = 20.0;

/// The count beside a page's title.
pub const PAGE_COUNT_SIZE: f32 = BODY_SIZE;
/// A section's title in search results.
pub const SECTION_TITLE_SIZE: f32 = SUBTITLE_SIZE;
/// A heading a plugin puts in its panel.
pub const PANEL_HEADING_SIZE: f32 = SUBTITLE_SIZE;
/// "No results" in search.
pub const NO_RESULTS_SIZE: f32 = 16.0;
/// The empty library's message and its Add music folder button.
pub const EMPTY_LIBRARY_TITLE_SIZE: f32 = 18.0;
pub const EMPTY_LIBRARY_BUTTON_SIZE: f32 = BODY_SIZE;
/// The note under a playlist's facts while the queue plays it.
pub const PLAYLIST_NOTE_SIZE: f32 = CAPTION_SIZE;

/// An album tile's caption and the format tag at its right.
pub const ALBUM_TILE_TITLE_SIZE: f32 = 13.0;
pub const ALBUM_TILE_ARTIST_SIZE: f32 = CAPTION_SIZE;
pub const ALBUM_TAG_SIZE: f32 = 10.0;
/// An artist tile's name and album count.
pub const ARTIST_TILE_NAME_SIZE: f32 = BODY_SIZE;
pub const ARTIST_TILE_ALBUMS_SIZE: f32 = CAPTION_SIZE;

/// A track row in a track list or on the album page: the title (semibold on the
/// current track), the artist, and the monospaced number, format and time.
pub const TRACK_ROW_TITLE_SIZE: f32 = BODY_SIZE;
pub const TRACK_ROW_ARTIST_SIZE: f32 = 13.0;
pub const TRACK_ROW_MONO_SIZE: f32 = CAPTION_SIZE;
/// A track in search results: the title, "artist · album" under it, and the
/// monospaced format and time.
pub const SEARCH_ROW_TITLE_SIZE: f32 = BODY_SIZE;
pub const SEARCH_ROW_SECONDARY_SIZE: f32 = CAPTION_SIZE;
pub const SEARCH_ROW_MONO_SIZE: f32 = CAPTION_SIZE;
/// An art row, in the queue and in panel track lists: the title, the artist under
/// it, and the time.
pub const ART_ROW_TITLE_SIZE: f32 = BODY_SIZE;
pub const ART_ROW_SECONDARY_SIZE: f32 = CAPTION_SIZE;
pub const ART_ROW_TIME_SIZE: f32 = CAPTION_SIZE;
/// The text on a pill button.
pub const PILL_SIZE: f32 = BODY_SIZE;
/// The label beside a switch.
pub const SWITCH_LABEL_SIZE: f32 = BODY_SIZE;
/// An item in a context menu.
pub const CONTEXT_MENU_ITEM_SIZE: f32 = BODY_SIZE;
/// The device list: its "OUTPUT" heading, an output's name, and a link row.
pub const DEVICE_LIST_HEADING_SIZE: f32 = CAPTION_SIZE;
pub const DEVICE_LIST_ROW_SIZE: f32 = BODY_SIZE;
pub const DEVICE_LIST_LINK_SIZE: f32 = 13.0;

/// The end of a crashed plugin's stderr, in Settings.
pub const PLUGIN_STDERR_SIZE: f32 = CAPTION_SIZE;

/// The signal path in the device list.
pub const SIGNAL_PATH_SIZE: f32 = CAPTION_SIZE;
/// The fatal-error line's message.
pub const FATAL_LINE_SIZE: f32 = CAPTION_SIZE;

// Geometry: corner radii, spacing steps, and the frames and shadows. Each is a design
// value, so it lives here however many views use it. A widget internal (a view's own
// width or height, icon drawing coordinates, a drawn circle's size, a value worked out
// from another constant) is a named constant in its view instead.

/// Fluent's control corners: buttons, fields, rows.
pub const CONTROL_RADIUS: u8 = 4;
/// Fluent's surface corners: popups, cards, art.
pub const SURFACE_RADIUS: u8 = 8;
/// Buttons, combo boxes, the rows inside a Settings card, and the bar's fatal-error
/// line and device button.
pub const WIDGET_RADIUS: u8 = CONTROL_RADIUS;
/// Fluent's spacing ramp. Space between and around things takes a step of it.
pub const SPACE_XXS: f32 = 2.0;
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_S_NUDGE: f32 = 6.0;
pub const SPACE_S: f32 = 8.0;
pub const SPACE_M_NUDGE: f32 = 10.0;
pub const SPACE_M: f32 = 12.0;
pub const SPACE_L: f32 = 16.0;
pub const SPACE_XL: f32 = 20.0;
pub const SPACE_XXL: f32 = 24.0;
pub const SPACE_XXXL: f32 = 32.0;
/// Padding inside a button.
pub const BUTTON_PADDING: Vec2 = egui::vec2(14.0, 7.0);
/// Album art on an album tile and on the album page.
pub const ART_RADIUS: u8 = SURFACE_RADIUS;
/// A track row in a list: an album page, a playlist, search results.
pub const LIST_ROW_RADIUS: u8 = CONTROL_RADIUS;
/// A row in a popup: a context menu item, an output in the device list.
pub const MENU_ROW_RADIUS: u8 = CONTROL_RADIUS;
/// Space between rows in a popup.
pub const MENU_ROW_SPACING: f32 = SPACE_XXS;
/// Space between a popup row's left edge and its text.
pub const MENU_ROW_PADDING: f32 = SPACE_M_NUDGE;
/// The height a separator takes in a popup, its line across the middle.
pub const MENU_SEPARATOR_HEIGHT: f32 = 9.0;
/// Space between a popup separator's ends and the popup's sides.
pub const MENU_SEPARATOR_INSET: f32 = SPACE_XS;
/// Space between art rows, in the queue and in panel track lists.
pub const ART_ROW_SPACING: f32 = SPACE_XXS;
/// A format tag on an album tile, a format chip in an album header, a badge in the bar.
pub const TAG_RADIUS: u8 = 3;
/// Space between the top bar and a library page.
pub const PAGE_TOP_GAP: i8 = 28;
/// Space between a library page's heading and its content.
pub const HEADING_GAP: f32 = SPACE_XXL;
/// Space between a page title and the count beside it.
pub const PAGE_COUNT_GAP: f32 = 14.0;
/// Space between pill buttons in a row.
pub const PILL_SPACING: f32 = SPACE_M_NUDGE;
/// Space under a row of pill buttons, before the list they act on.
pub const PILLS_GAP: f32 = SPACE_L;
/// Space above the error line in a dialog.
pub const DIALOG_ERROR_GAP: f32 = SPACE_S_NUDGE;
/// Corners of a popup, such as the device list.
pub const POPUP_RADIUS: u8 = SURFACE_RADIUS;
/// Space inside a popup's border.
pub const POPUP_MARGIN: Margin = Margin::same(6);
/// Space between a popup and the button that opened it.
pub const POPUP_GAP: f32 = SPACE_S;
/// Fluent's flyout shadow: popups and menus.
pub const SHADOW_FLYOUT: Shadow = Shadow {
    offset: [0, 8],
    blur: 16,
    spread: 0,
    color: Color32::from_black_alpha(102),
};
/// Fluent's dialog shadow.
pub const SHADOW_DIALOG: Shadow = Shadow {
    offset: [0, 32],
    blur: 64,
    spread: 0,
    color: Color32::from_black_alpha(143),
};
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
pub const SWITCH_LABEL_GAP: f32 = SPACE_S;

// Settings (#62): the side nav, settings cards and expanders, the switch, the
// capability matrix and the info bar.
/// The side nav's title, and a nav item's text: grey, and white when current or under
/// the pointer.
pub const SETTINGS_NAV_TITLE_SIZE: f32 = SUBTITLE_SIZE;
pub const SETTINGS_NAV_ITEM_SIZE: f32 = BODY_SIZE;
/// A nav item's corners, its fill under the pointer and when current, and the bar at
/// the left of the current one.
pub const SETTINGS_NAV_ITEM_RADIUS: u8 = CONTROL_RADIUS;
pub const SETTINGS_NAV_HOVER: Color32 = HOVER;
pub const SETTINGS_NAV_CURRENT: Color32 = SELECTED;
pub const SETTINGS_NAV_INDICATOR: Color32 = ACCENT;
pub const SETTINGS_NAV_INDICATOR_RADIUS: u8 = 2;
/// Space between nav items, between an item's left edge and its icon, and between its
/// icon and its text.
pub const SETTINGS_NAV_ITEM_GAP: f32 = SPACE_XXS;
pub const SETTINGS_NAV_ITEM_PADDING: f32 = SPACE_M;
pub const SETTINGS_NAV_ICON_GAP: f32 = 14.0;
/// Space round the nav's title: before it, and between it and the first item.
pub const SETTINGS_NAV_TITLE_INSET: f32 = SPACE_M;
pub const SETTINGS_NAV_TITLE_GAP: f32 = SPACE_L;
/// Space between a card and the next.
pub const SETTINGS_CARD_SPACING: f32 = SPACE_XS;
/// A settings card: its fill, the fill of an expander's header under the pointer, its
/// outline, its corners and the space inside it.
pub const SETTINGS_CARD_FILL: Color32 = Color32::from_rgba_premultiplied(11, 11, 11, 11);
pub const SETTINGS_CARD_HOVER: Color32 = Color32::from_rgba_premultiplied(17, 17, 17, 17);
pub const SETTINGS_CARD_OUTLINE: Color32 = STROKE;
pub const SETTINGS_CARD_CORNER: u8 = CONTROL_RADIUS;
pub const SETTINGS_CARD_PADDING: Margin = Margin {
    left: 18,
    right: 16,
    top: 12,
    bottom: 12,
};
/// Space between a card's icon, its text and its control.
pub const SETTINGS_CARD_COLUMN_GAP: f32 = SPACE_L;
/// A card's heading, and the description under it.
pub const SETTINGS_CARD_TITLE_SIZE: f32 = BODY_SIZE;
pub const SETTINGS_CARD_DESCRIPTION_SIZE: f32 = CAPTION_SIZE;
/// Space between a card's controls.
pub const SETTINGS_CONTROL_GAP: f32 = SPACE_S;
/// An expander's body: its fill, the rule between its rows, and the space inside a row,
/// whose left edge lines up with the header's text.
pub const SETTINGS_EXPANDER_FILL: Color32 = CARD;
pub const SETTINGS_EXPANDER_RULE: Color32 = STROKE;
pub const SETTINGS_ROW_PADDING: Margin = Margin {
    left: 54,
    right: 16,
    top: 8,
    bottom: 8,
};
/// A row of buttons at the foot of an expander.
pub const SETTINGS_ACTIONS_PADDING: Margin = Margin {
    left: 54,
    right: 16,
    top: 12,
    bottom: 12,
};
/// Text in an expander's row, a path in it, and a line under the row's text.
pub const SETTINGS_ROW_SIZE: f32 = BODY_SIZE;
pub const SETTINGS_PATH_SIZE: f32 = CAPTION_SIZE;
pub const SETTINGS_ROW_NOTE_SIZE: f32 = CAPTION_SIZE;
/// Space between a row's lines.
pub const SETTINGS_ROW_LINE_GAP: f32 = SPACE_XXS;
/// A switch: its On/Off text, the track's outline and the knob while off, both while
/// on, and the space between the text and the track.
pub const SETTINGS_SWITCH_SIZE: f32 = BODY_SIZE;
pub const SETTINGS_SWITCH_OUTLINE: Color32 = Color32::from_rgba_premultiplied(153, 153, 153, 153);
pub const SETTINGS_SWITCH_KNOB_OFF: Color32 = Color32::from_rgba_premultiplied(204, 204, 204, 204);
pub const SETTINGS_SWITCH_TRACK_ON: Color32 = ACCENT;
pub const SETTINGS_SWITCH_KNOB_ON: Color32 = ON_ACCENT;
pub const SETTINGS_SWITCH_GAP: f32 = SPACE_M;
/// A switch that can't be changed shows at this opacity.
pub const SETTINGS_SWITCH_DISABLED_OPACITY: f32 = 0.4;
/// The space between the nav and the cards at Medium, where the nav shows icons only.
pub const SETTINGS_NAV_GAP_MEDIUM: f32 = SPACE_L;
/// The outline of the switch's track.
pub const SETTINGS_SWITCH_OUTLINE_WIDTH: f32 = BORDER_WIDTH;
/// The capability matrix: a rate over its column, an encoding at its row's left, the
/// dot for a format the device takes and the ring for one it doesn't, and its key.
pub const SETTINGS_RATE_SIZE: f32 = 11.0;
pub const SETTINGS_ENCODING_SIZE: f32 = CAPTION_SIZE;
pub const SETTINGS_ACCEPTED: Color32 = TEXT;
pub const SETTINGS_NOT_ACCEPTED: Color32 = TEXT_3;
pub const SETTINGS_KEY_SIZE: f32 = CAPTION_SIZE;
/// Space round the matrix, and between its key's entries.
pub const SETTINGS_MATRIX_PADDING: Margin = Margin {
    left: 54,
    right: 16,
    top: 16,
    bottom: 6,
};
pub const SETTINGS_KEY_PADDING: Margin = Margin {
    left: 54,
    right: 16,
    top: 6,
    bottom: 14,
};
pub const SETTINGS_KEY_GAP: f32 = 18.0;
/// A DSD rate's chip: its text, outline, fill when DoP carries it, and the text on it.
pub const SETTINGS_CHIP_SIZE: f32 = 11.5;
pub const SETTINGS_CHIP_OUTLINE: Color32 = STROKE_STRONG;
pub const SETTINGS_CHIP_ON: Color32 = ACCENT;
pub const SETTINGS_CHIP_ON_TEXT: Color32 = ON_ACCENT;
pub const SETTINGS_CHIP_PADDING: f32 = SPACE_M_NUDGE;
/// The scan's progress bar: its track and the part done.
pub const SETTINGS_PROGRESS_TRACK: Color32 = Color32::from_rgba_premultiplied(36, 36, 36, 36);
pub const SETTINGS_PROGRESS_DONE: Color32 = ACCENT;
pub const SETTINGS_PROGRESS_RADIUS: u8 = 2;
/// A DSD chip's corners.
pub const SETTINGS_CHIP_RADIUS: u8 = CONTROL_RADIUS;
/// The plugin warning's bar: fill, outline, text, and the space inside it.
pub const SETTINGS_INFO_FILL: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
pub const SETTINGS_INFO_OUTLINE: Color32 = STROKE_STRONG;
pub const SETTINGS_INFO_SIZE: f32 = 13.0;
pub const SETTINGS_INFO_PADDING: Margin = Margin {
    left: 18,
    right: 16,
    top: 12,
    bottom: 12,
};
/// A crashed plugin's error output: its ground, outline and the space inside and round it.
pub const SETTINGS_ERROR_FILL: Color32 = BAR;
pub const SETTINGS_ERROR_OUTLINE: Color32 = STROKE;
pub const SETTINGS_ERROR_PADDING: Margin = Margin::symmetric(12, 10);
pub const SETTINGS_ERROR_INSET: Margin = Margin {
    left: 54,
    right: 16,
    top: 0,
    bottom: 12,
};
/// A plugin's status: its text, and its dot when running, off or crashed.
pub const SETTINGS_STATUS_RUNNING: Color32 = TEXT;
pub const SETTINGS_STATUS_OFF: Color32 = TEXT_3;
pub const SETTINGS_STATUS_CRASHED: Color32 = Color32::from_rgb(0xFF, 0x99, 0xA4);
/// Space between the page's title and the first card.
pub const SETTINGS_TITLE_GAP: f32 = HEADING_GAP;

// The album grid and the empty library.
/// Space between tiles across.
pub const ALBUM_TILE_GAP: f32 = SPACE_XL;
/// Space between rows.
pub const ALBUM_TILE_ROW_GAP: f32 = SPACE_XXL;
/// Space between a tile's art and its caption.
pub const ALBUM_CAPTION_GAP: f32 = SPACE_S;
/// Space between a tile's title and its artist.
pub const ALBUM_CAPTION_LINE_GAP: f32 = SPACE_XXS;
/// Space between a tile's caption text and its format tag.
pub const ALBUM_TAG_GAP: f32 = SPACE_S;
/// Space inside a tile's format tag, across and down.
pub const ALBUM_TAG_PADDING: Vec2 = egui::vec2(4.0, 1.0);
/// Space between the empty page's text and its button.
pub const EMPTY_LIBRARY_BUTTON_GAP: f32 = SPACE_L;

// The album page.
/// Space above a disc's label: less above the first.
pub const ALBUM_FIRST_DISC_GAP: f32 = SPACE_S;
pub const ALBUM_DISC_GAP: f32 = 18.0;
/// Space between a disc's label and its tracks.
pub const ALBUM_DISC_LABEL_GAP: f32 = SPACE_S_NUDGE;
/// Space inside a format chip, around its text.
pub const FORMAT_CHIP_PADDING: Vec2 = egui::vec2(5.0, 2.0);

// Artist tiles.
/// Space between tiles in a row of artists.
pub const ARTIST_ROW_GAP: f32 = SPACE_XL;
/// Space between a tile's circle and its name.
pub const ARTIST_CAPTION_GAP: f32 = SPACE_M_NUDGE;
/// Space between a tile's name and its album count.
pub const ARTIST_CAPTION_LINE_GAP: f32 = SPACE_XXS;

// The bar.
/// The ends of the seek line.
pub const BAR_SEEK_RADIUS: u8 = 2;
/// Space inside the fatal error line, left of its text and between the text and Retry.
pub const FATAL_LINE_PADDING: f32 = SPACE_S;
/// Space right of Retry in the fatal error line.
pub const FATAL_RETRY_INSET: f32 = SPACE_S_NUDGE;

// Now Playing (#56): the stage on the window's black, the cover, title and links, the
/// Now Playing's backdrop: opaque black over the window's material.
pub const NOW_PLAYING_BACKDROP: Color32 = Color32::BLACK;
// spectrum, the seek line with the times and the signal under it, the transport; and
// Up next beside the stage at Expanded, over it behind a scrim at Medium.
/// The stage's column at its widest.
pub const NOW_PLAYING_COLUMN_MAX: f32 = 560.0;
/// The cover's side, the title's size and the spectrum's height, for a window
/// `window_width` wide.
pub fn now_playing_cover_side(window_width: f32) -> f32 {
    fluid(window_width, 200.0, 0.0, 0.21, 320.0)
}
pub fn now_playing_title_size(window_width: f32) -> f32 {
    fluid(window_width, 24.0, 12.0, 0.014, 34.0)
}
pub fn now_playing_spectrum_height(window_width: f32) -> f32 {
    fluid(window_width, 48.0, 0.0, 0.05, 72.0)
}
/// The cover's corners, shadow and outline.
pub const NOW_PLAYING_COVER_RADIUS: u8 = SURFACE_RADIUS;
pub const NOW_PLAYING_COVER_SHADOW: Shadow = Shadow {
    offset: [0, 32],
    blur: 64,
    spread: 0,
    color: Color32::from_black_alpha(140),
};
pub const NOW_PLAYING_COVER_OUTLINE: Color32 = STROKE;
/// Space under the stage, and space above the title, the links, the spectrum, the seek
/// line, the transport and the error line.
pub const NOW_PLAYING_FOOT: f32 = 28.0;
pub const NOW_PLAYING_TITLE_GAP: f32 = 28.0;
pub const NOW_PLAYING_BY_GAP: f32 = SPACE_S_NUDGE;
pub const NOW_PLAYING_SPECTRUM_GAP: f32 = 28.0;
pub const NOW_PLAYING_SEEK_GAP: f32 = SPACE_M;
pub const NOW_PLAYING_CONTROLS_GAP: f32 = SPACE_S_NUDGE;
pub const NOW_PLAYING_FATAL_GAP: f32 = SPACE_M;
/// Space between the transport buttons, and between the times and the signal.
pub const NOW_PLAYING_CONTROL_SPACING: f32 = 14.0;
pub const NOW_PLAYING_TIMES_SPACING: f32 = SPACE_S;
/// The title, and the artist and album links: their size, and their colour at rest and
/// under the pointer.
pub const NOW_PLAYING_TITLE: Color32 = TEXT;
pub const NOW_PLAYING_BY_SIZE: f32 = 15.0;
pub const NOW_PLAYING_BY: Color32 = TEXT_2;
pub const NOW_PLAYING_BY_HOVER: Color32 = TEXT;
/// The times under the seek line, and the signal between them.
pub const NOW_PLAYING_TIME_SIZE: f32 = CAPTION_SIZE;
pub const NOW_PLAYING_SIGNAL_SIZE: f32 = 11.5;
pub const NOW_PLAYING_TIME: Color32 = TEXT_3;
/// A transport button under the pointer: white at 6%. Play is TEXT; Previous and Next
/// are TEXT_2 until the pointer is over them.
pub const NOW_PLAYING_BUTTON_HOVER: Color32 = Color32::from_rgba_premultiplied(15, 15, 15, 15);
pub const NOW_PLAYING_PLAY: Color32 = TEXT;
pub const NOW_PLAYING_SKIP: Color32 = TEXT_2;
/// The Up next button: its corners, its gap left of the window's buttons, its icon at
/// rest and while open or under the pointer, and its fill under the pointer and while
/// open (white at 8%).
pub const UP_NEXT_BUTTON_RADIUS: u8 = CONTROL_RADIUS;
pub const UP_NEXT_BUTTON_GAP: f32 = SPACE_S;
pub const UP_NEXT_BUTTON_ICON: Color32 = TEXT_2;
pub const UP_NEXT_BUTTON_ICON_ON: Color32 = TEXT;
pub const UP_NEXT_BUTTON_HOVER: Color32 = HOVER;
pub const UP_NEXT_BUTTON_ON: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
/// The pane's width in a window `window_width` wide.
pub fn up_next_width(window_width: f32) -> f32 {
    fluid(window_width, 300.0, 0.0, 0.25, 380.0)
}
/// The pane beside the stage: its fill and its left edge.
pub const UP_NEXT_FILL: Color32 = CARD;
pub const UP_NEXT_EDGE: Color32 = STROKE;
/// The pane over the stage at Medium: its fill and shadow, and the scrim behind it.
pub const UP_NEXT_OVERLAY_FILL: Color32 = Color32::from_rgb(0x17, 0x17, 0x17);
pub const UP_NEXT_OVERLAY_SHADOW: Shadow = Shadow {
    offset: [-16, 0],
    blur: 32,
    spread: 0,
    color: Color32::from_black_alpha(128),
};
pub const UP_NEXT_SCRIM: Color32 = Color32::from_black_alpha(102);
/// How far the pane slides in from the right as it opens.
pub const UP_NEXT_SLIDE: f32 = SPACE_XXL;
/// The header: "Up next", the track count, and the space round them.
pub const UP_NEXT_HEADING_SIZE: f32 = 16.0;
pub const UP_NEXT_COUNT_SIZE: f32 = CAPTION_SIZE;
pub const UP_NEXT_COUNT: Color32 = TEXT_3;
pub const UP_NEXT_HEADER_MARGIN: Margin = Margin {
    left: 20,
    right: 20,
    top: 22,
    bottom: 6,
};
/// The Close button at Medium: its corners, and its icon at rest and under the pointer.
pub const UP_NEXT_CLOSE_RADIUS: u8 = CONTROL_RADIUS;
pub const UP_NEXT_CLOSE_ICON: Color32 = TEXT_2;
pub const UP_NEXT_CLOSE_ICON_HOVER: Color32 = TEXT;
/// Space round the rows, and between the count and the Close button.
pub const UP_NEXT_LIST_MARGIN: Margin = Margin {
    left: 8,
    right: 8,
    top: 4,
    bottom: 0,
};
pub const UP_NEXT_CLOSE_GAP: f32 = SPACE_S;
/// A group's heading, "Now playing", "Next from …" or "Then": its size, colour, the
/// space above and under it, and its inset.
pub const UP_NEXT_GROUP_SIZE: f32 = CAPTION_SIZE;
pub const UP_NEXT_GROUP: Color32 = TEXT_3;
pub const UP_NEXT_GROUP_GAP: f32 = SPACE_L;
pub const UP_NEXT_GROUP_UNDER: f32 = SPACE_S_NUDGE;
pub const UP_NEXT_GROUP_INSET: f32 = SPACE_M;
/// Space round Save and Clear upcoming at the pane's foot.
pub const UP_NEXT_PILLS_MARGIN: Margin = Margin::same(16);

// #61 Playlists: the grid of cover mosaics with the New playlist tile, and a playlist's
// page laid out as an album's, its rows with a handle to drag them by.
/// The line between a mosaic's covers, and the ground they sit on that shows through it.
pub const PLAYLIST_MOSAIC_GAP: f32 = 1.0;
/// A dialog field's fill, and its brighter fill while it has focus (no line under it):
/// the search field's.
pub const DIALOG_FIELD: Color32 = SEARCH_FIELD;
pub const DIALOG_FIELD_FOCUSED: Color32 = SEARCH_FIELD_FOCUSED;
pub const PLAYLIST_MOSAIC_GAP_FILL: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);
/// An empty playlist's art, and the note drawn on it.
pub const PLAYLIST_EMPTY_ART: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
pub const PLAYLIST_GLYPH: Color32 = TEXT_3;
/// The New playlist tile: outlined, filled under the pointer, its plus in the middle.
pub const PLAYLIST_NEW_OUTLINE: Color32 = STROKE_STRONG;
pub const PLAYLIST_NEW_HOVER: Color32 = HOVER;
pub const PLAYLIST_NEW_PLUS: Color32 = TEXT_2;
/// Space between the facts and the note under them.
pub const PLAYLIST_NOTE_GAP: f32 = SPACE_XS;
/// A row: its height, its art's side and corners, the space after the art, and the
/// space between its title and the artist under it, from the row's middle.
pub const PLAYLIST_ROW_HEIGHT: f32 = 56.0;
pub const PLAYLIST_ROW_THUMB: f32 = 40.0;
pub const PLAYLIST_ROW_THUMB_RADIUS: u8 = ART_ROW_THUMB_RADIUS;
pub const PLAYLIST_ROW_THUMB_GAP: f32 = SPACE_M;
pub const PLAYLIST_ROW_LINE_GAP: f32 = 1.0;
/// The handle's dots: shown on a hovered or focused row, brighter under the pointer.
pub const PLAYLIST_HANDLE: Color32 = TEXT_3;
pub const PLAYLIST_HANDLE_HOVER: Color32 = TEXT;

// #63 Plugin pages: a plugin whose first control is an input gets the prompt-first
// page (its title, a large rounded field, its buttons and toggles as pills, its text
// and progress under them); its track lists are playlist-style blocks.
/// Space above the page's title and under the hero, and between the hero's parts.
pub fn prompt_hero_top(window_width: f32) -> f32 {
    fluid(window_width, 40.0, 0.0, 0.07, 96.0)
}
pub fn prompt_hero_bottom(window_width: f32) -> f32 {
    fluid(window_width, 24.0, 0.0, 0.03, 40.0)
}
pub const PROMPT_HERO_GAP: f32 = SPACE_L;
/// The page's title over the field.
pub fn prompt_title_size(window_width: f32) -> f32 {
    fluid(window_width, 24.0, 0.0, 0.026, 34.0)
}
/// The field: its widest, height, corners, outline and text. Focused it is a step
/// brighter, with no ring (the search field's fills).
pub const PROMPT_FIELD_MAX_WIDTH: f32 = 680.0;
pub const PROMPT_FIELD_HEIGHT: f32 = 52.0;
pub const PROMPT_FIELD_RADIUS: u8 = 26;
pub const PROMPT_FIELD: Color32 = SEARCH_FIELD;
pub const PROMPT_FIELD_FOCUSED: Color32 = SEARCH_FIELD_FOCUSED;
pub const PROMPT_FIELD_OUTLINE: Color32 = STROKE;
pub const PROMPT_FIELD_SIZE: f32 = 16.0;
/// Space inside the field before its sparkle and after its submit button, the
/// sparkle's side and colour, and the space either side of the text.
pub const PROMPT_FIELD_PAD_LEFT: f32 = 18.0;
pub const PROMPT_FIELD_PAD_RIGHT: f32 = SPACE_S_NUDGE;
pub const PROMPT_FIELD_ICON: f32 = 18.0;
pub const PROMPT_FIELD_ICON_COLOR: Color32 = TEXT_3;
pub const PROMPT_FIELD_GAP: f32 = SPACE_S;
/// The submit button inside the field: the accent, round-ended.
pub const PROMPT_SUBMIT_HEIGHT: f32 = 40.0;
pub const PROMPT_SUBMIT_RADIUS: u8 = 20;
pub const PROMPT_SUBMIT_PADDING: f32 = SPACE_XL;
pub const PROMPT_SUBMIT_SIZE: f32 = BODY_SIZE;
pub const PROMPT_SUBMIT: Color32 = ACCENT;
pub const PROMPT_SUBMIT_HOVER: Color32 = ACCENT_HOVER;
pub const PROMPT_SUBMIT_PRESSED: Color32 = ACCENT_PRESSED;
pub const PROMPT_SUBMIT_TEXT: Color32 = ON_ACCENT;
/// A pill: its height, corners, padding, the space between pills, its text, and its
/// fills at rest and under the pointer, where its text turns TEXT.
pub const PROMPT_PILL_HEIGHT: f32 = 32.0;
pub const PROMPT_PILL_RADIUS: u8 = 16;
pub const PROMPT_PILL_PADDING: f32 = 14.0;
pub const PROMPT_PILL_SPACING: f32 = SPACE_S;
pub const PROMPT_PILL_SIZE: f32 = 13.0;
pub const PROMPT_PILL: Color32 = RAISED;
pub const PROMPT_PILL_HOVER: Color32 = RAISED_HOVER;
pub const PROMPT_PILL_OUTLINE: Color32 = STROKE;
pub const PROMPT_PILL_TEXT: Color32 = TEXT_2;
pub const PROMPT_PILL_TEXT_HOVER: Color32 = TEXT;
/// A toggle pill that is on: the accent, and an "On" chip in it.
pub const PROMPT_PILL_ON: Color32 = ACCENT;
pub const PROMPT_PILL_ON_HOVER: Color32 = ACCENT_HOVER;
pub const PROMPT_PILL_ON_TEXT: Color32 = ON_ACCENT;
pub const PROMPT_ON_CHIP: Color32 = Color32::from_black_alpha(31);
pub const PROMPT_ON_CHIP_SIZE: f32 = 11.0;
pub const PROMPT_ON_CHIP_PADDING: Vec2 = Vec2::new(6.0, 1.0);
pub const PROMPT_ON_CHIP_RADIUS: u8 = 8;
pub const PROMPT_ON_GAP: f32 = SPACE_S;
/// A control that cannot be used yet is drawn at this opacity.
pub const PROMPT_DISABLED_OPACITY: f32 = 0.4;
/// The status under the pills: the spinner's side and the space after it.
pub const PROMPT_SPINNER: f32 = 16.0;
pub const PROMPT_SPINNER_GAP: f32 = SPACE_M;
/// A tracks block: the line over it and the space under the line, then "From <plugin>"
/// and the space under it.
pub const PROMPT_RESULT_RULE: Color32 = STROKE;
pub const PROMPT_RESULT_TOP: f32 = SPACE_S;
pub const PROMPT_FROM_SIZE: f32 = CAPTION_SIZE;
pub const PROMPT_FROM: Color32 = TEXT_3;
pub const PROMPT_FROM_GAP: f32 = SPACE_S_NUDGE;

// The title bar (#52): the wordmark, Back, the page icons, search, Settings and the
// window's caption buttons.
/// Space between the window's left edge and the wordmark.
pub const TITLE_BAR_INSET: f32 = SPACE_M_NUDGE;
/// Space between the title bar's buttons on either side.
pub const TITLE_BAR_BUTTON_GAP: f32 = SPACE_XXS;
/// Space between the page icons.
pub const PAGE_ICON_GAP: f32 = SPACE_XS;
/// Space between the search field and the right-hand group, and between that group and
/// the caption buttons.
pub const TITLE_BAR_GROUP_GAP: f32 = SPACE_S;
/// The corners of a title-bar button's hover fill and of the search field.
pub const TITLE_BAR_BUTTON_RADIUS: u8 = CONTROL_RADIUS;
/// The dot under the current page's icon: its corners, and its gap above the icon's
/// bottom edge.
pub const PAGE_DOT_RADIUS: u8 = 2;
pub const PAGE_DOT_LIFT: f32 = 3.0;
/// The dot under the current page's icon.
pub const PAGE_DOT: Color32 = ACCENT;
/// A title-bar icon at rest; under the pointer and current, it is TEXT.
pub const TITLE_BAR_ICON: Color32 = TEXT_3;
/// The search field once open, and while the user types in it. Focused it is a step
/// brighter, but no brighter than a selected row so the placeholder keeps 4.5:1.
pub const SEARCH_FIELD: Color32 = RAISED;
pub const SEARCH_FIELD_FOCUSED: Color32 = SELECTED;
/// Space inside the open search field, after the text.
pub const SEARCH_FIELD_PADDING: f32 = SPACE_S;
/// The keyboard focus ring: its colour, width and gap outside the control.
pub const FOCUS_RING: Color32 = ACCENT;
pub const FOCUS_RING_WIDTH: f32 = 2.0;
pub const FOCUS_RING_GAP: u8 = 2;
/// How long the pointer rests on a control before its tooltip shows, in seconds.
pub const TOOLTIP_DELAY: f32 = 0.4;

// The player pill (#53).
/// The pill's fill, its outline and its shadow: it floats over the page.
pub const PLAYER_PILL_FILL: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);
pub const PLAYER_PILL_OUTLINE: Color32 = STROKE_STRONG;
pub const PLAYER_PILL_SHADOW: Shadow = Shadow {
    offset: [0, 12],
    blur: 32,
    spread: 0,
    color: Color32::from_black_alpha(128),
};
/// A pill button's circle under the pointer: white at 8%.
pub const PLAYER_PILL_HOVER: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
/// The seek line's track, behind the played part: white at 16%.
pub const PLAYER_PILL_SEEK_TRACK: Color32 = Color32::from_rgba_premultiplied(41, 41, 41, 41);
/// The track title, and the artist and the times.
pub const PLAYER_PILL_TITLE_SIZE: f32 = 13.0;
pub const PLAYER_PILL_SECONDARY_SIZE: f32 = CAPTION_SIZE;
/// Space inside the pill: left and round its parts, and right of the device button.
pub const PLAYER_PILL_PADDING: f32 = SPACE_S_NUDGE;
pub const PLAYER_PILL_PADDING_RIGHT: f32 = SPACE_S;
/// Space between the pill's parts.
pub const PLAYER_PILL_GAP: f32 = SPACE_M_NUDGE;
/// Space either side of the seek line, outside its times.
pub const PLAYER_PILL_SEEK_MARGIN: f32 = SPACE_XS;
/// Space between the pill and the window's foot.
pub const PLAYER_PILL_FOOT_GAP: f32 = SPACE_XL;
/// The least space either side of the pill.
pub const PLAYER_PILL_SIDE_GAP: f32 = SPACE_L;
/// Space pages leave under their last row, above the pill.
pub const PLAYER_PILL_CLEARANCE_GAP: f32 = SPACE_XXL;
/// The device list's badge, over the signal path.
pub const DEVICE_LIST_BADGE_SIZE: f32 = BODY_SIZE;
/// Space under the signal path, before the separator.
pub const DEVICE_LIST_PATH_GAP: f32 = SPACE_S_NUDGE;

// Pill buttons.
/// Space inside a pill, left and right of its text.
pub const PILL_PADDING: f32 = SPACE_XL;

// Track rows: on a playlist's page, the album page and in search results.
/// Space between a row's edges and its first and last columns.
pub const ROW_INSET: f32 = SPACE_M;
/// Space between a row's columns: title, artist, format and duration.
pub const ROW_COLUMN_GAP: f32 = SPACE_M;
/// Space between a track row's number and its title.
pub const TRACK_ROW_NUMBER_GAP: f32 = SPACE_S_NUDGE;
/// Space between a search row's title and the line under it, from the row's middle.
pub const SEARCH_ROW_LINE_GAP: f32 = 1.0;

// Search results.
/// Space between rows of album tiles.
pub const SEARCH_ALBUM_ROW_GAP: f32 = SPACE_L;
/// Space above and below a section title.
pub const SEARCH_SECTION_ABOVE: f32 = 28.0;
pub const SEARCH_SECTION_BELOW: f32 = 14.0;

// A plugin's panel.
/// Space between a panel's elements on its own page, and in its Settings entry.
pub const PANEL_ELEMENT_SPACING: f32 = SPACE_M;
pub const PANEL_SETTINGS_ELEMENT_SPACING: f32 = SPACE_S;

// Art rows, in the queue and in panel track lists.
/// The corners of a row's fill.
pub const ART_ROW_RADIUS: u8 = CONTROL_RADIUS;
/// The corners of the art in a row, and of the veil over it.
pub const ART_ROW_THUMB_RADIUS: u8 = 3;
/// Space inside a row: across, to its art and its time; down, to its art.
pub const ART_ROW_PADDING: Vec2 = egui::vec2(12.0, 7.0);
/// Space between a row's art and its text.
pub const ART_ROW_THUMB_GAP: f32 = 14.0;
/// Space between a row's title and the line under it, from the row's middle.
pub const ART_ROW_LINE_GAP: f32 = 1.0;

// Menu flyouts and dialogs.
/// A dialog's fill, and its footer's, a step darker.
pub const DIALOG: Color32 = Color32::from_rgb(0x2B, 0x2B, 0x2B);
pub const DIALOG_FOOTER: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);
/// A dialog's outline: white at 10%.
pub const DIALOG_STROKE: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
/// The smoke over the window behind a dialog: black at 45%.
pub const DIALOG_SMOKE: Color32 = Color32::from_black_alpha(115);
/// A dialog's widest, and the least space it keeps from the window's sides together.
pub const DIALOG_MAX_W: f32 = 448.0;
pub const DIALOG_WINDOW_MARGIN: f32 = 48.0;
/// Space inside a dialog's content and its footer.
pub const DIALOG_MARGIN: Margin = Margin::same(24);
/// Space above and below a dialog's footer buttons, so the band hugs them; its sides
/// keep `DIALOG_MARGIN`, in line with the content.
pub const DIALOG_FOOTER_PADDING: f32 = SPACE_L;
/// Space between the lines of a dialog's body.
pub const DIALOG_BODY_SPACING: f32 = SPACE_S;
/// A dialog's title, and the space under it.
pub const DIALOG_TITLE_SIZE: f32 = SUBTITLE_SIZE;
pub const DIALOG_TITLE_GAP: f32 = SPACE_L;
/// Space between a dialog's footer buttons.
pub const DIALOG_BUTTON_GAP: f32 = SPACE_S;
/// A dialog button's and a dialog field's height.
pub const DIALOG_CONTROL_HEIGHT: f32 = 32.0;
/// A dialog button's label, and a field's text.
pub const DIALOG_BUTTON_SIZE: f32 = BODY_SIZE;
/// Space inside a dialog field, left and right of its text.
pub const DIALOG_FIELD_PADDING: f32 = SPACE_M_NUDGE;
/// A menu flyout's fill: #262626 at 92%.
pub const FLYOUT: Color32 = Color32::from_rgba_premultiplied(35, 35, 35, 235);
/// A menu flyout's width: it grows with its labels between these.
pub const FLYOUT_MIN_W: f32 = 232.0;
pub const FLYOUT_MAX_W: f32 = 300.0;
/// Space inside a flyout, above and below its items, and either side of each item.
pub const FLYOUT_MARGIN: Margin = Margin::symmetric(0, 4);
pub const FLYOUT_ITEM_INSET: f32 = SPACE_XS;
/// A flyout item's height, and the space inside it either side of its label.
pub const FLYOUT_ITEM_HEIGHT: f32 = 32.0;
pub const FLYOUT_ITEM_PADDING: f32 = SPACE_M;
/// Space between a flyout's separator and the items either side.
pub const FLYOUT_SEPARATOR_GAP: f32 = SPACE_XS;
/// Space between a flyout and its submenu.
pub const FLYOUT_SUBMENU_GAP: f32 = SPACE_XXS;
/// The side of a row's "…" More options button.
pub const MORE_BUTTON_SIZE: f32 = 32.0;

// Toasts (#51).
/// A toast's fill, outline and text.
pub const TOAST_FILL: Color32 = Color32::from_rgb(0x2B, 0x2B, 0x2B);
pub const TOAST_OUTLINE: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
pub const TOAST_TEXT: Color32 = TEXT_2;
/// A toast's Undo: its text, and its fill under the pointer and while pressed.
pub const TOAST_UNDO_TEXT: Color32 = TEXT;
pub const TOAST_UNDO_HOVER: Color32 = HOVER;
pub const TOAST_UNDO_PRESSED: Color32 = PRESSED;
/// A toast's text and its Undo.
pub const TOAST_SIZE: f32 = 13.0;
/// A toast's corners, height and shadow.
pub const TOAST_RADIUS: u8 = SURFACE_RADIUS;
pub const TOAST_HEIGHT: f32 = 44.0;
pub const TOAST_SHADOW: Shadow = SHADOW_FLYOUT;
/// Space inside a toast before its text, and after it when there is no Undo.
pub const TOAST_PADDING: f32 = SPACE_L;
/// Space inside a toast after its Undo.
pub const TOAST_UNDO_INSET: f32 = SPACE_S_NUDGE;
/// Space between a toast's text and its Undo.
pub const TOAST_UNDO_GAP: f32 = SPACE_L;
/// The Undo button's height, the space either side of its word, and its corners.
pub const TOAST_UNDO_HEIGHT: f32 = 32.0;
pub const TOAST_UNDO_PADDING: f32 = SPACE_M;
pub const TOAST_UNDO_RADIUS: u8 = CONTROL_RADIUS;
/// Space under the lowest toast, above the bar or the window's foot; between stacked
/// toasts; and the least space either side of a toast.
pub const TOAST_BOTTOM_GAP: f32 = SPACE_XXL;
pub const TOAST_STACK_GAP: f32 = SPACE_S;
pub const TOAST_SIDE_GAP: f32 = SPACE_XXL;

// Albums and the album page (#55): the cover beside the tracks at Expanded and above
// them at Medium, the info under or beside it, Play and Shuffle, the tracks, More by
// the artist, and the bars on the playing row.
/// The cover's side beside the tracks at Expanded, and the space between them, for a
/// page `page_width` points wide.
pub fn album_cover_side(page_width: f32) -> f32 {
    (0.26 * page_width).clamp(260.0, 400.0)
}
pub fn album_columns_gap(page_width: f32) -> f32 {
    (0.045 * page_width).clamp(32.0, 80.0)
}
/// The cover's side beside the info at Medium.
pub fn album_medium_cover_side(page_width: f32) -> f32 {
    (0.26 * page_width).clamp(160.0, 220.0)
}
/// Space above the album page's content.
pub fn album_page_top(page_width: f32) -> f32 {
    (0.03 * page_width).clamp(SPACE_XXL, 48.0)
}
/// Space between the cover and the info beside it at Medium, and between that and the
/// tracks under it.
pub const ALBUM_MEDIUM_COVER_GAP: f32 = 28.0;
pub const ALBUM_MEDIUM_TRACKS_GAP: f32 = SPACE_XXXL;
/// How far below the page's top edge the cover and info stay while the tracks scroll.
pub const ALBUM_STICKY_TOP: f32 = SPACE_XXL;
/// The widest the tracks get beside the cover.
pub const ALBUM_TRACKS_MAX_WIDTH: f32 = 820.0;
/// The cover's corners, shadow and outline.
pub const ALBUM_COVER_RADIUS: u8 = SURFACE_RADIUS;
pub const ALBUM_COVER_SHADOW: Shadow = Shadow {
    offset: [0, 24],
    blur: 48,
    spread: 0,
    color: Color32::from_black_alpha(128),
};
pub const ALBUM_COVER_OUTLINE: Color32 = STROKE;
/// Space between the cover and the title under it at Expanded.
pub const ALBUM_TITLE_GAP: f32 = SPACE_XXL;
/// Space between the title and the artist, and between the artist and the facts.
pub const ALBUM_BY_GAP: f32 = SPACE_S;
pub const ALBUM_META_GAP: f32 = SPACE_M;
/// The artist link: its size, and its colour at rest and under the pointer.
pub const ALBUM_BY_SIZE: f32 = 16.0;
pub const ALBUM_BY: Color32 = TEXT_2;
pub const ALBUM_BY_HOVER: Color32 = TEXT;
/// The facts under the artist and the format chip under them.
pub const ALBUM_META_SIZE: f32 = CAPTION_SIZE;
pub const ALBUM_META: Color32 = TEXT_3;
pub const ALBUM_FORMAT_SIZE: f32 = 11.5;
/// Space between the facts and their dots, and between the facts and the chip.
pub const ALBUM_META_SPACING: f32 = SPACE_XS;
pub const ALBUM_META_LINE_GAP: f32 = SPACE_XS;
/// Space above Play and Shuffle, and between them.
pub const ALBUM_ACTIONS_GAP: f32 = SPACE_XXL;
pub const ALBUM_ACTION_SPACING: f32 = SPACE_S;
/// Play and Shuffle: their height, corners, label size, the space inside them left of
/// the icon and right of the label, the icon's side and the gap after it.
pub const ALBUM_BUTTON_HEIGHT: f32 = 36.0;
pub const ALBUM_BUTTON_RADIUS: u8 = CONTROL_RADIUS;
pub const ALBUM_BUTTON_SIZE: f32 = BODY_SIZE;
pub const ALBUM_BUTTON_PAD_LEFT: f32 = 14.0;
pub const ALBUM_BUTTON_PAD_RIGHT: f32 = 18.0;
pub const ALBUM_BUTTON_ICON: f32 = 18.0;
pub const ALBUM_BUTTON_ICON_GAP: f32 = SPACE_S;
/// Play: white with dark text, lighter grey under the pointer and while pressed.
pub const ALBUM_PLAY_FILL: Color32 = ACCENT;
pub const ALBUM_PLAY_HOVER: Color32 = ACCENT_HOVER;
pub const ALBUM_PLAY_PRESSED: Color32 = ACCENT_PRESSED;
pub const ALBUM_PLAY_TEXT: Color32 = ON_ACCENT;
/// Shuffle: outlined, filled under the pointer and while pressed.
pub const ALBUM_SHUFFLE_OUTLINE: Color32 = STROKE_STRONG;
pub const ALBUM_SHUFFLE_HOVER: Color32 = HOVER;
pub const ALBUM_SHUFFLE_PRESSED: Color32 = PRESSED;
pub const ALBUM_SHUFFLE_TEXT: Color32 = TEXT;
/// A track row: its height, the number column's width, and the space inside it at
/// its left and right.
pub const ALBUM_ROW_HEIGHT: f32 = 48.0;
pub const ALBUM_ROW_NUMBER_WIDTH: f32 = 40.0;
pub const ALBUM_ROW_PAD_LEFT: f32 = SPACE_S;
pub const ALBUM_ROW_PAD_RIGHT: f32 = SPACE_L;
/// Space above More by the artist, and between its heading and its tiles.
pub const ALBUM_MORE_GAP: f32 = 56.0;
pub const ALBUM_MORE_HEADING_GAP: f32 = SPACE_XL;
/// The playing row's bars: how wide each is and the space between them, their corners
/// and their colour.
pub const PLAYING_BAR_WIDTH: f32 = 3.0;
pub const PLAYING_BAR_GAP: f32 = SPACE_XXS;
pub const PLAYING_BAR_RADIUS: u8 = 1;
pub const PLAYING_BAR: Color32 = TEXT;
/// Each bar's rise and fall: the seconds one way takes, and how far into it the bar
/// starts. Each bar goes from a quarter of its height to nine tenths and back down to
/// under half, then the same way back.
pub const PLAYING_BAR_PERIODS: [Motion; 3] = [Motion(0.9), Motion(0.7), Motion(1.1)];
pub const PLAYING_BAR_DELAYS: [f32; 3] = [0.0, 0.3, 0.6];
pub const PLAYING_BAR_HEIGHTS: [f32; 3] = [0.25, 0.9, 0.45];

/// Bar `bar`'s height, as a share of the tallest, `clock` seconds into the bars'
/// movement: through `PLAYING_BAR_HEIGHTS` and back each period, eased in and out
/// between them. With motion off each bar stands where it starts.
pub fn playing_bar_scale(ctx: &Context, bar: usize, clock: f32) -> f32 {
    let period = PLAYING_BAR_PERIODS[bar];
    let clock = if period.secs(ctx) > 0.0 { clock } else { 0.0 };
    let phase = ((clock + PLAYING_BAR_DELAYS[bar]) / period.0).rem_euclid(2.0);
    let t = if phase > 1.0 { 2.0 - phase } else { phase };
    let [a, b, c] = PLAYING_BAR_HEIGHTS;
    let (from, to, k) = if t < 0.5 {
        (a, b, t * 2.0)
    } else {
        (b, c, t * 2.0 - 1.0)
    };
    from + (to - from) * k * k * (3.0 - 2.0 * k)
}

// Search (#60): the suggestions flyout under the search field, and the results
// page's tabs.
/// A suggestion row: its least height, the art's side, and the space between the
/// art and the two lines.
pub const SUGGESTION_ROW_HEIGHT: f32 = 44.0;
pub const SUGGESTION_ART: f32 = 32.0;
pub const SUGGESTION_ART_GAP: f32 = SPACE_M;
/// Space at each side of a suggestion row's content.
pub const SUGGESTION_INSET: f32 = SPACE_M;
/// The space between a suggestion's two lines.
pub const SUGGESTION_LINE_GAP: f32 = SEARCH_ROW_LINE_GAP;
/// A group's label (Artists, Albums, Tracks): its size, and its space above and below.
pub const SUGGESTION_GROUP_SIZE: f32 = CAPTION_SIZE;
pub const SUGGESTION_GROUP_ABOVE: f32 = SPACE_M_NUDGE;
pub const SUGGESTION_GROUP_BELOW: f32 = SPACE_XS;
/// The row Up and Down moved to: white at 8% over the flyout.
pub const SUGGESTION_SELECTED: Color32 = SELECTED;
/// The flyout's tallest; past it the rows scroll.
pub const SUGGESTIONS_MAX_HEIGHT: f32 = 560.0;
/// The results page's tabs: a tab's height and side padding, the gap between tabs,
/// the line under the current one and the space under the strip.
pub const SEARCH_TAB_HEIGHT: f32 = 40.0;
pub const SEARCH_TAB_PADDING: f32 = SPACE_M;
pub const SEARCH_TAB_GAP: f32 = SPACE_XS;
pub const SEARCH_TAB_LINE: f32 = 3.0;
pub const SEARCH_TAB_LINE_RADIUS: u8 = 2;
pub const SEARCH_TAB_BELOW: f32 = SPACE_XXL;
/// The current tab's line.
pub const SEARCH_TAB_CURRENT: Color32 = ACCENT;
/// The space between the results heading and the tabs.
pub const SEARCH_TAB_ABOVE: f32 = SPACE_XXL;
/// A tab's label, and its count after a gap.
pub const SEARCH_TAB_LABEL_SIZE: f32 = BODY_SIZE;
pub const SEARCH_TAB_COUNT_SIZE: f32 = CAPTION_SIZE;
pub const SEARCH_TAB_COUNT_GAP: f32 = SPACE_S_NUDGE;

// File info (#58): a read-only dialog of what the library knows about a track's file
// or an album's files.
/// The art beside the title: its side, corners, and the space after it.
pub const FILE_INFO_ART_SIDE: f32 = 48.0;
pub const FILE_INFO_ART_RADIUS: u8 = CONTROL_RADIUS;
pub const FILE_INFO_ART_GAP: f32 = SPACE_M;
/// The title and the line under it.
pub const FILE_INFO_TITLE: Color32 = TEXT;
pub const FILE_INFO_TITLE_SIZE: f32 = BODY_SIZE;
pub const FILE_INFO_SECONDARY: Color32 = TEXT_2;
pub const FILE_INFO_SECONDARY_SIZE: f32 = CAPTION_SIZE;
/// Space between the art and the rows.
pub const FILE_INFO_HEAD_GAP: f32 = SPACE_XL;
/// A row's label and value, a path's value, and their size.
pub const FILE_INFO_KEY: Color32 = TEXT_3;
pub const FILE_INFO_VALUE: Color32 = TEXT;
pub const FILE_INFO_PATH: Color32 = TEXT_2;
pub const FILE_INFO_SIZE: f32 = 13.0;
pub const FILE_INFO_PATH_SIZE: f32 = CAPTION_SIZE;
/// Space between rows, and between a label and its value.
pub const FILE_INFO_ROW_GAP: f32 = SPACE_S;
pub const FILE_INFO_KEY_GAP: f32 = SPACE_L;
/// The corners of a focused value's ring.
pub const FILE_INFO_FIELD_RADIUS: u8 = CONTROL_RADIUS;

// Home (#54): the playing album leads, its art beside the title, the spectrum with the
// seek line along its foot, the times and the signal path, and the transport centred
// beneath; Recently added follows.
/// The lead's art side for a page `page_width` points wide, and the space beside it.
pub fn home_lead_art_side(page_width: f32) -> f32 {
    (0.3 * page_width).clamp(200.0, 380.0)
}
pub const HOME_LEAD_GAP: f32 = 40.0;
pub const HOME_LEAD_RADIUS: u8 = SURFACE_RADIUS;
/// The title, and the "artist · album" line under it.
pub const HOME_TITLE: Color32 = TEXT;
pub const HOME_BY_SIZE: f32 = SUBTITLE_SIZE;
pub const HOME_BY: Color32 = TEXT_2;
pub const HOME_BY_GAP: f32 = SPACE_XS;
/// The spectrum's least and greatest height, and the space above it.
pub const HOME_SPECTRUM_MIN: f32 = 64.0;
pub const HOME_SPECTRUM_MAX: f32 = 120.0;
pub const HOME_SPECTRUM_GAP: f32 = SPACE_L;
/// The seek line's track behind the played part.
pub const HOME_SEEK_TRACK: Color32 = PLAYER_PILL_SEEK_TRACK;
/// The times and the signal path under the seek line: their size, colours and the
/// space above them.
pub const HOME_TIME_SIZE: f32 = CAPTION_SIZE;
pub const HOME_TIME: Color32 = TEXT_2;
pub const HOME_SIGNAL_SIZE: f32 = CAPTION_SIZE;
pub const HOME_SIGNAL: Color32 = TEXT_3;
pub const HOME_TIMES_GAP: f32 = SPACE_S;
/// The transport: the space above it and between the buttons; Previous and Next in
/// grey with a faint circle under the pointer, play/pause in white; a skip that cannot
/// act is dimmed.
pub const HOME_TRANSPORT_GAP: f32 = SPACE_M;
pub const HOME_TRANSPORT_SPACING: f32 = SPACE_XL;
pub const HOME_SKIP: Color32 = TEXT_2;
pub const HOME_SKIP_ACTIVE: Color32 = TEXT;
pub const HOME_SKIP_DISABLED: Color32 = DISABLED;
pub const HOME_TRANSPORT_HOVER: Color32 = HOVER;
pub const HOME_PLAY: Color32 = TEXT;
/// Recently added: the space above it and under its heading, and See all.
pub const HOME_SECTION_GAP: f32 = 56.0;
pub const HOME_SECTION_HEADING_GAP: f32 = SPACE_XL;
pub const HOME_SEE_ALL_SIZE: f32 = 13.0;
pub const HOME_SEE_ALL: Color32 = TEXT_3;
pub const HOME_SEE_ALL_HOVER: Color32 = TEXT;
/// Space under the last row of tiles.
pub const HOME_FOOT_GAP: f32 = SPACE_XXXL;

// Artists (#59): the wall of mosaic tiles, and an artist's page with its fanned covers,
// its Albums shelf and All tracks.
/// A mosaic's ground, showing in the lines between its covers, and those lines' width.
pub const ARTIST_MOSAIC_GROUND: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0B);
pub const ARTIST_MOSAIC_GAP: f32 = 1.0;
/// The fanned covers' square, for a window `window_width` points wide.
pub fn artist_fan_side(window_width: f32) -> f32 {
    fluid(window_width, 170.0, 0.0, 0.17, 250.0)
}
/// Below this window width the info goes under the fan, not beside it.
pub const ARTIST_FAN_STACK_BELOW: f32 = 700.0;
/// Space between the fan and the info beside it, at Expanded and at Medium.
pub fn artist_fan_gap(window_width: f32) -> f32 {
    40.0 + 0.06 * window_width
}
pub fn artist_fan_gap_medium(window_width: f32) -> f32 {
    28.0 + 0.05 * window_width
}
/// The covers fanned at most; each one behind moves right by this share of the side,
/// turns by this many degrees and shrinks by this share, about its bottom's middle.
pub const ARTIST_FAN_COVERS: usize = 3;
pub const ARTIST_FAN_SHIFT: f32 = 0.16;
pub const ARTIST_FAN_TURN: f32 = 5.0;
pub const ARTIST_FAN_SHRINK: f32 = 0.08;
/// A fanned cover's corners and outline, and its shadow: how far down it falls, how
/// far each layer reaches past the cover, and each layer's colour.
pub const ARTIST_FAN_RADIUS: u8 = SURFACE_RADIUS;
pub const ARTIST_FAN_OUTLINE: Color32 = STROKE;
pub const ARTIST_FAN_SHADOW_OFFSET: f32 = 18.0;
pub const ARTIST_FAN_SHADOW_GROWS: [f32; 3] = [6.0, 14.0, 24.0];
pub const ARTIST_FAN_SHADOW: [Color32; 3] = [
    Color32::from_black_alpha(70),
    Color32::from_black_alpha(40),
    Color32::from_black_alpha(20),
];
/// Space between the fan and the info under it, below [`ARTIST_FAN_STACK_BELOW`].
pub const ARTIST_FAN_STACK_GAP: f32 = SPACE_XXL;
/// Space between the facts' two lines.
pub const ARTIST_META_LINE_GAP: f32 = SPACE_XXS;
/// Space above a section (Albums, All tracks) and between its heading and its content.
pub const ARTIST_SECTION_GAP: f32 = 56.0;
pub const ARTIST_SECTION_HEADING_GAP: f32 = SPACE_XL;
/// A tile's side on the Albums shelf.
pub fn artist_shelf_tile(window_width: f32) -> f32 {
    fluid(window_width, 150.0, 0.0, 0.14, 210.0)
}
/// The widest All tracks gets.
pub const ARTIST_TRACKS_MAX_WIDTH: f32 = 1100.0;
/// All tracks' album column, at Expanded: its text's size and colour, and its share
/// of the width it splits with the title.
pub const ARTIST_ALBUM_COLUMN_SIZE: f32 = 13.0;
pub const ARTIST_ALBUM_COLUMN: Color32 = TEXT_3;
pub const ARTIST_ALBUM_COLUMN_SHARE: f32 = 1.0 / 2.3;

// Motion: Fluent's four durations and its two easings. A view takes every animation's
// time from here, through `Motion::secs`, so the app-wide motion-off switch reaches it.

/// One of Fluent's durations. Read it with [`Motion::secs`]: while motion is off it is
/// zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion(f32);

impl Motion {
    /// The duration in seconds, as egui's `animate_*_with_time` takes it; zero while
    /// motion is off.
    pub fn secs(self, ctx: &Context) -> f32 {
        if motion_off(ctx) { 0.0 } else { self.0 }
    }
}

/// A colour or opacity change under the pointer.
pub const MOTION_FASTER: Motion = Motion(0.083);
/// A small move: a tooltip, a fade, the play/pause glyph.
pub const MOTION_FAST: Motion = Motion(0.167);
/// A flyout or dialog opening, the page dot sliding, a field opening.
pub const MOTION_NORMAL: Motion = Motion(0.250);
/// A large move across the window: a page change, a cover's flight.
pub const MOTION_SLOW: Motion = Motion(0.333);

fn motion_off_id() -> Id {
    Id::unique("theme_motion_off")
}

/// Whether motion is off app-wide: every transition is instant.
pub fn motion_off(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp(motion_off_id())).unwrap_or(false)
}

/// Turns motion off or back on, app-wide: every motion token reads zero while it is off,
/// egui's own widgets included. nil sets it from Windows' animation setting.
pub fn set_motion_off(ctx: &Context, off: bool) {
    ctx.data_mut(|d| d.insert_temp(motion_off_id(), off));
    let time = MOTION_FASTER.secs(ctx);
    ctx.all_styles_mut(|s| s.animation_time = time);
}

/// Where a [`glide`] is: it left `from` at `start` for `to`.
#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    start: f64,
}

/// A value that slides to `target` over `motion` along `easing` each time the target
/// changes, from wherever it was; the first frame shows the target. With motion off it
/// jumps.
pub fn glide(ctx: &Context, id: Id, target: f32, motion: Motion, easing: fn(f32) -> f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let secs = motion.secs(ctx);
    let at = |g: Glide| {
        if secs <= 0.0 {
            return g.to;
        }
        let t = ((now - g.start) as f32 / secs).clamp(0.0, 1.0);
        g.from + (g.to - g.from) * easing(t)
    };
    let glide = match ctx.data(|d| d.get_temp::<Glide>(id)) {
        Some(g) if g.to == target => g,
        Some(g) => Glide {
            from: at(g),
            to: target,
            start: now,
        },
        None => Glide {
            from: target,
            to: target,
            start: now,
        },
    };
    ctx.data_mut(|d| d.insert_temp(id, glide));
    let value = at(glide);
    if value != target {
        ctx.request_repaint();
    }
    value
}

/// Fluent's decelerate easing, `cubic-bezier(0, 0, 0, 1)`: what enters comes in fast
/// and settles.
pub fn ease_decelerate(t: f32) -> f32 {
    cubic_bezier([0.0, 0.0], [0.0, 1.0], t)
}

/// Fluent's point-to-point easing, `cubic-bezier(.55, .55, 0, 1)`: what moves from one
/// place on screen to another.
pub fn ease_point(t: f32) -> f32 {
    cubic_bezier([0.55, 0.55], [0.0, 1.0], t)
}

/// A CSS `cubic-bezier(p1, p2)` easing at progress `x`, held between 0 and 1. Its x
/// rises from 0 to 1 when both control points' x lie in that range, so the curve's
/// parameter is found by halving.
fn cubic_bezier(p1: [f32; 2], p2: [f32; 2], x: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let x = x.clamp(0.0, 1.0);
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    // 24 halvings bring the parameter well inside an f32's precision.
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if at(p1[0], p2[0], mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(p1[1], p2[1], (lo + hi) / 2.0)
}

// Fluid sizes: a size that follows the window's width, as the prototype's
// `clamp(min, base + share·width, max)`. Within a size class nothing jumps; the size
// only grows or shrinks with the width, between its ends. Caption, Body and Subtitle
// stay fixed.

/// `base + share × window_width`, held between `min` and `max`.
fn fluid(window_width: f32, min: f32, base: f32, share: f32, max: f32) -> f32 {
    (base + share * window_width).clamp(min, max)
}

/// The space between a page's content and the window's sides.
pub fn gutter(window_width: f32) -> f32 {
    fluid(window_width, 24.0, 4.0, 0.034, 72.0)
}

/// The margin around a library page (everything but Now Playing), under the top bar:
/// the gutter at the sides.
pub fn page_margin(window_width: f32) -> Margin {
    let side = gutter(window_width).round() as i8;
    Margin {
        left: side,
        right: side,
        top: PAGE_TOP_GAP,
        bottom: 0,
    }
}

/// A page's title.
pub fn title_size(window_width: f32) -> f32 {
    fluid(window_width, 28.0, 18.0, 0.014, 40.0)
}

/// The largest title: an album's, an artist's, a playlist's.
pub fn display_size(window_width: f32) -> f32 {
    fluid(window_width, 36.0, 14.0, 0.034, 72.0)
}

/// Settings' side nav at Expanded, and the space between it and the cards (#62).
pub fn settings_nav_width(window_width: f32) -> f32 {
    fluid(window_width, 220.0, 0.0, 0.20, 280.0)
}

pub fn settings_nav_gap(window_width: f32) -> f32 {
    fluid(window_width, 24.0, 0.0, 0.03, 48.0)
}

/// The scan's progress bar in Settings (#62).
pub fn settings_progress_width(window_width: f32) -> f32 {
    fluid(window_width, 120.0, 0.0, 0.18, 220.0)
}

/// The open search field's width.
pub fn search_open_width(window_width: f32) -> f32 {
    fluid(window_width, 220.0, 0.0, 0.26, 320.0)
}

/// The pill's track title and artist.
pub fn player_pill_meta_width(window_width: f32) -> f32 {
    fluid(window_width, 140.0, 0.0, 0.16, 220.0)
}

/// The pill's seek line with its times, in an Expanded window.
pub fn player_pill_seek_width(window_width: f32) -> f32 {
    fluid(window_width, 200.0, 0.0, 0.24, 360.0)
}

/// The pill's seek line in a Medium window, which hides the times.
pub fn player_pill_seek_width_medium(window_width: f32) -> f32 {
    fluid(window_width, 120.0, 0.0, 0.22, 200.0)
}

/// The side a cover tile aims for in a grid.
pub fn tile_size(window_width: f32) -> f32 {
    fluid(window_width, 150.0, 70.0, 0.09, 240.0)
}

/// Space between tiles across a grid, and down it.
pub fn gap_x(window_width: f32) -> f32 {
    fluid(window_width, 16.0, 8.0, 0.012, 32.0)
}

pub fn gap_y(window_width: f32) -> f32 {
    fluid(window_width, 24.0, 12.0, 0.016, 40.0)
}

/// The side of the drawn Mica's noise tile, in texels; it repeats across the window.
const MICA_NOISE_TILE: usize = 128;
/// Where the luminosity layer is brightest, as a share of the window's width, on its
/// top edge; and its reach, as shares of the window's width and height, at which it has
/// faded into the base.
const MICA_GLOW_AT: f32 = 0.2;
const MICA_GLOW_REACH: Vec2 = egui::vec2(0.72, 0.48);
const MICA_GLOW_SEGMENTS: usize = 64;

/// What lies under the window's content (ADR 0001).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowBase {
    /// nil's own Mica, drawn: Linux, older Windows and the snapshot tests.
    #[default]
    Drawn,
    /// The OS's Mica, set on the window through DWM on Windows 11, under the black tint.
    Mica,
}

impl WindowBase {
    /// The colour the window is cleared to before a frame, as eframe takes it.
    pub fn clear_color(self) -> [f32; 4] {
        match self {
            WindowBase::Drawn => WINDOW.to_normalized_gamma_f32(),
            WindowBase::Mica => [0.0; 4],
        }
    }
}

/// Lays the window base over `rect` (ADR 0001). Over real Mica that is only the heavy
/// black tint. Otherwise nil draws its own Mica: the near-black base, a luminosity
/// layer brightest at the top left, and a faint noise.
pub fn paint_window_base(painter: &egui::Painter, rect: egui::Rect, base: WindowBase) {
    use egui::{Mesh, Pos2, Shape, pos2};
    if base == WindowBase::Mica {
        painter.rect_filled(rect, CornerRadius::ZERO, MICA_TINT);
        return;
    }
    painter.rect_filled(rect, CornerRadius::ZERO, WINDOW);

    let centre = pos2(rect.left() + MICA_GLOW_AT * rect.width(), rect.top());
    let reach = MICA_GLOW_REACH * rect.size();
    let mut glow = Mesh::default();
    glow.colored_vertex(centre, MICA_GLOW);
    for i in 0..=MICA_GLOW_SEGMENTS {
        let angle = std::f32::consts::TAU * i as f32 / MICA_GLOW_SEGMENTS as f32;
        let edge = centre + egui::vec2(angle.cos() * reach.x, angle.sin() * reach.y);
        glow.colored_vertex(edge, WINDOW);
        if i > 0 {
            let n = glow.vertices.len() as u32;
            glow.add_triangle(0, n - 2, n - 1);
        }
    }
    painter.add(Shape::mesh(glow));

    let noise = mica_noise(painter.ctx());
    let mut grain = Mesh::with_texture(noise.id());
    let tiles = rect.size() / MICA_NOISE_TILE as f32;
    grain.add_rect_with_uv(
        rect,
        egui::Rect::from_min_max(Pos2::ZERO, tiles.to_pos2()),
        MICA_NOISE,
    );
    painter.add(Shape::mesh(grain));
}

/// The drawn Mica's noise tile, made once per context: white at a random opacity per
/// texel, from a fixed seed so every frame and every snapshot is the same.
fn mica_noise(ctx: &Context) -> egui::TextureHandle {
    let id = Id::unique("mica_noise");
    if let Some(tile) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return tile;
    }
    let mut state: u32 = 0x9E37_79B9;
    let texels = (0..MICA_NOISE_TILE * MICA_NOISE_TILE)
        .map(|_| {
            // xorshift32
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            Color32::from_white_alpha(state.to_le_bytes()[0])
        })
        .collect();
    let tile = ctx.load_texture(
        "mica_noise",
        egui::ColorImage::new([MICA_NOISE_TILE, MICA_NOISE_TILE], texels),
        egui::TextureOptions::NEAREST_REPEAT,
    );
    ctx.data_mut(|d| d.insert_temp(id, tile.clone()));
    tile
}

/// The frame of a popup, such as the device list.
pub fn popup_frame() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(POPUP_RADIUS))
        .inner_margin(POPUP_MARGIN)
        .shadow(SHADOW_FLYOUT)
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

/// The keyboard focus ring round `rect`, whose corners are `radius`.
pub fn paint_focus_ring(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: impl Into<CornerRadius>,
) {
    painter.rect_stroke(
        rect.expand(f32::from(FOCUS_RING_GAP)),
        radius.into() + FOCUS_RING_GAP,
        Stroke::new(FOCUS_RING_WIDTH, FOCUS_RING),
        egui::StrokeKind::Outside,
    );
}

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

/// `target`, eased over `motion` from whatever this `id` showed before.
pub fn animated_color(ctx: &Context, id: Id, target: Color32, motion: Motion) -> Color32 {
    let secs = motion.secs(ctx);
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
    v.faint_bg_color = CARD;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.popup_shadow = SHADOW_FLYOUT;
    v.window_shadow = SHADOW_DIALOG;
    v.selection.bg_fill = SELECTION_GREY;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.hyperlink_color = TEXT;
    v.text_cursor.stroke.color = Color32::WHITE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_2);
    // Buttons and combo boxes: Fluent control fills, lighter on hover, dimmer held
    // down, rounded corners.
    let rounded = CornerRadius::same(WIDGET_RADIUS);
    for (w, fill) in [
        (&mut v.widgets.inactive, RAISED),
        (&mut v.widgets.hovered, RAISED_HOVER),
        (&mut v.widgets.active, PRESSED),
        (&mut v.widgets.open, RAISED_HOVER),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.corner_radius = rounded;
        w.bg_stroke = Stroke::new(1.0, BORDER);
        w.fg_stroke = Stroke::new(1.0, TEXT);
    }
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.button_padding = BUTTON_PADDING;
        // egui's own widgets (combo boxes, collapsing headers) animate on Fluent's
        // fastest step.
        s.animation_time = MOTION_FASTER.0;
        s.interaction.tooltip_delay = TOOLTIP_DELAY;
    });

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

    /// The shapes `paint_window_base` lays on the background for `base`.
    fn window_base_shapes(base: WindowBase) -> Vec<egui::Shape> {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
        let mut output = ctx.run_pass(Default::default(), |ctx| {
            paint_window_base(&ctx.layer_painter(egui::LayerId::background()), rect, base);
        });
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .map(|clipped| clipped.shape)
            .collect()
    }

    /// Over real Mica (ADR 0001) only the heavy black tint is laid, so the OS material
    /// shows through it as a faint shift in brightness.
    #[test]
    fn mica_base_lays_only_the_black_tint() {
        let shapes = window_base_shapes(WindowBase::Mica);
        let [egui::Shape::Rect(tint)] = shapes.as_slice() else {
            panic!("expected one tint rect, got {shapes:?}");
        };
        assert_eq!(tint.fill, Color32::from_rgba_premultiplied(11, 11, 11, 224));
        assert_eq!(tint.rect.size(), egui::vec2(640.0, 480.0));
    }

    /// Real Mica shows only where the window is cleared to transparent; the drawn base
    /// clears opaque, so nothing behind the window shows through it.
    #[test]
    fn only_the_mica_base_clears_to_transparent() {
        assert_eq!(WindowBase::Mica.clear_color(), [0.0; 4]);
        assert_eq!(WindowBase::Drawn.clear_color()[3], 1.0);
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

    /// Worked from the prototype's `clamp(min, a + b·cqi, max)`, one cqi being 1% of
    /// the window's width.
    #[test]
    fn fluid_sizes_follow_the_window_width_between_their_ends() {
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        for (name, size, at_640, at_1280, narrow, wide) in [
            ("gutter", gutter as fn(f32) -> f32, 25.76, 47.52, 24.0, 72.0),
            ("title", title_size, 28.0, 35.92, 28.0, 40.0),
            ("display", display_size, 36.0, 57.52, 36.0, 72.0),
            ("tile", tile_size, 150.0, 185.2, 150.0, 240.0),
            ("gap x", gap_x, 16.0, 23.36, 16.0, 32.0),
            ("gap y", gap_y, 24.0, 32.48, 24.0, 40.0),
            (
                "pill meta",
                player_pill_meta_width,
                140.0,
                204.8,
                140.0,
                220.0,
            ),
            (
                "pill seek",
                player_pill_seek_width,
                200.0,
                307.2,
                200.0,
                360.0,
            ),
            (
                "pill seek, Medium",
                player_pill_seek_width_medium,
                140.8,
                200.0,
                120.0,
                200.0,
            ),
        ] {
            assert!(near(size(640.0), at_640), "{name} at 640: {}", size(640.0));
            assert!(
                near(size(1280.0), at_1280),
                "{name} at 1280: {}",
                size(1280.0)
            );
            assert!(near(size(320.0), narrow), "{name} narrow: {}", size(320.0));
            assert!(near(size(4000.0), wide), "{name} wide: {}", size(4000.0));
        }
    }

    /// Worked by hand from each curve at its parameter t = 0.5: decelerate,
    /// `cubic-bezier(0,0,0,1)`, is at (0.125, 0.5); point, `cubic-bezier(.55,.55,0,1)`,
    /// at (0.33125, 0.70625).
    #[test]
    fn the_easings_follow_their_fluent_curves() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        for (name, ease, x, y) in [
            ("decelerate", ease_decelerate as fn(f32) -> f32, 0.125, 0.5),
            ("point", ease_point, 0.331_25, 0.706_25),
        ] {
            assert!(near(ease(0.0), 0.0), "{name} starts at 0");
            assert!(near(ease(1.0), 1.0), "{name} ends at 1");
            assert!(near(ease(x), y), "{name}({x}) = {}", ease(x));
            assert!(
                near(ease(-1.0), 0.0) && near(ease(2.0), 1.0),
                "{name} holds its ends"
            );
        }
    }

    /// Runs one frame of `ctx` at `time` seconds and returns what `glide` gave.
    fn glide_at(ctx: &Context, time: f64, target: f32) -> f32 {
        let mut value = f32::NAN;
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            value = glide(
                ui.ctx(),
                Id::unique("dot"),
                target,
                MOTION_NORMAL,
                ease_point,
            );
        });
        output.textures_delta.clear();
        value
    }

    #[test]
    fn a_glide_slides_to_a_new_target_and_settles() {
        let ctx = Context::default();
        assert_eq!(
            glide_at(&ctx, 0.0, 10.0),
            10.0,
            "the first frame shows the target"
        );
        let start = glide_at(&ctx, 1.0, 110.0);
        assert!(
            (start - 10.0).abs() < 0.01,
            "it leaves from where it was: {start}"
        );
        let mid = glide_at(&ctx, 1.1, 110.0);
        assert!(mid > 10.0 && mid < 110.0, "{mid}");
        assert_eq!(glide_at(&ctx, 1.3, 110.0), 110.0);
    }

    #[test]
    fn motion_off_makes_every_motion_token_zero_and_a_glide_jump() {
        let ctx = Context::default();
        assert!(!motion_off(&ctx));
        assert_eq!(MOTION_NORMAL.secs(&ctx), 0.250);
        set_motion_off(&ctx, true);
        assert!(motion_off(&ctx));
        for token in [MOTION_FASTER, MOTION_FAST, MOTION_NORMAL, MOTION_SLOW] {
            assert_eq!(token.secs(&ctx), 0.0);
        }
        assert_eq!(ctx.global_style().animation_time, 0.0);
        glide_at(&ctx, 0.0, 10.0);
        assert_eq!(glide_at(&ctx, 0.01, 110.0), 110.0);
        set_motion_off(&ctx, false);
        assert_eq!(MOTION_FAST.secs(&ctx), 0.167);
        assert_eq!(ctx.global_style().animation_time, 0.083);
    }

    #[test]
    fn contrast_matches_wcag() {
        assert!((contrast(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 0.01);
        assert!(contrast(TEXT_3, WINDOW) >= 4.5);
        assert!(contrast(TEXT_2, BAR) >= 4.5);
    }

    /// Home's text on the window's grounds: the base, the glow and tinted Mica.
    #[test]
    fn homes_text_meets_wcag_aa() {
        let grounds = [WINDOW, MICA_GLOW, MICA_UNDER_TINT.blend(MICA_TINT)];
        for fill in grounds {
            for (name, text) in [
                ("title", HOME_TITLE),
                ("by-line", HOME_BY),
                ("times", HOME_TIME),
                ("signal path", HOME_SIGNAL),
                ("see all", HOME_SEE_ALL),
            ] {
                let ratio = contrast(text, fill);
                assert!(ratio >= 4.5, "{name}: {ratio:.2}");
            }
        }
    }

    /// The brightest dark Mica the black tint goes over, with a margin: Fluent's dark
    /// Mica sits near #202020 and shifts only a little with the wallpaper.
    const MICA_UNDER_TINT: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);

    /// WCAG AA for body text, 4.5:1, on every ground text sits on: the base and the
    /// brightest part of its luminosity layer, a hovered or selected row over that,
    /// a popup, the tint over real Mica, and the accent under its own text.
    #[test]
    fn text_on_the_fluent_grounds_meets_wcag_aa() {
        let grounds = [
            ("base", WINDOW),
            ("glow", MICA_GLOW),
            ("hovered row", MICA_GLOW.blend(HOVER)),
            ("selected row", MICA_GLOW.blend(SELECTED)),
            ("pressed", MICA_GLOW.blend(PRESSED)),
            ("popup", SURFACE),
            ("control", MICA_GLOW.blend(RAISED)),
            ("tinted Mica", MICA_UNDER_TINT.blend(MICA_TINT)),
            (
                "selected row on tinted Mica",
                MICA_UNDER_TINT.blend(MICA_TINT).blend(SELECTED),
            ),
            ("dialog", DIALOG),
            ("dialog footer", DIALOG_FOOTER),
            ("open search field", MICA_GLOW.blend(SEARCH_FIELD)),
            (
                "focused search field",
                MICA_GLOW.blend(SEARCH_FIELD_FOCUSED),
            ),
            ("title-bar button under the pointer", WINDOW.blend(HOVER)),
            ("player pill", PLAYER_PILL_FILL),
        ];
        for (ground, fill) in grounds {
            for (level, text) in [("text", TEXT), ("text 2", TEXT_2), ("text 3", TEXT_3)] {
                let ratio = contrast(text, fill);
                assert!(ratio >= 4.5, "{level} on {ground}: {ratio:.2}");
            }
        }
        assert!(contrast(ON_ACCENT, ACCENT) >= 4.5);
        assert!(contrast(ON_ACCENT, ACCENT_HOVER) >= 4.5);
        assert!(contrast(ON_ACCENT, ACCENT_PRESSED) >= 4.5);
        assert!(contrast(ERROR_TEXT, DIALOG) >= 4.5);
        // A suggestion's lines, TEXT over TEXT_2, on the row Up and Down moved to and
        // on a row under the pointer.
        for row in [SUGGESTION_SELECTED, HOVER] {
            for text in [TEXT, TEXT_2] {
                assert!(contrast(text, SURFACE.blend(row)) >= 4.5);
            }
        }
        // A flyout's items are TEXT, or DISABLED when they cannot be chosen.
        assert!(contrast(TEXT, WINDOW.blend(FLYOUT).blend(HOVER)) >= 4.5);
        // A pill button under the pointer turns its glyph TEXT.
        assert!(contrast(TEXT, PLAYER_PILL_FILL.blend(PLAYER_PILL_HOVER)) >= 4.5);
        // A dialog's field holds only typed text.
        assert!(contrast(TEXT, DIALOG.blend(RAISED)) >= 4.5);
        // A plugin page's pills, at rest and under the pointer, and a toggle pill that
        // is on with its "On" chip; its field's placeholder, focused or not.
        assert!(contrast(PROMPT_PILL_TEXT, MICA_GLOW.blend(PROMPT_PILL)) >= 4.5);
        assert!(contrast(PROMPT_PILL_TEXT_HOVER, MICA_GLOW.blend(PROMPT_PILL_HOVER)) >= 4.5);
        for on in [PROMPT_PILL_ON, PROMPT_PILL_ON_HOVER] {
            assert!(contrast(PROMPT_PILL_ON_TEXT, on) >= 4.5);
            assert!(contrast(PROMPT_PILL_ON_TEXT, on.blend(PROMPT_ON_CHIP)) >= 4.5);
        }
        for field in [PROMPT_FIELD, PROMPT_FIELD_FOCUSED] {
            assert!(contrast(TEXT_3, MICA_GLOW.blend(field)) >= 4.5);
        }
        assert!(contrast(PROMPT_SUBMIT_TEXT, PROMPT_SUBMIT_PRESSED) >= 4.5);
    }

    /// File info's text keeps WCAG AA on the dialog.
    #[test]
    fn file_infos_text_meets_wcag_aa() {
        for text in [
            FILE_INFO_TITLE,
            FILE_INFO_SECONDARY,
            FILE_INFO_KEY,
            FILE_INFO_VALUE,
            FILE_INFO_PATH,
        ] {
            assert!(contrast(text, DIALOG) >= 4.5);
        }
    }

    /// The bars move with the clock, and stand still with motion off.
    #[test]
    fn the_playing_bars_move_only_with_motion_on() {
        let ctx = Context::default();
        let heights = |ctx: &Context, clock: f32| {
            (0..PLAYING_BAR_PERIODS.len())
                .map(|bar| playing_bar_scale(ctx, bar, clock))
                .collect::<Vec<_>>()
        };
        assert_ne!(heights(&ctx, 0.0), heights(&ctx, 0.4));
        for h in heights(&ctx, 0.4) {
            assert!((0.25..=0.9).contains(&h), "{h}");
        }
        set_motion_off(&ctx, true);
        assert_eq!(heights(&ctx, 0.0), heights(&ctx, 0.4));
    }

    /// The album page's text keeps WCAG AA on its grounds: the page, its hovered and
    /// pressed Shuffle, and Play's fills.
    #[test]
    fn the_album_pages_text_meets_wcag_aa() {
        for ground in [WINDOW, MICA_GLOW] {
            for text in [ALBUM_META, ALBUM_BY, ALBUM_BY_HOVER, ALBUM_SHUFFLE_TEXT] {
                assert!(contrast(text, ground) >= 4.5);
            }
            for fill in [ALBUM_SHUFFLE_HOVER, ALBUM_SHUFFLE_PRESSED] {
                assert!(contrast(ALBUM_SHUFFLE_TEXT, ground.blend(fill)) >= 4.5);
            }
        }
        for fill in [ALBUM_PLAY_FILL, ALBUM_PLAY_HOVER, ALBUM_PLAY_PRESSED] {
            assert!(contrast(ALBUM_PLAY_TEXT, fill) >= 4.5);
        }
    }

    /// Settings' text keeps WCAG AA on its grounds over black and over the glow: the
    /// cards, a hovered expander header, an expander's rows, the nav's current and hovered
    /// items, the info bar and the error output, and the "On" chips.
    #[test]
    fn the_settings_text_meets_wcag_aa() {
        for base in [WINDOW, MICA_GLOW] {
            let card = base.blend(SETTINGS_CARD_FILL);
            let grounds = [
                ("card", card),
                ("hovered header", card.blend(SETTINGS_CARD_HOVER)),
                ("expander rows", card.blend(SETTINGS_EXPANDER_FILL)),
                ("current nav item", base.blend(SETTINGS_NAV_CURRENT)),
                ("hovered nav item", base.blend(SETTINGS_NAV_HOVER)),
                ("info bar", base.blend(SETTINGS_INFO_FILL)),
                (
                    "error output",
                    card.blend(SETTINGS_EXPANDER_FILL)
                        .blend(SETTINGS_ERROR_FILL),
                ),
            ];
            for (ground, fill) in grounds {
                for (level, text) in [("text", TEXT), ("text 2", TEXT_2)] {
                    let ratio = contrast(text, fill);
                    assert!(ratio >= 4.5, "{level} on {ground}: {ratio:.2}");
                }
            }
            assert!(contrast(SETTINGS_STATUS_CRASHED, card) >= 4.5);
            // The ring is the only mark of a format the device doesn't take: 3:1 as a graphic.
            let rows = card.blend(SETTINGS_EXPANDER_FILL);
            assert!(contrast(SETTINGS_NOT_ACCEPTED, rows) >= 3.0);
        }
        assert!(contrast(SETTINGS_CHIP_ON_TEXT, SETTINGS_CHIP_ON) >= 4.5);
        assert!(contrast(SETTINGS_SWITCH_KNOB_ON, SETTINGS_SWITCH_TRACK_ON) >= 4.5);
    }

    /// The artist page's album column keeps WCAG AA on the page.
    #[test]
    fn the_artist_pages_album_column_meets_wcag_aa() {
        for ground in [WINDOW, MICA_GLOW] {
            assert!(contrast(ARTIST_ALBUM_COLUMN, ground) >= 4.5);
        }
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
    const ICON_CORNER_RADII: [(&str, &str); 2] = [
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

    /// Where `source` casts with `as u8`. A view hands a pill's corners over as
    /// `height / 2.0` to a parameter that takes `impl Into<CornerRadius>`, and colours
    /// are built in the theme, so a view or the shell has no `as u8` at all: a helper
    /// returning `(side / 2.0) as u8` would slip past the radius sites above.
    fn u8_casts(source: &str) -> Vec<String> {
        let mut found = Vec::new();
        each_sequence(source, |seq, _| {
            for (i, t) in seq.iter().enumerate() {
                if is_ident(t, "as") && seq.get(i + 1).is_some_and(|u| is_ident(u, "u8")) {
                    found.push((position(t), "casts with as u8".to_owned()));
                }
            }
        });
        report(found)
    }

    #[test]
    fn u8_casts_are_found_inside_helpers_and_calls() {
        let source = "fn round(side: f32) -> u8 {\n\
                      (side / 2.0) as u8\n\
                      }\n\
                      // as u8 in a comment\n\
                      let s = \"as u8\"; paint_focus_ring(p, r, (W / 2.0) as u8);";
        assert_eq!(
            u8_casts(source),
            vec!["line 2: casts with as u8", "line 5: casts with as u8"]
        );
    }

    #[test]
    fn views_never_cast_to_u8() {
        let found: Vec<String> = ui_sources()
            .iter()
            .flat_map(|(file, source)| {
                u8_casts(source)
                    .into_iter()
                    .map(move |f| format!("{file} {f}"))
            })
            .collect();
        assert!(found.is_empty(), "{found:#?}");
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

    /// The calls that animate, with the argument that gives the time and the one that
    /// gives the easing.
    const MOTION_CALLS: [(&str, Option<usize>, Option<usize>); 5] = [
        ("animate_bool_with_time", Some(2), None),
        ("animate_value_with_time", Some(2), None),
        ("animate_bool_with_time_and_easing", Some(2), Some(3)),
        ("animate_bool_with_easing", None, Some(2)),
        ("animated_color", Some(3), None),
    ];

    /// Where `source` gives an animation a time that is a number, or a constant it
    /// declares itself, or an easing that is not the theme's. Zero (no motion) and a
    /// factor after `/` or `*` (twice a token) stay allowed.
    fn raw_motion(source: &str) -> Vec<String> {
        let declared = declared_consts(source);
        let mut found = Vec::new();
        each_sequence(source, |seq, _| {
            for (i, t) in seq.iter().enumerate() {
                let Some(&(call, time, easing)) =
                    MOTION_CALLS.iter().find(|(c, _, _)| is_ident(t, c))
                else {
                    continue;
                };
                let Some(args) = group(seq.get(i + 1), Delimiter::Parenthesis) else {
                    continue;
                };
                let args = split_commas(&args);
                if let Some(arg) = time.and_then(|n| args.get(n)) {
                    if holds_size(arg) {
                        found.push((position(t), format!("{call}( takes its time as a number")));
                    } else if let Some(name) = bare_const(arg, &declared) {
                        found.push((
                            position(t),
                            format!("{call}( takes its time from {name} in this file"),
                        ));
                    }
                }
                if let Some(arg) = easing.and_then(|n| args.get(n))
                    && arg.iter().any(|t| is_ident(t, "easing"))
                {
                    found.push((
                        position(t),
                        format!("{call}( takes an easing not from the theme"),
                    ));
                }
            }
        });
        report(found)
    }

    #[test]
    fn the_motion_guard_finds_an_animation_time_or_easing_not_from_the_theme() {
        let source = "const FADE: f32 = 0.2;\n\
                      let a = ctx.animate_bool_with_time(id, open, 0.25);\n\
                      let b = ctx.animate_value_with_time(id, x, MOTION_FAST);\n\
                      let c = ui.ctx().animate_bool_with_time(id, on, FADE);\n\
                      let d = animated_color(ctx, id, TEXT, 0.083);\n\
                      let e = theme::animated_color(ctx, id, TEXT, theme::MOTION_FASTER);\n\
                      let f = ctx.animate_bool_with_time_and_easing(id, o, MOTION_NORMAL, ease_point);\n\
                      let g = ctx.animate_bool_with_time_and_easing(id, o, MOTION_SLOW, emath::easing::cubic_out);\n\
                      let h = ctx.animate_value_with_time(id, 4.0, MOTION_SLOW * 2.0);\n\
                      let i = ctx.animate_bool_with_time(id, o, if off { 0.0 } else { MOTION_FAST });\n\
                      let j = ctx.animate_value_with_time(\n    id,\n    x,\n    MOTION_FAST + 0.1,\n);";
        assert_eq!(
            raw_motion(source),
            [
                "line 2: animate_bool_with_time( takes its time as a number",
                "line 4: animate_bool_with_time( takes its time from FADE in this file",
                "line 5: animated_color( takes its time as a number",
                "line 8: animate_bool_with_time_and_easing( takes an easing not from the theme",
                "line 11: animate_value_with_time( takes its time as a number",
            ]
        );
    }

    #[test]
    fn views_and_the_shell_take_every_animation_time_from_the_theme() {
        let found: Vec<String> = ui_sources()
            .into_iter()
            .filter_map(|(file, source)| {
                let raw = raw_motion(&source);
                (!raw.is_empty()).then(|| format!("{file}: {raw:?}"))
            })
            .collect();
        assert!(
            found.is_empty(),
            "an animation's time and easing are motion tokens: take them from the \
             theme (MOTION_*, ease_*), not a number or a view constant.\n{}",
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
