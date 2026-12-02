//! The shell over the app model: draws the pages, sends their actions to the model,
//! applies its effects, and keeps what only drawing needs.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use bp_engine::home::Home;
use egui::{
    Frame, Key, Modifiers, PointerButton, Popup, PopupCloseBehavior, RectAlign, Stroke, Ui,
};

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
use crate::views::bar;
use crate::views::device_list;
use crate::views::name_dialog::NameDialog;
use crate::views::now_playing as now_playing_view;
use crate::views::panel::{self as panel_view, PanelAction, PanelState};
use crate::views::playlists as playlists_view;
use crate::views::search as search_view;
use crate::views::settings::{self, SettingsAction};
use crate::views::top_bar;
use crate::views::track_list;
use crate::views::{albums, artists};

const TOP_BAR_HEIGHT: f32 = 56.0;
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
    /// The bar's focusable controls, from the last frame.
    bar_controls: Vec<egui::Id>,
    /// An album page row to scroll into view on the next frame.
    reveal: Option<usize>,
    /// The name field of the model's open name dialog.
    name_dialog: Option<NameDialog>,
    /// What each open panel keeps between frames, by plugin folder name.
    panel_states: HashMap<String, PanelState>,
    query: String,
}

impl BpApp {
    pub fn new(ctx: &egui::Context, deps: Deps) -> Self {
        theme::apply(ctx);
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
            bar_controls: Vec::new(),
            reveal: None,
            name_dialog: None,
            panel_states: HashMap::new(),
            query: String::new(),
        }
    }

    /// Sends `action` to the model and applies what it asks of the window.
    fn handle(&mut self, action: AppAction) {
        let facts = self.facts();
        let effects = self.model.handle(action, facts);
        self.apply(effects);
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

    /// The bar floats over the page's bottom on a wash; pages run underneath it.
    fn floating_bar(&mut self, ctx: &egui::Context, screen: egui::Rect) {
        let bar = egui::Rect::from_min_max(
            egui::pos2(screen.left(), screen.bottom() - bar::HEIGHT),
            screen.max,
        );
        egui::Area::new(egui::Id::unique("floating_bar"))
            .order(egui::Order::Middle)
            .fixed_pos(bar.min)
            .constrain(false)
            .show(ctx, |ui| {
                let wash = egui::Rect::from_min_max(
                    egui::pos2(screen.left(), screen.bottom() - bar::WASH),
                    screen.max,
                );
                // Drawn first and outside the bar's own rect: under the controls, and
                // it takes no clicks from the page above them.
                bar::wash(&ui.painter().with_clip_rect(screen), wash);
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
        let effects = self.model.poll(std::time::Instant::now());
        self.apply(effects);
        // A pending "turn on" confirmation for a plugin that is gone or cannot load is
        // dropped.
        settings::forget_stale_confirm(&ctx, self.model.plugin_infos());
        self.keyboard(&ctx);

        let mut now_playing = None;
        if let Some(data) = self.model.now_playing_data() {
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
                .frame(Frame::new().fill(theme::WINDOW))
                .show(ui, |ui| self.top_bar(ui));

            egui::CentralPanel::no_frame()
                .frame(
                    Frame::new()
                        .fill(theme::WINDOW)
                        .inner_margin(theme::PAGE_MARGIN),
                )
                .show(ui, |ui| self.central(ui));
            self.floating_bar(&ctx, screen);
        }
        if let Some(action) = now_playing {
            self.handle(AppAction::NowPlaying(action));
        }
        self.dialogs(&ctx);
        crate::views::window_controls::resize_edges(&ctx, ctx.content_rect());
        let effects = self.model.end_frame();
        self.apply(effects);
        self.typing = ctx.text_edit_focused();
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
            Page::Home | Page::Albums | Page::Artist(_) => {}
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

    fn playlists_page(&mut self, ui: &mut Ui) {
        let data = self.model.playlists_data();
        if let Some(action) = playlists_view::list_page(ui, &data) {
            self.handle(AppAction::Playlists(action));
        }
    }

    fn playlist_page(&mut self, ui: &mut Ui) {
        let Some(data) = self.model.playlist_data() else {
            return;
        };
        if let Some(action) = playlists_view::playlist_page(ui, data) {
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
            Some(PanelAction::Tracks(action, rows)) => AppAction::PanelTracks(action, rows),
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
            Some(DialogData::Delete { name, error }) => {
                self.name_dialog = None;
                playlists_view::delete_dialog(ctx, name, error).map(AppAction::DeleteDialog)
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
        // Unless the user is typing in it, the field shows the current page's query.
        if !ui.ctx().memory(|m| m.has_focus(top_bar::search_id())) && self.query != data.query {
            self.query.clone_from(&data.query);
        }
        let rect = ui.max_rect();
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - theme::RULE_WIDTH / 2.0,
            Stroke::new(theme::RULE_WIDTH, theme::BORDER),
        );
        if let Some(action) = top_bar::show(ui, &data, &mut self.query) {
            self.handle(AppAction::TopBar(action));
        }
    }
}

impl eframe::App for BpApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.model.shut_down_plugins();
    }
}
