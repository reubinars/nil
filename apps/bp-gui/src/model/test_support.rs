//! What the model's tests share: a model with a mock player, clock and library, and
//! helpers that drive it as the shell would.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bp_core::{Codec, SourceFormat, SourceKind};
use bp_engine::home::Home;
use tempfile::TempDir;

use crate::backend::index::{MemLibrary, ScannedTrack};
use crate::backend::mock_player::{ManualClock, MockPlayer, demo_devices};
use crate::backend::{PlayerCommand, ScanStatus};
use crate::model::{AppAction, Deps, DialogData, Effect, Intent, Model, Origin, UiFacts};
use crate::playlists::{self, Entry};
use crate::prefs::Prefs;
use crate::state::nav::Page;
use crate::views::context_menu::RowAction;
use crate::views::name_dialog::DialogEvent;
use crate::views::playlists::PlaylistAction;

pub(super) struct Setup {
    pub(super) model: Model,
    pub(super) player: MockPlayer,
    pub(super) clock: Arc<ManualClock>,
    pub(super) library: Arc<MemLibrary>,
    pub(super) dir: TempDir,
}

impl Setup {
    pub(super) fn playlists_dir(&self) -> PathBuf {
        self.dir.path().join("playlists")
    }

    /// Saves playlist `name` with one row per title, each a file that exists.
    pub(super) fn save(&self, name: &str, titles: &[&str]) {
        let music = self.dir.path().join("music");
        std::fs::create_dir_all(&music).unwrap();
        let entries: Vec<Entry> = titles
            .iter()
            .map(|t| {
                let path = music_file(&self.dir, t);
                std::fs::write(&path, b"").unwrap();
                Entry {
                    path,
                    title: Some((*t).to_owned()),
                    artist: None,
                    duration_s: None,
                }
            })
            .collect();
        playlists::save(&self.playlists_dir(), name, &entries).unwrap();
    }

    pub(super) fn act(&mut self, action: AppAction) -> Vec<Effect> {
        self.model.handle(action, UiFacts::default())
    }

    pub(super) fn submit(&mut self, name: &str) {
        self.act(AppAction::NameDialog(DialogEvent::Submit(name.into())));
    }

    pub(super) fn names(&mut self) -> Vec<String> {
        let data = self.model.playlists_data();
        data.tiles.iter().map(|t| t.name.clone()).collect()
    }

    /// The texts of the toasts up, oldest first.
    pub(super) fn toast_texts(&self) -> Vec<String> {
        let data = self.model.toast_data();
        data.toasts.iter().map(|t| t.text.to_owned()).collect()
    }

    pub(super) fn playing_now(&mut self) -> bool {
        self.model
            .playlist_data()
            .expect("a playlist page is open")
            .playing_now
    }

    /// The error the open name dialog shows; `None` when there is none.
    pub(super) fn name_error(&self) -> Option<String> {
        match self.model.dialog_data() {
            Some(DialogData::Name(ask)) => ask.error.clone(),
            _ => None,
        }
    }

    pub(super) fn last_sent(&self) -> Option<PlayerCommand> {
        self.player.sent().pop()
    }

    /// Opens playlist `name` and builds its page, as a frame would before any action
    /// on its rows.
    pub(super) fn open_playlist(&mut self, name: &str) {
        self.act(AppAction::Open(Page::Playlist(name.into())));
        self.model.playlist_data();
    }

    pub(super) fn row(&mut self, action: RowAction) -> Vec<Effect> {
        self.act(AppAction::Playlist(PlaylistAction::Row(action)))
    }

    /// The rows of the open playlist the selection holds, as shown positions.
    pub(super) fn selected(&mut self) -> Vec<usize> {
        let data = self.model.playlist_data().expect("a playlist page is open");
        let rows = data.rows.expect("the playlist reads");
        let select = rows.select;
        (0..select.shown.len())
            .filter(|&k| select.selection.is_selected(select.list, select.shown[k]))
            .collect()
    }

    /// The open playlist page's shown titles, in order.
    pub(super) fn titles(&mut self) -> Vec<String> {
        let data = self.model.playlist_data().expect("a playlist page is open");
        let rows = data.rows.expect("the playlist reads");
        rows.rows.iter().map(|r| r.title.clone()).collect()
    }

    /// Takes in the player's events, as the shell does at the start of a frame.
    pub(super) fn take_events(&mut self) {
        while let Some(ev) = self.model.player.try_recv() {
            let effects = self.model.now_playing.apply(&ev);
            self.model.apply_queue_effects(effects);
        }
    }

    pub(super) fn key(&mut self, intent: Intent) -> Vec<Effect> {
        self.key_with(intent, UiFacts::default())
    }

    pub(super) fn key_with(&mut self, intent: Intent, facts: UiFacts) -> Vec<Effect> {
        assert!(self.model.takes(&intent, facts), "{intent:?} is not taken");
        self.model.handle(AppAction::Key(intent), facts)
    }

    /// Selects every row of the open playlist page.
    pub(super) fn select_playlist(&mut self, name: &str) {
        self.model.select_all(&Origin::Playlist(name.into()));
        assert!(!self.model.selection().is_empty());
    }
}

pub(super) fn setup() -> Setup {
    setup_with(&[])
}

/// The path of the music file titled `title` under `dir`.
pub(super) fn music_file(dir: &TempDir, title: &str) -> PathBuf {
    dir.path().join("music").join(format!("{title}.flac"))
}

/// A model whose library holds one album, "First", with a track per title in `library`.
pub(super) fn setup_with(library: &[&str]) -> Setup {
    setup_picking(library, None)
}

/// As [`setup_with`], with a folder picker that answers `picked`.
pub(super) fn setup_picking(library: &[&str], picked: Option<PathBuf>) -> Setup {
    setup_full(library, picked, |_| None)
}

/// As [`setup_with`], with the prefs `prefs` makes from the test's folder saved to
/// `gui.toml` before the model starts; `None` = prefs are not kept.
pub(super) fn setup_prefs(library: &[&str], prefs: impl FnOnce(&TempDir) -> Prefs) -> Setup {
    setup_full(library, None, |dir| Some(prefs(dir)))
}

fn setup_full(
    library: &[&str],
    picked: Option<PathBuf>,
    prefs: impl FnOnce(&TempDir) -> Option<Prefs>,
) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let prefs_path = prefs(&dir).map(|prefs| {
        let path = dir.path().join("gui.toml");
        prefs.save(&path).unwrap();
        path
    });
    let tracks = library
        .iter()
        .zip(1..)
        .map(|(t, n)| scanned(&dir, "First", t, n))
        .collect();
    let clock = Arc::new(ManualClock::new());
    let player = MockPlayer::new(demo_devices(), clock.clone());
    let library = Arc::new(MemLibrary::new(tracks, vec![dir.path().join("music")]));
    let model = Model::new(Deps {
        player: Box::new(player.clone()),
        library: library.clone(),
        clock: clock.clone(),
        prefs_path,
        playlists_dir: dir.path().join("playlists"),
        pick_folder: Box::new(move || picked.clone()),
        plugins: None,
        home: Home {
            root: PathBuf::from("/nil"),
            fallback_reason: None,
            data_override: None,
        },
        media: None,
    });
    Setup {
        model,
        player,
        clock,
        library,
        dir,
    }
}

/// Track `number` of Ada's album `album`, titled `title`, as a scan finds it.
pub(super) fn scanned(dir: &TempDir, album: &str, title: &str, number: u16) -> ScannedTrack {
    scanned_by(dir, "Ada", album, title, number)
}

/// Track `number` of `artist`'s album `album`, titled `title`, as a scan finds it.
pub(super) fn scanned_by(
    dir: &TempDir,
    artist: &str,
    album: &str,
    title: &str,
    number: u16,
) -> ScannedTrack {
    ScannedTrack {
        path: music_file(dir, title),
        album_artist: Some(artist.into()),
        artist: None,
        album: Some(album.into()),
        title: Some(title.into()),
        year: None,
        disc: Some(1),
        number: Some(number),
        compilation: false,
        modified_ns: 0,
        source: SourceFormat {
            codec: Codec::Flac,
            sample_rate: 44100,
            channels: 2,
            kind: SourceKind::Pcm {
                bits: 16,
                float: false,
            },
        },
        duration: Duration::from_secs(60),
    }
}

/// The album titles the grid shows.
pub(super) fn grid_titles(s: &mut Setup) -> Vec<String> {
    let data = s.model.album_grid_data().expect("a grid page is open");
    data.albums.iter().map(|a| a.title.clone()).collect()
}

/// Replaces the library's tracks, as a finished rescan would, and polls.
pub(super) fn rescan(s: &mut Setup, tracks: Vec<ScannedTrack>) -> Vec<Effect> {
    s.library.set_tracks(tracks);
    s.library.set_scan_status(ScanStatus::Idle);
    s.model.poll(Instant::now())
}

/// The open album page's track titles, as its Data gives them.
pub(super) fn page_titles(s: &mut Setup) -> Vec<String> {
    let data = s
        .model
        .album_page_data(None)
        .expect("an album page is open");
    data.tracks.iter().map(|t| t.title.clone()).collect()
}

/// Opens the album page of the library's only album.
pub(super) fn open_album(s: &mut Setup) {
    let album = s.model.library.albums(None)[0].id;
    s.act(AppAction::Open(Page::Album { album }));
}

/// A model playing "One" (60 s, from the library) and "Two" from playlist "Mix", with
/// the player's events taken in as a frame would.
pub(super) fn playing() -> Setup {
    let mut s = setup_with(&["One", "Two"]);
    s.save("Mix", &["One", "Two"]);
    s.open_playlist("Mix");
    s.act(AppAction::Playlist(PlaylistAction::Play));
    s.take_events();
    s
}
