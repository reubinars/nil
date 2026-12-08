//! The shell over the app model: draws the pages, sends their actions to the model,
//! applies its effects, and keeps what only drawing needs.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use bp_engine::home::Home;
use egui::{Frame, Key, Modifiers, PointerButton, Popup, PopupCloseBehavior, RectAlign, Ui};

use crate::art::ArtLoader;
use crate::backend::mock_player::Clock;
use crate::backend::{LibrarySource, PlayerCommand, PlayerHandle};
use crate::media_session::MediaSession;
use crate::model::{self, AppAction, DialogData, Effect, Intent, Model, UiFacts};
use crate::plugins::host::{PluginHost, PluginInfo};
use crate::plugins::panel::Panel;
use crate::plugins::rpc::{Call, RpcError};
use crate::prefs::Prefs;
use crate::state::nav::{Nav, Page};
use crate::state::now_playing::NowPlaying;
use crate::state::selection::Selection;
use crate::state::spectrum::Spectrum;
use crate::theme;
use crate::views::album_page;
use crate::views::artist_page;
use crate::views::bar;
use crate::views::cover_flight;
use crate::views::device_list;
use crate::views::file_info;
use crate::views::home as home_view;
use crate::views::name_dialog::NameDialog;
use crate::views::now_playing as now_playing_view;
use crate::views::panel::{self as panel_view, PanelAction, PanelState};
use crate::views::playlists as playlists_view;
use crate::views::search as search_view;
use crate::views::settings::{self, SettingsAction};
use crate::views::suggestions::{self, SuggestionsAction};
use crate::views::toast::{self as toast_view, ToastAction};
use crate::views::top_bar::{self, TopBarAction};
use crate::views::track_list;
use crate::views::{albums, artists};

const TOP_BAR_HEIGHT: f32 = 48.0;
const ART_WORKERS: usize = 2;
/// Arrow-key seek step.
const SEEK_STEP: Duration = Duration::from_secs(10);

pub struct Deps {
    pub player: Box<dyn PlayerHandle>,
    pub library: Arc<dyn LibrarySource>,
    /// The player's clock; times in `NowPlaying` are on it.
    pub clock: Arc<dyn Clock>,
    /// `None` = don't persist prefs.
    pub prefs_path: Option<PathBuf>,
    pub thumbs_dir: PathBuf,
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

pub struct BpApp {
    model: Model,
    /// The window's context, for the effects that act on it.
    ctx: egui::Context,
    art: ArtLoader,
    grid_scroll: f32,
    /// Grid scroll to apply on the next grid frame (after leaving an album page).
    restore_scroll: Option<f32>,
    /// A text field had focus at the end of the last frame. egui drops focus on
    /// `Esc` before the frame runs, so the current focus alone misses that key.
    typing: bool,
    /// The search field had focus at the end of the last frame, for the same reason.
    search_focused: bool,
    /// The bar's focusable controls, from the last frame.
    bar_controls: Vec<egui::Id>,
    /// An album page row to scroll into view on the next frame.
    reveal: Option<usize>,
    /// The name field of the model's open name dialog.
    name_dialog: Option<NameDialog>,
    /// What each open panel keeps between frames, by plugin folder name.
    panel_states: HashMap<String, PanelState>,
    query: String,
    /// What lies under the content: the drawn Mica unless the window has real Mica.
    window_base: theme::WindowBase,
    /// The motion setting last given to the theme, so a change is applied once.
    motion_applied: Option<bool>,
}

impl BpApp {
    pub fn new(ctx: &egui::Context, deps: Deps) -> Self {
        theme::apply(ctx);
        egui_extras::install_image_loaders(ctx);
        let waker = {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        deps.player.set_waker(Box::new(waker.clone()));
        deps.library.set_waker(Box::new(waker.clone()));
        let art = ArtLoader::new(
            deps.library.clone(),
            deps.thumbs_dir,
            ART_WORKERS,
            Arc::new(waker),
        );
        BpApp {
            model: Model::new(model::Deps {
                player: deps.player,
                library: deps.library,
                clock: deps.clock,
                prefs_path: deps.prefs_path,
                playlists_dir: deps.playlists_dir,
                pick_folder: deps.pick_folder,
                plugins: deps.plugins,
                home: deps.home,
                media: deps.media,
            }),
            ctx: ctx.clone(),
            art,
            grid_scroll: 0.0,
            restore_scroll: None,
            typing: false,
            search_focused: false,
            bar_controls: Vec::new(),
            reveal: None,
            name_dialog: None,
            panel_states: HashMap::new(),
            query: String::new(),
            window_base: theme::WindowBase::Drawn,
            motion_applied: None,
        }
    }

    /// Sends `action` to the model and applies what it asks of the window.
    fn handle(&mut self, action: AppAction) {
        let facts = self.facts();
        let page = self.model.nav().current().clone();
        let effects = self.model.handle(action, facts);
        self.apply(effects);
        self.after_nav(&page);
    }

    /// Lets the views know the window moved on from `page`, if it did.
    fn after_nav(&self, page: &Page) {
        if self.model.nav().current() != page {
            cover_flight::navigated(&self.ctx);
        }
    }

    fn apply(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::CancelDrag => track_list::cancel_drag(&self.ctx),
                Effect::ClosePopups => Popup::close_all(&self.ctx),
                Effect::RestoreScroll(scroll) => self.restore_scroll = Some(scroll),
                Effect::Reveal(row) => self.reveal = row,
                Effect::ReleasePageArt => self.art.release_page(),
                Effect::PruneArt(keep) => {
                    self.art.forget_missing();
                    self.art.prune(keep);
                }
                Effect::FocusSearch => {
                    self.ctx
                        .memory_mut(|m| m.request_focus(top_bar::search_id()));
                }
                Effect::RepaintAfter(delay) => self.ctx.request_repaint_after(delay),
                Effect::MediaThumbnail(album) => {
                    let file = self.art.thumb_file(&self.ctx, album);
                    self.model.media_thumbnail(file);
                }
                Effect::SyncPanelInputs { plugin, old } => {
                    if let Some(panel) = self.model.panels().get(&plugin) {
                        let state = self.panel_states.entry(plugin).or_default();
                        state.sync(old.as_ref(), panel);
                    }
                }
                Effect::DropPanelInputs(plugin) => {
                    self.panel_states.remove(&plugin);
                }
            }
        }
    }

    fn open(&mut self, page: Page) {
        self.handle(AppAction::Open(page));
    }

    pub fn nav(&self) -> &Nav {
        self.model.nav()
    }

    pub fn now_playing(&self) -> &NowPlaying {
        self.model.now_playing()
    }

    pub fn selection(&self) -> &Selection {
        self.model.selection()
    }

    /// The panels plugins have set, by plugin folder name.
    pub fn panels(&self) -> &BTreeMap<String, Panel> {
        self.model.panels()
    }

    /// The panels plugins show in Settings, by plugin folder name.
    pub fn settings_panels(&self) -> &BTreeMap<String, Panel> {
        self.model.settings_panels()
    }

    /// The player pill floats over the foot of the page; pages run underneath it.
    fn floating_bar(&mut self, ctx: &egui::Context, screen: egui::Rect) {
        let bar = bar::rect(&self.model.bar_data(), screen);
        egui::Area::new(egui::Id::unique("floating_bar"))
            .order(egui::Order::Middle)
            .fixed_pos(bar.min)
            .constrain(false)
            .show(ctx, |ui| {
                ui.set_min_size(bar.size());
                ui.set_max_size(bar.size());
                self.bar(ui);
            });
    }

    pub fn spectrum(&self) -> &Spectrum {
        self.model.spectrum()
    }

    pub fn now_playing_open(&self) -> bool {
        self.model.now_playing_open()
    }

    pub fn prefs(&self) -> &Prefs {
        self.model.prefs()
    }

    /// Prepares every command before sending it to the player.
    pub fn send(&mut self, cmd: PlayerCommand) {
        self.model.send(cmd);
    }

    /// Answers a plugin call as if a plugin had sent it. For tests that run without a host.
    /// A queue edit is answered later: this returns `Ok(Value::Null)` for it; see
    /// [`BpApp::take_plugin_replies`]. Test-only: with a host attached, its deferred
    /// replies have no route (`plugin: ""`).
    #[doc(hidden)]
    pub fn answer_plugin_call(&mut self, call: Call) -> Result<serde_json::Value, RpcError> {
        self.model.answer_plugin_call(call)
    }

    /// With no plugin host, the answers to queue edits made with
    /// [`BpApp::answer_plugin_call`] that came since the last call, in the order they came.
    #[doc(hidden)]
    pub fn take_plugin_replies(&mut self) -> Vec<Result<serde_json::Value, RpcError>> {
        self.model.take_plugin_replies()
    }

    /// Shows `panel` as the plugin's tab. Public for tests that run without a host.
    #[doc(hidden)]
    pub fn set_panel(&mut self, plugin: String, panel: Panel) {
        let effects = self.model.set_panel(plugin, panel);
        self.apply(effects);
    }

    /// Shows `panel` in the plugin's Settings entry, or removes it. Public for tests
    /// that run without a host.
    #[doc(hidden)]
    pub fn set_settings_panel(&mut self, plugin: String, panel: Option<Panel>) {
        self.model.set_settings_panel(plugin, panel);
    }

    /// The plugin's panel is gone: its tab and pages go with it.
    #[doc(hidden)]
    pub fn remove_panel(&mut self, plugin: &str) {
        let effects = self.model.remove_panel(plugin);
        self.apply(effects);
    }

    /// Sets what lies under the content: `Mica` once the window has real Mica.
    pub fn set_window_base(&mut self, base: theme::WindowBase) {
        self.window_base = base;
    }

    /// Windows' animation setting: `true` when animations are off. The Animation
    /// effects switch in Settings overrides it.
    pub fn set_system_motion_off(&mut self, off: bool) {
        self.model.set_system_motion_off(off);
    }

    /// Test hook: the plugins Settings lists when there is no host.
    #[doc(hidden)]
    pub fn set_plugin_infos(&mut self, infos: Vec<PluginInfo>) {
        self.model.set_plugin_infos(infos);
    }

    /// With no plugin host, the Settings plugin actions that would have been applied.
    #[doc(hidden)]
    pub fn plugin_actions(&self) -> &[SettingsAction] {
        self.model.unhosted_plugin_actions()
    }

    /// With no plugin host, the `panel.event`s that would have been sent: (plugin, params).
    #[doc(hidden)]
    pub fn sent_panel_events(&self) -> &[(String, serde_json::Value)] {
        self.model.unhosted_panel_events()
    }

    /// The whole frame.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.ctx = ctx.clone();
        self.model.set_window_width(ctx.content_rect().width());
        let page = self.model.nav().current().clone();
        let effects = self.model.poll(std::time::Instant::now());
        self.apply(effects);
        self.after_nav(&page);
        let motion_off = self.model.motion_off();
        if self.motion_applied != Some(motion_off) {
            theme::set_motion_off(&ctx, motion_off);
            self.motion_applied = Some(motion_off);
        }
        // A pending "turn on" confirmation for a plugin that is gone or cannot load is
        // dropped.
        settings::forget_stale_confirm(&ctx, self.model.plugin_infos());
        self.keyboard(&ctx);
        theme::paint_window_base(
            &ctx.layer_painter(egui::LayerId::background()),
            ctx.content_rect(),
            self.window_base,
        );

        let mut now_playing = None;
        let screen = ctx.content_rect();
        // The toasts sit above the pill, or above the window's foot in Now Playing.
        let mut toast_foot = screen.bottom() - bar::COVERED;
        if let Some(data) = self.model.now_playing_data() {
            toast_foot = screen.bottom();
            let art = &mut self.art;
            egui::CentralPanel::no_frame()
                .frame(Frame::new())
                .show(ui, |ui| {
                    now_playing = now_playing_view::show(ui, &data, art)
                });
        } else {
            let screen = ui.max_rect();
            egui::Panel::top("top_bar")
                .exact_size(TOP_BAR_HEIGHT)
                .frame(Frame::new())
                // The title bar has no rule under it; egui's panel draws one by default.
                .show_separator_line(false)
                .show(ui, |ui| self.top_bar(ui));

            egui::CentralPanel::no_frame()
                .frame(Frame::new().inner_margin(theme::page_margin(ctx.content_rect().width())))
                .show(ui, |ui| self.central(ui));
            // Home's lead stands in for the pill.
            if *self.model.nav().current() == Page::Home {
                toast_foot = screen.bottom();
            } else {
                self.floating_bar(&ctx, screen);
            }
        }
        if let Some(action) = now_playing {
            self.handle(AppAction::NowPlaying(action));
        }
        let toasts = self.model.toast_data();
        if let Some(ToastAction::Undo) = toast_view::show(&ctx, &toasts, screen, toast_foot) {
            self.handle(AppAction::Undo);
        }
        self.dialogs(&ctx);
        crate::views::window_controls::resize_edges(&ctx, ctx.content_rect());
        let effects = self.model.end_frame();
        self.apply(effects);
        self.typing = ctx.text_edit_focused();
        self.search_focused = focused_search(&ctx);
    }

    /// Shortcuts: reads each key whose intent the model takes now and sends it the
    /// intent. Keys are consumed so focused widgets don't also see them.
    fn keyboard(&mut self, ctx: &egui::Context) {
        // Read in this order: Alt+Left is Back before Left is a seek, since a plain-key
        // match ignores Alt.
        let before_seek = [
            (Intent::FocusSearch, Modifiers::COMMAND, Key::F),
            (Intent::Back, Modifiers::ALT, Key::ArrowLeft),
            (Intent::Forward, Modifiers::ALT, Key::ArrowRight),
            (Intent::SelectAll, Modifiers::COMMAND, Key::A),
            (Intent::Undo, Modifiers::COMMAND, Key::Z),
            (Intent::PlayPause, Modifiers::NONE, Key::Space),
            (Intent::Previous, Modifiers::COMMAND, Key::ArrowLeft),
            (Intent::Next, Modifiers::COMMAND, Key::ArrowRight),
        ];
        for (intent, modifiers, key) in before_seek {
            if self.pressed(ctx, intent, modifiers, key) {
                self.handle(AppAction::Key(intent));
            }
        }
        let back = Intent::SeekBack(SEEK_STEP);
        let forward = Intent::SeekForward(SEEK_STEP);
        let back_pressed = self.pressed(ctx, back, Modifiers::NONE, Key::ArrowLeft);
        // Both arrows in one frame seek forward once.
        if self.pressed(ctx, forward, Modifiers::NONE, Key::ArrowRight) {
            self.handle(AppAction::Key(forward));
        } else if back_pressed {
            self.handle(AppAction::Key(back));
        }
        for (intent, key) in [
            (Intent::Esc, Key::Escape),
            (Intent::Delete, Key::Delete),
            (Intent::Backspace, Key::Backspace),
            (Intent::Up, Key::ArrowUp),
            (Intent::Down, Key::ArrowDown),
            (Intent::Enter, Key::Enter),
        ] {
            if self.pressed(ctx, intent, Modifiers::NONE, key) {
                self.handle(AppAction::Key(intent));
            }
        }
    }

    /// Whether the key for `intent` was pressed, consuming it, if the model takes the
    /// intent now; a key it leaves stays for the widget or popup that wants it. The
    /// mouse's back and forward buttons count for Back and Forward, unconsumed.
    fn pressed(&self, ctx: &egui::Context, intent: Intent, modifiers: Modifiers, key: Key) -> bool {
        if !self.model.takes(&intent, self.facts()) {
            return false;
        }
        let button = match intent {
            Intent::Back => Some(PointerButton::Extra1),
            Intent::Forward => Some(PointerButton::Extra2),
            _ => None,
        };
        ctx.input_mut(|i| {
            i.consume_key(modifiers, key) | button.is_some_and(|b| i.pointer.button_pressed(b))
        })
    }

    /// What is on screen that an action needs.
    fn facts(&self) -> UiFacts {
        let ctx = &self.ctx;
        let focused = ctx.memory(|m| m.focused());
        UiFacts {
            page_scroll: self.page_scroll(),
            dragging: track_list::dragging(ctx),
            popup_open: Popup::is_any_open(ctx),
            typing: self.typing || ctx.text_edit_focused(),
            search_focused: self.search_focused || focused_search(ctx),
            // Up next over the stage holds the focus like a modal, but leaves the keys.
            modal_open: ctx.memory(|m| {
                m.top_modal_layer()
                    .is_some_and(|l| l != now_playing_view::up_next_layer())
            }),
            // The bar's controls leave the arrows to seeking.
            focus_owns_arrows: focused.is_some_and(|id| !self.bar_controls.contains(&id)),
        }
    }

    /// The live scroll offset of the current page; only the grid keeps one.
    pub fn page_scroll(&self) -> f32 {
        match self.model.nav().current() {
            Page::Home | Page::Albums | Page::Artists | Page::Artist(_) => self.grid_scroll,
            _ => 0.0,
        }
    }

    fn bar(&mut self, ui: &mut Ui) {
        let data = self.model.bar_data();
        let out = bar::show(ui, &data, &mut self.art);
        self.bar_controls = out.controls;
        if let Some(action) = out.action {
            self.handle(AppAction::Bar(action));
        }
        if out.device_button.clicked() {
            self.handle(AppAction::DeviceButton);
        }
        let data = self.model.device_list_data();
        let mut open = data.is_some();
        let mut action = None;
        Popup::from_response(&out.device_button)
            .open_bool(&mut open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .align(RectAlign::TOP_END)
            .gap(theme::POPUP_GAP)
            .frame(theme::popup_frame())
            .show(|ui| {
                if let Some(data) = &data {
                    action = device_list::show(ui, data);
                }
            });
        let closed = data.is_some() && !open;
        if let Some(action) = action {
            self.handle(AppAction::DeviceList(action));
        } else if closed {
            self.handle(AppAction::DeviceListClosed);
        }
    }

    fn central(&mut self, ui: &mut Ui) {
        if self.model.no_music_folders() {
            if albums::empty(ui) {
                self.handle(AppAction::AddFolder);
            }
            return;
        }
        let page = self.model.nav().current().clone();
        match page {
            Page::Home => return self.home_page(ui),
            Page::Albums => {}
            Page::Artist(_) => return self.artist_page(ui),
            Page::Album { .. } => return self.album_page(ui),
            Page::Settings => return self.settings_page(ui),
            Page::Artists => return self.artists_page(ui),
            Page::Search(_) => return self.search_page(ui),
            Page::Playlists => return self.playlists_page(ui),
            Page::Playlist(_) => return self.playlist_page(ui),
            Page::Plugin(id) => return self.plugin_page(ui, &id),
        }
        let Some(data) = self.model.album_grid_data() else {
            return;
        };
        let restore = self.restore_scroll.take();
        let (reported, scroll) = albums::grid_page(ui, &data, &mut self.art, restore);
        self.grid_scroll = scroll;
        if let Some(action) = reported {
            self.handle(AppAction::AlbumGrid(action));
        }
    }

    /// Home: the lead block, which stands in for the pill, then Recently added.
    fn home_page(&mut self, ui: &mut Ui) {
        let Some(data) = self.model.home_data() else {
            return;
        };
        let restore = self.restore_scroll.take();
        let out = home_view::page(ui, &data, &mut self.art, restore);
        self.grid_scroll = out.scroll;
        self.bar_controls = out.controls;
        if let Some(action) = out.tile {
            self.handle(AppAction::AlbumGrid(action));
        }
        if let Some(action) = out.action {
            self.handle(AppAction::Home(action));
        }
    }

    fn playlists_page(&mut self, ui: &mut Ui) {
        let data = self.model.playlists_data();
        if let Some(action) = playlists_view::list_page(ui, &data, &mut self.art) {
            self.handle(AppAction::Playlists(action));
        }
    }

    fn playlist_page(&mut self, ui: &mut Ui) {
        let Some(data) = self.model.playlist_data() else {
            return;
        };
        if let Some(action) = playlists_view::playlist_page(ui, data, &mut self.art) {
            self.handle(AppAction::Playlist(action));
        }
    }

    fn plugin_page(&mut self, ui: &mut Ui, id: &str) {
        let (Some(data), Some(state)) =
            (self.model.plugin_page_data(), self.panel_states.get_mut(id))
        else {
            return;
        };
        let action = match panel_view::show(ui, &data, state, &mut self.art) {
            Some(PanelAction::Event { id: element, value }) => AppAction::PanelEvent {
                plugin: id.to_owned(),
                params: panel_view::event_params(element, value),
            },
            Some(PanelAction::Tracks(action, rows, name)) => {
                AppAction::PanelTracks(action, rows, name)
            }
            None => return,
        };
        self.handle(action);
    }

    /// Shows the open modal and sends its answer to the model. The name field's
    /// widget lives here while the model's name dialog is open.
    fn dialogs(&mut self, ctx: &egui::Context) {
        let model = &self.model;
        let action = match model.dialog_data() {
            None => {
                self.name_dialog = None;
                return;
            }
            Some(DialogData::Name(ask)) => {
                if self
                    .name_dialog
                    .as_ref()
                    .is_none_or(|d| d.title() != ask.title)
                {
                    self.name_dialog = Some(NameDialog::new(
                        ask.title,
                        ask.ok,
                        &ask.name,
                        ask.confirm_replace,
                    ));
                }
                let dialog = self.name_dialog.as_mut().expect("just made");
                dialog
                    .show(ctx, ask.error.as_deref(), |n| model.playlist_exists(n))
                    .map(AppAction::NameDialog)
            }
            Some(DialogData::FileInfo(info)) => {
                self.name_dialog = None;
                file_info::show(ctx, info, &mut self.art).then_some(AppAction::FileInfoClosed)
            }
        };
        if let Some(action) = action {
            self.handle(action);
        }
    }

    fn settings_page(&mut self, ui: &mut Ui) {
        let (data, library) = self.model.settings_data();
        if let Some(action) = settings::view(ui, &data, &library) {
            self.handle(AppAction::Settings(action));
        }
    }

    fn search_page(&mut self, ui: &mut Ui) {
        let Some(data) = self.model.search_data() else {
            return;
        };
        if let Some(action) = search_view::show(ui, &data, &mut self.art) {
            self.handle(AppAction::Search(action));
        }
    }

    fn artists_page(&mut self, ui: &mut Ui) {
        let restore = self.restore_scroll.take();
        let data = self.model.artists_data();
        let (open, scroll) = artists::page(ui, &data, &mut self.art, restore);
        self.grid_scroll = scroll;
        if let Some(id) = open {
            self.open(Page::Artist(id));
        }
    }

    fn artist_page(&mut self, ui: &mut Ui) {
        let restore = self.restore_scroll.take();
        let Some(data) = self.model.artist_page_data() else {
            return;
        };
        let (reported, scroll) = artist_page::show(ui, &data, &mut self.art, restore);
        self.grid_scroll = scroll;
        if let Some(action) = reported {
            self.handle(AppAction::ArtistPage(action));
        }
    }

    fn album_page(&mut self, ui: &mut Ui) {
        let Some(data) = self.model.album_page_data(self.reveal) else {
            return;
        };
        // Taken only once the page is drawn, as before: a page whose album is gone keeps it.
        self.reveal = None;
        if let Some(action) = album_page::show(ui, &data, &mut self.art) {
            self.handle(AppAction::AlbumPage(action));
        }
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        let data = self.model.top_bar_data();
        // The model keeps the field's text: what was typed, else the page's query.
        if self.query != data.query {
            self.query.clone_from(&data.query);
        }
        if let Some(action) = top_bar::show(ui, &data, &mut self.query) {
            self.handle(AppAction::TopBar(action));
        }
        self.suggestions(ui.ctx());
    }

    /// The suggestions flyout under the search field, while it is open.
    fn suggestions(&mut self, ctx: &egui::Context) {
        let Some(field) = top_bar::search_rect(ctx) else {
            return;
        };
        let Some(data) = self.model.suggestions_data() else {
            return;
        };
        let action = suggestions::show(ctx, field, focused_search(ctx), &data, &mut self.art);
        let action = match action {
            Some(SuggestionsAction::Pick(i)) => TopBarAction::Suggestion(i),
            Some(SuggestionsAction::Closed) => TopBarAction::SuggestionsClosed,
            None => return,
        };
        self.handle(AppAction::TopBar(action));
    }
}

/// Whether the title bar's search field has the keyboard.
fn focused_search(ctx: &egui::Context) -> bool {
    ctx.memory(|m| m.has_focus(top_bar::search_id()))
}

impl eframe::App for BpApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.window_base.clear_color()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.model.shut_down_plugins();
    }
}
