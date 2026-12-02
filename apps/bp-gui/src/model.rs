//! The app model: nil's state and caches, and what every action does to them. It draws
//! nothing and never touches the UI toolkit. The shell (`app`) lays out the views, sends
//! their actions to [`Model::handle`], calls [`Model::poll`] at the start of each frame
//! and [`Model::end_frame`] at its end, fills each moved view from its Data builder, and
//! carries out the [`Effect`]s that come back. The model's fields are its own: the
//! shell reads them only through Data and a few getters.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bp_core::{DeviceId, DeviceInfo};
use bp_engine::home::Home;

use crate::backend::mock_player::Clock;
use crate::backend::{
    Album, AlbumId, DeviceCaps, LibrarySource, PlayerCommand, PlayerHandle, QueueItem, ScanStatus,
    Track,
};
use crate::catalog::Catalog;
use crate::media_session::{self, MediaSession};
use crate::playlists;
use crate::plugin_bridge::{self, BridgeCtx};
use crate::plugins::host::{PluginHost, PluginInfo};
use crate::plugins::panel::{Panel, Place};
use crate::plugins::rpc::{Call, Permission, RpcError};
use crate::prefs::Prefs;
use crate::state::artists::{ArtistTile, artist_tiles};
use crate::state::caps_table::CapTable;
use crate::state::nav::{Nav, Page};
use crate::state::now_playing::{NOTICE_TIME, NowPlaying};
use crate::state::play_queue::{By, QueueUndo};
use crate::state::search::SearchResults;
use crate::state::selection::{ListId, Selection};
use crate::state::spectrum::Spectrum;
use crate::views::album_page::PageAction;
use crate::views::albums::TileAction;
use crate::views::bar::BarAction;
use crate::views::context_menu::{MenuAction, RowAction};
use crate::views::device_list::DeviceListAction;
use crate::views::name_dialog::DialogEvent;
use crate::views::now_playing::NowPlayingAction;
use crate::views::playlists::{PlaylistAction, PlaylistsAction};
use crate::views::search::SearchAction;
use crate::views::settings::SettingsAction;
use crate::views::top_bar::TopBarAction;
use crate::views::track_list::{TrackListAction, TrackRow};

mod album_pages;
mod bar;
mod device_list;
mod frame;
#[cfg(test)]
mod guards;
mod keys;
mod menu_actions;
mod now_playing_page;
mod playlists_page;
mod plugin_page;
mod queue_edits;
mod search_page;
mod settings_page;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
mod top_bar;

pub use keys::Intent;
pub use menu_actions::Origin;

/// What the model is built from.
pub struct Deps {
    pub player: Box<dyn PlayerHandle>,
    pub library: Arc<dyn LibrarySource>,
    /// The player's clock; times in `NowPlaying` are on it.
    pub clock: Arc<dyn Clock>,
    /// `None` = don't persist prefs.
    pub prefs_path: Option<PathBuf>,
    /// Where the `.m3u8` playlists live.
    pub playlists_dir: PathBuf,
    pub pick_folder: Box<dyn FnMut() -> Option<PathBuf>>,
    /// The plugin host, already started with a waker for this window.
    pub plugins: Option<PluginHost>,
    /// Where nil keeps its files, for Settings.
    pub home: Home,
    /// nil's entry in Windows' media session; `None` where there is none.
    pub media: Option<MediaSession>,
}

/// Something the user did, as the model handles it: a view's action, or an intent.
pub enum AppAction {
    /// Opens `page`, remembering the current page's scroll.
    Open(Page),
    Back,
    Forward,
    /// Undoes the last edit, from the bar, Now Playing or the keyboard.
    Undo,
    /// A click or menu choice on a row of `Origin`'s list.
    Row(Origin, RowAction),
    /// A menu choice made on rows of `Origin`'s list.
    Menu(Origin, Vec<usize>, MenuAction),
    /// The Playlists list.
    Playlists(PlaylistsAction),
    /// The open playlist page.
    Playlist(PlaylistAction),
    /// A tile of the album grid.
    AlbumGrid(TileAction),
    /// The open album page.
    AlbumPage(PageAction),
    /// The search page.
    Search(SearchAction),
    /// The name dialog's answer.
    NameDialog(DialogEvent),
    /// The delete confirmation's answer: `true` = delete.
    DeleteDialog(bool),
    /// A shortcut the shell read, which [`Model::takes`] said is the model's.
    Key(Intent),
    /// The Settings page.
    Settings(SettingsAction),
    /// Add music folder on the empty Albums page: the folder picker opens, and the
    /// folder picked is added.
    AddFolder,
    /// An element of the plugin's tab panel was used: `params` is `{id, value?}`.
    PanelEvent {
        plugin: String,
        params: serde_json::Value,
    },
    /// The bar.
    Bar(BarAction),
    /// The top bar.
    TopBar(TopBarAction),
    /// The full-window Now Playing view.
    NowPlaying(NowPlayingAction),
    /// A track list on the plugin's tab panel, with the list's rows.
    PanelTracks(TrackListAction, Vec<TrackRow>),
    /// The bar's device button: the device list opens or closes.
    DeviceButton,
    /// The device list closed itself: a click outside it.
    DeviceListClosed,
    /// A row of the device list.
    DeviceList(DeviceListAction),
}

/// What the shell knows about the screen that an action needs.
#[derive(Debug, Clone, Copy, Default)]
pub struct UiFacts {
    /// The live scroll offset of the current page, kept in history on navigation.
    pub page_scroll: f32,
    /// A track list drag is in progress.
    pub dragging: bool,
    /// A popup, such as a row menu, is open.
    pub popup_open: bool,
    /// A text field has the keyboard.
    pub typing: bool,
    /// The focused widget moves with the arrow keys (a slider, focus moves); the bar's
    /// own controls do not count.
    pub focus_owns_arrows: bool,
}

impl UiFacts {
    /// Nothing on screen that changes what a key does, with the page at the top.
    pub const NONE: UiFacts = UiFacts {
        page_scroll: 0.0,
        dragging: false,
        popup_open: false,
        typing: false,
        focus_owns_arrows: false,
    };
}

/// What the shell does for the model: the work that needs the window or the art cache.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Ends a drag in progress, so its release drops nothing.
    CancelDrag,
    /// Closes every popup, row menus included.
    ClosePopups,
    /// Scrolls the page just opened to this offset on its next frame.
    RestoreScroll(f32),
    /// The album page row to scroll into view on the next frame.
    Reveal(Option<usize>),
    /// The album page was released: its art and backdrop go too.
    ReleasePageArt,
    /// A scan finished: art found missing is looked for again, and the cached art of
    /// albums not in this set is deleted.
    PruneArt(HashSet<AlbumId>),
    /// Puts the keyboard in the search field.
    FocusSearch,
    /// Draws another frame within this delay even if nothing wakes the window.
    RepaintAfter(Duration),
    /// Look up the album's cached thumbnail file for the media session and answer with
    /// [`Model::media_thumbnail`].
    MediaThumbnail(AlbumId),
    /// The plugin's tab panel was replaced: its typed inputs are synced against `old`,
    /// the panel it replaced.
    SyncPanelInputs { plugin: String, old: Option<Panel> },
    /// The plugin's tab panel is gone, and its typed inputs with it.
    DropPanelInputs(String),
}

/// A modal over the app.
pub(crate) enum Dialog {
    /// Save the play queue, or `rows` when set, as a playlist.
    Save {
        ask: NameAsk,
        rows: Option<Vec<TrackRow>>,
    },
    Rename {
        from: String,
        ask: NameAsk,
    },
    Delete {
        name: String,
        error: Option<String>,
    },
    /// Name a new playlist. With `add` set, it is created, those tracks go in, and
    /// the page stays; without, the new playlist opens.
    NewPlaylist {
        ask: NameAsk,
        add: Option<Vec<playlists::Entry>>,
    },
}

/// What a dialog asking for a playlist name shows. The name being typed is the
/// shell's.
pub struct NameAsk {
    pub title: &'static str,
    pub ok: &'static str,
    /// The name the field starts with.
    pub name: String,
    /// Ask before using a name that is taken.
    pub confirm_replace: bool,
    /// Why the last name could not be used.
    pub error: Option<String>,
}

impl NameAsk {
    pub(crate) fn new(
        title: &'static str,
        ok: &'static str,
        name: &str,
        confirm_replace: bool,
    ) -> Self {
        NameAsk {
            title,
            ok,
            name: name.to_owned(),
            confirm_replace,
            error: None,
        }
    }
}

/// The open modal's Data.
pub enum DialogData<'a> {
    Name(&'a NameAsk),
    Delete {
        name: &'a str,
        error: Option<&'a str>,
    },
}

/// The open playlist page: its name and what was read, or why it could not be read.
struct OpenPlaylist {
    name: String,
    /// The page's list, for its selection.
    list: ListId,
    loaded: Result<Loaded, String>,
}

/// A playlist as read: every file row, and the rows the page shows.
struct Loaded {
    /// The file's rows, hidden ones included.
    file: Vec<playlists::Entry>,
    /// The file index of each shown row: `rows[k]` is file row `shown[k]`.
    shown: Vec<usize>,
    /// The rows whose file exists, in file order.
    rows: Vec<TrackRow>,
}

/// The last edit, for Undo.
enum Undo {
    /// A playlist Remove or move: the playlist as read before it and as written.
    Playlist {
        name: String,
        before: Vec<playlists::Entry>,
        after: Vec<playlists::Entry>,
    },
    /// A queue edit.
    Queue(QueueUndo),
}

/// A line the bar shows for a few seconds after an action.
pub(crate) struct Notice {
    pub text: String,
    /// Whether the bar offers Undo beside it.
    pub undo: bool,
    /// Player-clock time it goes away.
    pub until: Duration,
}

pub struct Model {
    player: Box<dyn PlayerHandle>,
    library: Arc<dyn LibrarySource>,
    clock: Arc<dyn Clock>,
    prefs_path: Option<PathBuf>,
    playlists_dir: PathBuf,
    pick_folder: Box<dyn FnMut() -> Option<PathBuf>>,
    plugins: Option<PluginHost>,
    home: Home,
    media: Option<MediaSession>,
    /// What the host reports, read once per frame. With no host, what
    /// [`Model::set_plugin_infos`] set.
    plugin_infos: Vec<PluginInfo>,
    /// The last Settings plugin switch change that could not be saved: (folder, message).
    plugin_error: Option<(String, String)>,
    /// Each plugin's panel, by plugin folder name.
    panels: BTreeMap<String, Panel>,
    /// The panels plugins show in their Settings entry, by plugin folder name. They
    /// hold no inputs, so they keep no state between frames.
    settings_panels: BTreeMap<String, Panel>,
    /// With no plugin host, the answers to plugin calls that came after the call: see
    /// [`Model::take_plugin_replies`].
    unhosted_replies: Vec<Result<serde_json::Value, RpcError>>,
    /// With no plugin host, the Settings plugin actions that would have been applied.
    unhosted_plugin_actions: Vec<SettingsAction>,
    /// With no plugin host, the `panel.event`s that would have been sent: (plugin, params).
    unhosted_panel_events: Vec<(String, serde_json::Value)>,
    /// The player state last announced to plugins with `player.changed`.
    announced: (u8, Option<usize>, usize),
    prefs: Prefs,
    nav: Nav,
    now_playing: NowPlaying,
    scan_status: ScanStatus,
    /// The library's revision when it was last picked up.
    library_revision: u64,
    /// The unreadable files Settings lists: read once per scan, not every frame.
    unreadable: settings_page::Unreadable,
    /// The selected device's capabilities as Settings shows them, made when its Data is.
    caps_table: Option<CapTable>,
    /// Where plugin logs are written, for Settings.
    logs_dir: PathBuf,
    /// The library was changed from the UI; refresh every frame until its scan is
    /// done. A fast scan can finish between frames and leave the status unchanged.
    library_changed: bool,
    /// Albums shown by the grid, and the page (Home, Albums or an artist) they are for.
    grid_albums: Option<(Page, Vec<Album>)>,
    /// The open album page's album and tracks.
    page: Option<(Album, Vec<Track>)>,
    /// Results for the current search, rebuilt when the query or the library changes.
    search: Option<SearchResults>,
    /// Artist tiles, rebuilt after a library change.
    artists: Option<Vec<ArtistTile>>,
    /// Path catalog, rebuilt by `catalog()` when the library's revision moves.
    catalog: Option<Catalog>,
    /// Playlist names, read when the Playlists page opens.
    playlist_names: Option<Vec<String>>,
    /// The open playlist page's rows, read when it opens and after every edit.
    playlist: Option<OpenPlaylist>,
    /// What Undo puts back; one level.
    undo: Option<Undo>,
    /// The queue's rows moved since the frame began: a drag or a row menu on them is
    /// ended before the rows are drawn again.
    queue_rows_moved: bool,
    /// The modal being shown, if any.
    dialog: Option<Dialog>,
    /// The bar's notice for the last playlist edit.
    notice: Option<Notice>,
    /// The album the play queue was started from.
    playing_album: Option<Album>,
    /// The playlist the play queue was started from, while it is still playing.
    playing_playlist: Option<String>,
    devices: Vec<DeviceInfo>,
    selected_device: Option<DeviceId>,
    selected_caps: Option<DeviceCaps>,
    /// The saved device has been looked for in a non-empty list; see `restore_device`.
    device_restored: bool,
    device_list_open: bool,
    /// The full-window now-playing view is shown.
    now_playing_open: bool,
    spectrum: Spectrum,
    /// The selected rows of the list on the current page.
    selection: Selection,
    /// The page the selection belongs to; another page clears it.
    selection_page: Page,
    /// Whether Now Playing was open when the selection was last scoped.
    selection_np: bool,
    /// What the shell told the handler running now.
    facts: UiFacts,
    /// Effects for the shell, collected while an action or a poll runs.
    effects: Vec<Effect>,
    /// The frame's media session snapshot, waiting for the shell's thumbnail answer.
    media_pending: Option<media_session::Snapshot>,
}

impl Model {
    pub fn new(deps: Deps) -> Self {
        let prefs = deps
            .prefs_path
            .as_deref()
            .map(Prefs::load)
            .unwrap_or_default();
        let scan_status = deps.library.scan_status();
        let library_revision = deps.library.revision();
        let mut model = Model {
            player: deps.player,
            library: deps.library,
            clock: deps.clock,
            prefs_path: deps.prefs_path,
            playlists_dir: deps.playlists_dir,
            pick_folder: deps.pick_folder,
            plugins: deps.plugins,
            logs_dir: deps.home.logs_dir(),
            home: deps.home,
            media: deps.media,
            plugin_infos: Vec::new(),
            plugin_error: None,
            panels: BTreeMap::new(),
            settings_panels: BTreeMap::new(),
            unhosted_replies: Vec::new(),
            unhosted_plugin_actions: Vec::new(),
            unhosted_panel_events: Vec::new(),
            announced: plugin_bridge::state_key(&NowPlaying::default()),
            prefs,
            nav: Nav::default(),
            now_playing: NowPlaying::default(),
            scan_status,
            library_revision,
            library_changed: false,
            unreadable: settings_page::Unreadable::none(),
            caps_table: None,
            grid_albums: None,
            page: None,
            search: None,
            artists: None,
            catalog: None,
            playlist_names: None,
            playlist: None,
            undo: None,
            queue_rows_moved: false,
            dialog: None,
            notice: None,
            playing_album: None,
            playing_playlist: None,
            devices: Vec::new(),
            selected_device: None,
            selected_caps: None,
            device_restored: false,
            device_list_open: false,
            now_playing_open: false,
            spectrum: Spectrum::new(),
            selection: Selection::default(),
            selection_page: Page::Home,
            selection_np: false,
            facts: UiFacts::default(),
            effects: Vec::new(),
            media_pending: None,
        };
        model.refresh_devices();
        model.restore_device();
        model
    }

    /// Does what `action` asks; returns what the shell must do for it.
    pub fn handle(&mut self, action: AppAction, facts: UiFacts) -> Vec<Effect> {
        self.facts = facts;
        match action {
            AppAction::Open(page) => self.open(page),
            AppAction::Back => self.back(),
            AppAction::Forward => self.forward(),
            AppAction::Undo => self.undo(),
            AppAction::Row(origin, action) => self.row_action(origin, action),
            AppAction::Menu(origin, rows, action) => self.menu(origin, rows, action),
            AppAction::Playlists(action) => self.playlists_action(action),
            AppAction::Playlist(action) => self.playlist_action(action),
            AppAction::AlbumGrid(action) => self.tile_action(action),
            AppAction::AlbumPage(action) => self.album_page_action(action),
            AppAction::Search(action) => self.search_action(action),
            AppAction::NameDialog(event) => self.name_dialog(event),
            AppAction::DeleteDialog(delete) => self.delete_dialog(delete),
            AppAction::Key(intent) => self.key(intent),
            AppAction::Settings(action) => self.settings_action(action),
            AppAction::AddFolder => self.add_folder(),
            AppAction::PanelEvent { plugin, params } => {
                self.panel_event(&plugin, Place::Tab, params);
            }
            AppAction::TopBar(action) => self.top_bar_action(action),
            AppAction::Bar(action) => self.bar_action(action),
            AppAction::NowPlaying(action) => self.now_playing_action(action),
            AppAction::PanelTracks(action, rows) => self.panel_tracks(action, rows),
            AppAction::DeviceButton => self.device_button(),
            AppAction::DeviceListClosed => self.device_list_open = false,
            AppAction::DeviceList(action) => self.device_list_action(action),
        }
        std::mem::take(&mut self.effects)
    }

    pub fn nav(&self) -> &Nav {
        &self.nav
    }

    pub fn now_playing(&self) -> &NowPlaying {
        &self.now_playing
    }

    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    pub fn now_playing_open(&self) -> bool {
        self.now_playing_open
    }

    pub fn prefs(&self) -> &Prefs {
        &self.prefs
    }

    pub fn spectrum(&self) -> &Spectrum {
        &self.spectrum
    }

    /// The panels plugins have set, by plugin folder name.
    pub fn panels(&self) -> &BTreeMap<String, Panel> {
        &self.panels
    }

    /// The panels plugins show in Settings, by plugin folder name.
    pub fn settings_panels(&self) -> &BTreeMap<String, Panel> {
        &self.settings_panels
    }

    /// The plugins the host knows, as read this frame.
    pub fn plugin_infos(&self) -> &[PluginInfo] {
        &self.plugin_infos
    }

    /// Stops every plugin; nil is closing.
    pub fn shut_down_plugins(&mut self) {
        if let Some(host) = self.plugins.take() {
            host.shutdown_all();
        }
    }

    /// The library's path catalog, rebuilt first if a scan changed the library.
    pub(crate) fn catalog(&mut self) -> &Catalog {
        let rev = self.library.revision();
        if self.catalog.as_ref().is_none_or(|c| c.revision() != rev) {
            self.catalog = Some(Catalog::build(self.library.as_ref()));
        }
        self.catalog.as_ref().expect("just built")
    }

    /// The library album of the file at `path`, if the library has it.
    pub(crate) fn album_of(&mut self, path: &Path) -> Option<Album> {
        let id = self.catalog().get(path)?.album_id;
        self.library.album(id)
    }

    /// The album of the queue entry that is playing or paused.
    pub(crate) fn playing_track_album(&mut self) -> Option<Album> {
        let path = self.now_playing.current_item()?.path.clone();
        self.album_of(&path)
    }

    /// The artist tiles, built first after a library change.
    pub(crate) fn artist_tiles(&mut self) -> &[ArtistTile] {
        self.artists
            .get_or_insert_with(|| artist_tiles(&*self.library))
    }

    /// Shows `text` on the bar for `NOTICE_TIME`.
    fn notify(&mut self, text: String, undo: bool) {
        let until = self.clock.now() + NOTICE_TIME;
        self.notice = Some(Notice { text, undo, until });
    }

    /// Forgets the undo, and the Undo button with it.
    fn drop_undo(&mut self) {
        self.undo = None;
        if let Some(n) = &mut self.notice {
            n.undo = false;
        }
    }

    /// Forgets the undo if it is for a queue edit.
    fn drop_queue_undo(&mut self) {
        if matches!(self.undo, Some(Undo::Queue { .. })) {
            self.drop_undo();
        }
    }

    /// Leaves Now Playing; a queue edit can no longer be undone.
    pub(crate) fn close_now_playing(&mut self) {
        self.now_playing_open = false;
        self.drop_queue_undo();
    }

    /// Undoes the last edit: a playlist Remove or move while its playlist is the open page,
    /// or a queue edit while Now Playing is open.
    fn undo(&mut self) {
        match &self.undo {
            Some(Undo::Playlist { name, .. }) => {
                if !matches!(self.nav.current(), Page::Playlist(open) if open == name) {
                    return;
                }
            }
            Some(Undo::Queue { .. }) => {
                if self.now_playing_open {
                    self.undo_queue();
                }
                return;
            }
            None => return,
        }
        let Some(Undo::Playlist {
            name,
            before,
            after,
        }) = self.undo.take()
        else {
            return;
        };
        let result = playlists::restore(&self.playlists_dir, &name, &after, &before);
        self.reload_playlist();
        match result {
            Ok(()) => self.notice = None,
            Err(e) => self.notify(e.to_string(), false),
        }
    }

    /// The names of the saved playlists, read once until something changes them.
    pub(crate) fn playlist_names(&mut self) -> &[String] {
        self.playlist_names
            .get_or_insert_with(|| playlists::list(&self.playlists_dir).unwrap_or_default())
    }

    /// Readies what a page's row menus offer: the playlist names are read if they are
    /// not yet, for [`Model::menu_playlists`]. Answers whether a device is ready to play.
    pub(crate) fn ready_row_menus(&mut self) -> bool {
        self.playlist_names();
        self.device_ready()
    }

    /// The playlist names a row menu offers, as [`Model::ready_row_menus`] read them.
    pub(crate) fn menu_playlists(&self) -> &[String] {
        self.playlist_names.as_deref().unwrap_or_default()
    }

    /// Forgets what the Playlists pages read, so they read the folder again; a page
    /// opened next reads its file then.
    pub(crate) fn forget_playlists(&mut self) {
        self.playlist_names = None;
        self.playlist = None;
    }

    /// Forgets the open playlist page's rows; it reads its file again when next shown.
    pub(crate) fn forget_open_playlist(&mut self) {
        self.playlist = None;
    }

    /// The playlist lines for `rows`.
    pub(crate) fn rows_entries(&mut self, rows: &[TrackRow]) -> Vec<playlists::Entry> {
        let catalog = self.catalog();
        rows.iter()
            .map(|r| match catalog.get(&r.path) {
                Some(t) => playlists::entry_for(t),
                None => playlists::Entry {
                    path: r.path.clone(),
                    title: Some(r.title.clone()),
                    artist: (!r.artist.is_empty()).then(|| r.artist.clone()),
                    duration_s: r.duration_s.map(|s| s as u64),
                },
            })
            .collect()
    }

    /// The playlist lines for the play queue.
    pub(crate) fn queue_entries(&mut self) -> Vec<playlists::Entry> {
        let queue = self.now_playing.queue().to_vec();
        self.item_entries(queue)
    }

    /// Playlist lines for queue items: the library's data where it knows the file.
    fn item_entries(&mut self, items: Vec<QueueItem>) -> Vec<playlists::Entry> {
        let catalog = self.catalog();
        items
            .into_iter()
            .map(|item| match catalog.get(&item.path) {
                Some(t) => playlists::entry_for(t),
                None => playlists::Entry {
                    duration_s: (!item.duration.is_zero()).then_some(item.duration.as_secs()),
                    path: item.path,
                    title: Some(item.title),
                    artist: None,
                },
            })
            .collect()
    }

    /// Plays `rows` from the first playable one at or after `from`.
    /// Returns whether a Play was sent.
    pub(crate) fn play_rows(&mut self, rows: &[TrackRow], from: usize) -> bool {
        let Some(first) = (from..rows.len()).find(|&i| !rows[i].missing) else {
            return false;
        };
        let start = rows[..first].iter().filter(|r| !r.missing).count();
        let items = rows_to_items(rows, self.catalog());
        self.playing_album = None;
        self.send(PlayerCommand::Play { items, start });
        true
    }

    /// Plays a playlist's shown `rows` from `from`, and remembers which playlist it is.
    fn play_playlist_rows(&mut self, name: &str, rows: &[TrackRow], from: usize) {
        if self.play_rows(rows, from) {
            self.playing_playlist = Some(name.to_owned());
        }
    }

    pub(crate) fn queue_rows(&mut self, rows: &[TrackRow]) {
        let items = rows_to_items(rows, self.catalog());
        if !items.is_empty() {
            self.send(PlayerCommand::Append { items });
        }
    }

    /// Prepares every command before sending it to the player.
    pub fn send(&mut self, cmd: PlayerCommand) {
        let mut prepared = self.now_playing.prepare_command(cmd);
        let effects = std::mem::take(&mut prepared.effects);
        self.apply_queue_effects(effects);
        if prepared.starts_queue || matches!(prepared.command, PlayerCommand::Stop) {
            self.playing_playlist = None;
        }
        // A new queue starts: the old rows' indices mean nothing now.
        if prepared.starts_queue {
            self.clear_queue_selection();
        }
        self.player.send(prepared.command);
    }

    /// Drops the selection if it is in the queue, whose row indices just changed. A drag
    /// or a row menu on the old rows goes too, see [`Model::end_queue_gestures`].
    fn clear_queue_selection(&mut self) {
        self.queue_rows_moved = true;
        if self.selection.list() == Some(&ListId::Queue) {
            self.selection.clear();
        }
    }

    /// Ends a queue drag and closes a queue row's menu once the rows moved under them:
    /// the drop or the menu choice would act on rows that now hold other tracks.
    fn end_queue_gestures(&mut self) {
        if std::mem::take(&mut self.queue_rows_moved) && self.now_playing_open {
            self.effects.push(Effect::CancelDrag);
            // In Now Playing the only menus are the queue rows'.
            self.effects.push(Effect::ClosePopups);
        }
    }

    /// A selected output device that is in the device list.
    pub(crate) fn device_ready(&self) -> bool {
        self.selected_device
            .as_ref()
            .is_some_and(|id| self.devices.iter().any(|d| &d.id == id))
    }

    /// Answers one plugin call, `by`; the player command it asks for is sent here. None
    /// when the answer comes later: a queue edit is answered when the engine has.
    pub(crate) fn answer_call(
        &mut self,
        call: Call,
        by: By,
    ) -> Option<Result<serde_json::Value, RpcError>> {
        if matches!(
            call,
            Call::PlayerRemove { .. } | Call::PlayerMove { .. } | Call::PlayerClearUpcoming
        ) {
            return self.plugin_edit(&call, by);
        }
        self.catalog();
        let ctx = BridgeCtx {
            catalog: self.catalog.as_ref().expect("just built"),
            np: &self.now_playing,
            folders: self.library.folders(),
            playlists_dir: &self.playlists_dir,
            device_ready: self.device_ready(),
        };
        let touched = match &call {
            Call::PlaylistsSave { name, .. } | Call::PlaylistsAdd { name, .. } => {
                Some(name.clone())
            }
            _ => None,
        };
        let (result, cmd) = plugin_bridge::answer(call, &ctx);
        if let Some(cmd) = cmd {
            self.send(cmd);
        }
        if let (Some(name), true) = (touched, result.is_ok()) {
            self.playlist_names = None;
            // The plugin may have changed what Undo would put back.
            self.drop_undo();
            // The open page re-reads, and its selection goes with the old rows.
            if self.playlist.as_ref().is_some_and(|p| p.name == name) {
                self.reload_playlist();
            }
        }
        Some(result)
    }

    /// Sends the answer to the plugin call `by` that came after the call. With no host it
    /// is kept for [`Model::take_plugin_replies`].
    pub(crate) fn reply(&mut self, by: &By, result: Result<serde_json::Value, RpcError>) {
        let By::Plugin { plugin, id } = by else {
            return;
        };
        match &self.plugins {
            Some(host) => host.reply(plugin, id.clone(), result),
            None => self.unhosted_replies.push(result),
        }
    }

    /// Answers a plugin call as if a plugin had sent it. For tests that run without a host.
    /// A queue edit is answered later: this returns `Ok(Value::Null)` for it; see
    /// [`Model::take_plugin_replies`]. Test-only: with a host attached, its deferred
    /// replies have no route (`plugin: ""`).
    pub(crate) fn answer_plugin_call(&mut self, call: Call) -> Result<serde_json::Value, RpcError> {
        let by = By::Plugin {
            plugin: String::new(),
            id: serde_json::Value::Null,
        };
        self.answer_call(call, by)
            .unwrap_or(Ok(serde_json::Value::Null))
    }

    /// With no plugin host, the answers to queue edits made with
    /// [`Model::answer_plugin_call`] that came since the last call, in the order they came.
    pub(crate) fn take_plugin_replies(&mut self) -> Vec<Result<serde_json::Value, RpcError>> {
        std::mem::take(&mut self.unhosted_replies)
    }

    /// Tells the plugin its panel's element `params.id` was used. Events from the
    /// settings panel say so with `"place": "settings"`. With no host the event is kept
    /// for [`Model::unhosted_panel_events`].
    pub(crate) fn panel_event(
        &mut self,
        plugin: &str,
        place: Place,
        mut params: serde_json::Value,
    ) {
        if place == Place::Settings {
            params["place"] = "settings".into();
        }
        match &self.plugins {
            Some(host) => host.notify(plugin, "panel.event", params),
            None => self.unhosted_panel_events.push((plugin.to_owned(), params)),
        }
    }

    /// With no plugin host, the `panel.event`s that would have been sent: (plugin, params).
    pub(crate) fn unhosted_panel_events(&self) -> &[(String, serde_json::Value)] {
        &self.unhosted_panel_events
    }

    /// With no plugin host, the Settings plugin actions that would have been applied.
    pub(crate) fn unhosted_plugin_actions(&self) -> &[SettingsAction] {
        &self.unhosted_plugin_actions
    }

    /// The tab label for a plugin: its title or name, or its folder name when the host
    /// does not know it.
    pub(crate) fn plugin_label(&self, plugin: &str) -> String {
        self.plugin_infos
            .iter()
            .find(|i| i.folder == plugin)
            .and_then(|i| i.manifest.as_ref())
            .map_or_else(|| plugin.to_owned(), |m| m.label().to_owned())
    }

    /// Test hook: the plugins Settings lists when there is no host.
    pub(crate) fn set_plugin_infos(&mut self, infos: Vec<PluginInfo>) {
        self.plugin_infos = infos;
    }

    /// Sends `player.changed` to the plugins granted `playback` when the player's
    /// state moved since the last one. Called once at the end of a frame, so a frame
    /// sends at most one however many events and commands it saw.
    pub(crate) fn announce_player(&mut self) {
        let key = plugin_bridge::state_key(&self.now_playing);
        if key == self.announced {
            return;
        }
        self.announced = key;
        let Some(host) = &self.plugins else { return };
        let params = plugin_bridge::changed_params(&self.now_playing);
        for info in &self.plugin_infos {
            if host.granted(&info.folder, Permission::Playback) {
                host.notify(&info.folder, "player.changed", params.clone());
            }
        }
    }

    /// Runs the presses from Windows' media session as the bar's buttons would.
    fn media_presses(&mut self) {
        let Some(media) = &self.media else { return };
        for button in media.presses() {
            if let Some(cmd) = media_session::command(button, &self.now_playing) {
                self.transport(cmd);
            }
        }
    }

    /// Pause/resume, or start the open album page when nothing is loaded.
    pub(crate) fn play_pause(&mut self) {
        let np = &self.now_playing;
        if np.active_index().is_some() {
            let cmd = if np.paused {
                PlayerCommand::Resume
            } else {
                PlayerCommand::Pause
            };
            self.send(cmd);
        } else if let Page::Album { .. } = *self.nav.current()
            && let Some((album, tracks)) = self.page.clone()
        {
            // From the first selected track, if any.
            let shown: Vec<usize> = (0..tracks.len()).collect();
            let start = self
                .selection
                .rows(&ListId::Album(album.id), &shown)
                .first()
                .copied()
                .unwrap_or(0);
            self.play_album(album, &tracks, start);
        }
    }

    /// Sends a command that needs a loaded track; dropped otherwise.
    pub(crate) fn transport(&mut self, cmd: PlayerCommand) {
        if self.now_playing.active_index().is_some() {
            self.send(cmd);
        }
    }

    pub(crate) fn play_album(&mut self, album: Album, tracks: &[Track], start: usize) {
        let items = album_items(tracks);
        self.playing_album = Some(album);
        self.send(PlayerCommand::Play { items, start });
    }

    fn back(&mut self) {
        self.forget_playlists();
        if self.nav.back(self.facts.page_scroll) {
            self.effects.push(Effect::RestoreScroll(self.nav.scroll()));
        }
    }

    fn forward(&mut self) {
        self.forget_playlists();
        if self.nav.forward(self.facts.page_scroll) {
            self.effects.push(Effect::RestoreScroll(self.nav.scroll()));
        }
    }

    /// Opens `page`, remembering the current page's scroll.
    fn open(&mut self, page: Page) {
        self.forget_playlists();
        self.nav.open(page, self.facts.page_scroll);
        self.effects.push(Effect::RestoreScroll(self.nav.scroll()));
    }

    /// Re-reads the device list, the selection and the selected device's capabilities.
    pub(crate) fn refresh_devices(&mut self) {
        let (devices, selected) = self.player.devices();
        self.selected_caps = selected.as_ref().and_then(|id| self.player.device_caps(id));
        self.devices = devices;
        self.selected_device = selected;
    }

    /// Selects the device saved in prefs, once, when it first appears in the list. The
    /// real engine publishes its list after startup, so this also runs on
    /// `DevicesChanged`; the flag stops a stale one from undoing the user's choice.
    pub(crate) fn restore_device(&mut self) {
        if self.device_restored {
            return;
        }
        let Some(id) = self.prefs.device.clone().map(DeviceId) else {
            return;
        };
        if !self.devices.iter().any(|d| d.id == id) {
            return;
        }
        self.device_restored = true;
        if self.selected_device.as_ref() != Some(&id) {
            self.send(PlayerCommand::SelectDevice { id });
            self.refresh_devices();
        }
    }

    pub(crate) fn select_device(&mut self, id: DeviceId) {
        if !self.devices.iter().any(|d| d.id == id) {
            return;
        }
        self.prefs.device = Some(id.0.clone());
        self.save_prefs();
        self.send(PlayerCommand::SelectDevice { id });
        self.refresh_devices();
    }

    /// The selected device's display name.
    pub(crate) fn selected_name(&self) -> Option<&str> {
        let id = self.selected_device.as_ref()?;
        let device = self.devices.iter().find(|d| &d.id == id)?;
        Some(&device.name)
    }

    fn save_prefs(&self) {
        if let Some(path) = &self.prefs_path {
            let _ = self.prefs.save(path);
        }
    }
}

/// The queue items for the playable rows of a playlist. Rows whose file is missing are
/// skipped. A file the library does not know still plays, titled by its file name.
fn rows_to_items(rows: &[TrackRow], catalog: &Catalog) -> Vec<QueueItem> {
    rows.iter()
        .filter(|r| !r.missing)
        .map(|r| match catalog.get(&r.path) {
            Some(t) => t.item.clone(),
            None => unlisted_item(r),
        })
        .collect()
}

/// The queue items for an album's tracks, in the order given (disc, then track).
fn album_items(tracks: &[Track]) -> Vec<QueueItem> {
    tracks
        .iter()
        .map(|t| QueueItem {
            path: t.path.clone(),
            source: t.source,
            duration: t.duration,
            title: t.title.clone(),
        })
        .collect()
}

/// A queue item for a playlist row outside the library; its format is read from the
/// file, and its length falls back to the playlist's.
fn unlisted_item(row: &TrackRow) -> QueueItem {
    let mut item = unlisted_path_item(&row.path);
    if item.duration.is_zero()
        && let Some(s) = row.duration_s
    {
        item.duration = Duration::from_secs_f64(s);
    }
    item
}

/// A queue item for a file outside the library, titled by its file name; its format
/// and length are read from the file.
fn unlisted_path_item(path: &Path) -> QueueItem {
    let probed = bp_decode::open(path).ok();
    let source = probed.as_ref().map_or(
        bp_core::SourceFormat {
            codec: bp_core::Codec::Flac,
            sample_rate: 44_100,
            channels: 2,
            kind: bp_core::SourceKind::Pcm {
                bits: 16,
                float: false,
            },
        },
        |s| s.format(),
    );
    let duration = probed.and_then(|s| s.duration()).unwrap_or(Duration::ZERO);
    QueueItem {
        path: path.to_path_buf(),
        source,
        duration,
        title: path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}
