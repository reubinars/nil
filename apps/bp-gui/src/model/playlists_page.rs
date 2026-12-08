//! The Playlists list and the open playlist page: their Data, their actions, the edits
//! that keep an undo, and what the name and delete dialogs do once answered.

use std::time::{Duration, SystemTime};

use crate::backend::AlbumId;
use crate::fmt::{edited, minutes};
use crate::playlists::{self, Entry};
use crate::state::nav::Page;
use crate::state::selection::ListId;
use crate::views::context_menu::{MenuPlace, MenuSpec};
use crate::views::count;
use crate::views::name_dialog::DialogEvent;
use crate::views::playlists::{
    PageRows, PlaylistAction, PlaylistData, PlaylistTile, PlaylistsAction, PlaylistsData, RowAlbum,
};
use crate::views::track_list::{RowSelect, TrackRow};

use super::{Dialog, DialogData, Loaded, Model, NameAsk, OpenPlaylist, Origin, Undo};

/// The most covers a playlist's mosaic shows.
const MOSAIC_COVERS: usize = 4;

impl Model {
    /// The Playlists list's Data; the names are read from the folder first if needed.
    pub fn playlists_data(&mut self) -> PlaylistsData<'_> {
        if self.playlist_tiles.is_none() {
            let names = self.playlist_names().to_vec();
            let tiles = names
                .into_iter()
                .map(|name| {
                    let file = playlists::read(&self.playlists_dir, &name).unwrap_or_default();
                    let (meta, covers) = self.summary(&file);
                    PlaylistTile { name, meta, covers }
                })
                .collect();
            self.playlist_tiles = Some(tiles);
        }
        PlaylistsData {
            size_class: self.size_class,
            tiles: self.playlist_tiles.as_deref().unwrap_or_default(),
        }
    }

    /// A playlist's "12 tracks · 48 min" (or "No tracks yet") and the albums of its
    /// cover mosaic: up to four, from its first rows, no repeats.
    fn summary(&mut self, file: &[Entry]) -> (String, Vec<AlbumId>) {
        if file.is_empty() {
            return ("No tracks yet".to_owned(), Vec::new());
        }
        let catalog = self.catalog();
        let mut covers = Vec::new();
        let mut secs = 0.0;
        for e in file {
            let known = catalog.get(&e.path);
            secs += known
                .and_then(|t| t.duration_s)
                .or(e.duration_s.map(|s| s as f64))
                .unwrap_or(0.0);
            if let Some(t) = known
                && covers.len() < MOSAIC_COVERS
                && !covers.contains(&t.album_id)
            {
                covers.push(t.album_id);
            }
        }
        let mut meta = count(file.len(), "track", "tracks");
        if secs >= 1.0 {
            meta.push_str(&format!(" · {}", minutes(Duration::from_secs_f64(secs))));
        }
        (meta, covers)
    }

    /// The open playlist page's Data, its file read first if needed; `None` when the
    /// page shown is not a playlist.
    pub fn playlist_data(&mut self) -> Option<PlaylistData<'_>> {
        let Page::Playlist(name) = self.nav.current().clone() else {
            return None;
        };
        self.ensure_playlist(&name);
        let device_ready = self.ready_row_menus();
        let open = self.playlist.as_ref()?;
        let rows = match &open.loaded {
            Ok(l) => Ok(PageRows {
                rows: &l.rows,
                albums: &l.albums,
                select: RowSelect {
                    list: &open.list,
                    shown: &l.shown,
                    selection: &self.selection,
                    menu: MenuSpec {
                        place: MenuPlace::PlaylistRow,
                        count: 0,
                        playlists: self.menu_playlists(),
                        exclude: Some(&open.name),
                        device_ready,
                    },
                    drag: true,
                },
            }),
            Err(e) => Err(e.as_str()),
        };
        let (covers, meta, edited) = match &open.loaded {
            Ok(l) => {
                let mut meta = l.meta.clone();
                let missing = l.rows.iter().filter(|r| r.missing).count();
                if missing > 0 {
                    meta.push_str(&format!(" · {missing} not found"));
                }
                let edited = l
                    .modified
                    .map(|t| edited(SystemTime::now().duration_since(t).unwrap_or_default()));
                (l.covers.as_slice(), meta, edited)
            }
            Err(_) => (&[][..], String::new(), None),
        };
        Some(PlaylistData {
            size_class: self.size_class,
            name: &open.name,
            covers,
            meta,
            edited,
            rows,
            playing: self
                .now_playing
                .current_item()
                .map(|item| item.path.as_path()),
            playing_now: self.playing_playlist.as_deref() == Some(open.name.as_str()),
        })
    }

    /// Reads playlist `name` unless it is the one already read.
    fn ensure_playlist(&mut self, name: &str) {
        if self.playlist.as_ref().is_none_or(|p| p.name != name) {
            let loaded = self.load_playlist(name);
            self.playlist = Some(OpenPlaylist {
                list: ListId::Playlist(name.to_owned()),
                name: name.to_owned(),
                loaded,
            });
        }
    }

    /// Applies what the Playlists list reported.
    pub(super) fn playlists_action(&mut self, action: PlaylistsAction) {
        match action {
            PlaylistsAction::Open(name) => self.open(Page::Playlist(name)),
            PlaylistsAction::New => {
                self.dialog = Some(Dialog::NewPlaylist {
                    ask: NameAsk::new("New playlist", "Create", "", false),
                    add: None,
                });
            }
        }
    }

    /// Applies what the open playlist page reported.
    pub(super) fn playlist_action(&mut self, action: PlaylistAction) {
        let Page::Playlist(name) = self.nav.current().clone() else {
            return;
        };
        // An action can arrive before a frame has built the page's Data.
        self.ensure_playlist(&name);
        let rows = match &self.playlist {
            Some(OpenPlaylist { loaded: Ok(l), .. }) => l.rows.clone(),
            _ => Vec::new(),
        };
        match action {
            PlaylistAction::Play => self.play_playlist_rows(&name, &rows, 0),
            PlaylistAction::Shuffle => self.shuffle_playlist_rows(&name, &rows),
            PlaylistAction::PlayFrom(i) => self.play_playlist_rows(&name, &rows, i),
            PlaylistAction::Queue => self.queue_rows(&rows),
            PlaylistAction::Row(a) => self.row_action(Origin::Playlist(name), a),
            PlaylistAction::Rename => {
                self.dialog = Some(Dialog::Rename {
                    ask: NameAsk::new("Rename playlist", "Rename", &name, false),
                    from: name,
                });
            }
            PlaylistAction::Delete => self.delete_playlist(&name),
        }
    }

    /// The open modal's Data; `None` when there is none.
    pub fn dialog_data(&self) -> Option<DialogData<'_>> {
        Some(match self.dialog.as_ref()? {
            Dialog::Save { ask, .. }
            | Dialog::Rename { ask, .. }
            | Dialog::NewPlaylist { ask, .. } => DialogData::Name(ask),
            Dialog::FileInfo(info) => DialogData::FileInfo(info),
        })
    }

    /// Whether a playlist named `name` is already there.
    pub fn playlist_exists(&self, name: &str) -> bool {
        playlists::exists(&self.playlists_dir, name)
    }

    /// Opens the dialog saving `rows`, or the play queue when `None`, as a playlist,
    /// its name field holding `name`.
    pub(crate) fn ask_save(
        &mut self,
        title: &'static str,
        name: &str,
        rows: Option<Vec<TrackRow>>,
    ) {
        self.dialog = Some(Dialog::Save {
            ask: NameAsk::new(title, "Save", name, true),
            rows,
        });
    }

    /// Applies the name dialog's answer: the dialog closes, or stays with the error.
    pub(super) fn name_dialog(&mut self, event: DialogEvent) {
        let name = match event {
            DialogEvent::Submit(name) => name,
            DialogEvent::Edited => {
                if let Some(
                    Dialog::Save { ask, .. }
                    | Dialog::Rename { ask, .. }
                    | Dialog::NewPlaylist { ask, .. },
                ) = &mut self.dialog
                {
                    ask.error = None;
                }
                return;
            }
            DialogEvent::Cancel => {
                self.dialog = None;
                return;
            }
        };
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        let dir = self.playlists_dir.clone();
        let error = match &mut dialog {
            Dialog::Save { rows, .. } => {
                let entries = match rows {
                    Some(rows) => self.rows_entries(rows),
                    None => self.queue_entries(),
                };
                match playlists::save(&dir, &name, &entries) {
                    Ok(_) => {
                        self.forget_playlists();
                        None
                    }
                    Err(e) => Some(e.to_string()),
                }
            }
            Dialog::Rename { from, .. } => match playlists::rename(&dir, from, &name) {
                Ok(new) => {
                    self.forget_playlists();
                    self.drop_undo();
                    self.nav.rename_playlist(from, &new);
                    if self.playing_playlist.as_deref() == Some(from.as_str()) {
                        self.playing_playlist = Some(new);
                    }
                    None
                }
                Err(e) => Some(e.to_string()),
            },
            Dialog::NewPlaylist { add, .. } => match playlists::create(&dir, &name) {
                Ok(new) => {
                    self.forget_playlists();
                    match add.take() {
                        Some(entries) => self.add_to_playlist(&new, entries),
                        None => self.open(Page::Playlist(new)),
                    }
                    None
                }
                Err(e) => Some(e.to_string()),
            },
            // File info answers with `FileInfoClosed`.
            Dialog::FileInfo(_) => {
                self.dialog = Some(dialog);
                return;
            }
        };
        if let Some(e) = error {
            if let Dialog::Save { ask, .. }
            | Dialog::Rename { ask, .. }
            | Dialog::NewPlaylist { ask, .. } = &mut dialog
            {
                ask.error = Some(e);
            }
            self.dialog = Some(dialog);
        }
    }

    /// Deletes playlist `name` at once, keeping its file for Undo.
    fn delete_playlist(&mut self, name: &str) {
        self.drop_undo();
        match playlists::take(&self.playlists_dir, name) {
            Ok(file) => {
                self.forget_playlists();
                self.nav.drop_playlist(name);
                // Leaving its page is the delete's doing: the undo stays.
                self.selection_page = self.nav.current().clone();
                if self.playing_playlist.as_deref() == Some(name) {
                    self.playing_playlist = None;
                }
                self.undo = Some(Undo::Deleted {
                    name: name.to_owned(),
                    file,
                });
                self.notify(format!("Deleted {name}"), true);
            }
            Err(e) => {
                self.forget_playlists();
                self.notify(format!("Couldn't delete {name}: {e}"), false);
            }
        }
    }

    /// Undoes a delete: the file comes back unless a playlist of that name was made since.
    pub(super) fn undo_delete(&mut self) {
        let Some(Undo::Deleted { name, file }) = self.undo.take() else {
            return;
        };
        let result = playlists::put_back(&self.playlists_dir, &name, &file);
        self.forget_playlists();
        match result {
            Ok(()) => self.end_undo_toast(),
            Err(e) => self.notify(e.to_string(), false),
        }
    }

    /// Adds `entries` to the end of playlist `name` and says what happened.
    pub(super) fn add_to_playlist(&mut self, name: &str, entries: Vec<Entry>) {
        let text = match playlists::add(&self.playlists_dir, name, &entries) {
            Ok(r) if r.added == 0 => format!("Already in {name}"),
            Ok(r) => {
                let tracks = if r.added == 1 { "track" } else { "tracks" };
                let mut text = format!("Added {} {tracks} to {name}", r.added);
                if r.skipped > 0 {
                    text.push_str(&format!(" ({} already there)", r.skipped));
                }
                text
            }
            Err(e) => {
                // It may be gone: the submenus read the folder again.
                self.playlist_names = None;
                format!("Couldn't change {name}: {e}")
            }
        };
        // Its tile's length and covers may have changed.
        self.playlist_tiles = None;
        self.drop_undo();
        // An open copy of it would show the old rows.
        if self.playlist.as_ref().is_some_and(|p| p.name == name) {
            self.reload_playlist();
        }
        self.notify(text, false);
    }

    /// Re-reads the open playlist page and clears its selection: its rows may have moved.
    pub(super) fn reload_playlist(&mut self) {
        let Some(name) = self.playlist.as_ref().map(|p| p.name.clone()) else {
            return;
        };
        let loaded = self.load_playlist(&name);
        self.playlist = Some(OpenPlaylist {
            list: ListId::Playlist(name.clone()),
            name: name.clone(),
            loaded,
        });
        if self.selection.list() == Some(&ListId::Playlist(name)) {
            self.selection.clear();
        }
    }

    /// Removes file rows `rows` from the open playlist `name`, keeping an undo.
    pub(super) fn remove_rows(&mut self, name: &str, rows: &[usize]) {
        let Some(Ok(loaded)) = self
            .playlist
            .as_ref()
            .filter(|p| p.name == name)
            .map(|p| p.loaded.as_ref())
        else {
            return;
        };
        if rows.is_empty() {
            return;
        }
        let before = loaded.file.clone();
        self.drop_undo();
        let text = match playlists::remove(&self.playlists_dir, name, &before, rows) {
            Ok(()) => {
                let after = before
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !rows.contains(i))
                    .map(|(_, e)| e.clone())
                    .collect();
                self.undo = Some(Undo::Playlist {
                    name: name.to_owned(),
                    before,
                    after,
                });
                let tracks = if rows.len() == 1 { "track" } else { "tracks" };
                format!("Removed {} {tracks} from {name}", rows.len())
            }
            Err(e) => format!("Couldn't change {name}: {e}"),
        };
        let undo = self.undo.is_some();
        self.reload_playlist();
        self.notify(text, undo);
    }

    /// Moves rows `rows` of the open playlist `name` in front of row `gap` (`rows.len()`
    /// = the end), keeping an undo. The page
    /// shows the new order at once and the moved rows stay selected.
    pub(super) fn move_rows(&mut self, name: &str, rows: &[usize], gap: usize) {
        let Some(Ok(loaded)) = self
            .playlist
            .as_mut()
            .filter(|p| p.name == name)
            .map(|p| p.loaded.as_mut())
        else {
            return;
        };
        let order = playlists::reordered(loaded.file.len(), rows, gap);
        if rows.is_empty() || order.iter().enumerate().all(|(pos, &i)| pos == i) {
            return;
        }
        let before = loaded.file.clone();
        let after: Vec<Entry> = order.iter().map(|&i| before[i].clone()).collect();
        // The new order at once: each row keeps its TrackRow.
        loaded.rows = order.iter().map(|&i| loaded.rows[i].clone()).collect();
        loaded.albums = order.iter().map(|&i| loaded.albums[i].clone()).collect();
        loaded.file = after.clone();
        self.drop_undo();
        match playlists::reorder(&self.playlists_dir, name, &before, rows, gap) {
            Ok(()) => {
                let moved = rows
                    .iter()
                    .filter_map(|r| order.iter().position(|o| o == r))
                    .collect();
                self.selection
                    .set(&ListId::Playlist(name.to_owned()), moved);
                self.undo = Some(Undo::Playlist {
                    name: name.to_owned(),
                    before,
                    after,
                });
                let tracks = if rows.len() == 1 { "track" } else { "tracks" };
                self.notify(format!("Moved {} {tracks}", rows.len()), true);
            }
            Err(e) => {
                self.reload_playlist();
                self.notify(format!("Couldn't change {name}: {e}"), false);
            }
        }
    }

    /// Playlist `name` as read: a row for each file row, titled from the library where it
    /// knows the file, and marked missing where the file is not found.
    fn load_playlist(&mut self, name: &str) -> Result<Loaded, String> {
        let file = playlists::read(&self.playlists_dir, name).map_err(|e| e.to_string())?;
        let modified = playlists::modified(&self.playlists_dir, name);
        let (meta, covers) = self.summary(&file);
        let catalog = self.catalog();
        let mut rows = Vec::new();
        let mut albums = Vec::new();
        for e in &file {
            let known = catalog.get(&e.path);
            let stem = e.path.file_stem().map(|s| s.to_string_lossy().into_owned());
            albums.push(known.map(|t| RowAlbum {
                id: t.album_id,
                title: t.album.clone(),
            }));
            rows.push(TrackRow {
                title: known
                    .map(|t| t.title.clone())
                    .or_else(|| e.title.clone())
                    .or(stem)
                    .unwrap_or_default(),
                artist: known
                    .map(|t| t.artist.clone())
                    .or_else(|| e.artist.clone())
                    .unwrap_or_default(),
                duration_s: known
                    .and_then(|t| t.duration_s)
                    .or(e.duration_s.map(|s| s as f64)),
                missing: !e.path.exists(),
                path: e.path.clone(),
            });
        }
        Ok(Loaded {
            shown: (0..file.len()).collect(),
            file,
            rows,
            albums,
            covers,
            meta,
            modified,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::backend::PlayerCommand;
    use crate::model::AppAction;
    use crate::model::Origin;
    use crate::model::test_support::{Setup, setup, setup_with};
    use crate::state::nav::Page;
    use crate::views::context_menu::{MenuAction, RowAction};
    use crate::views::name_dialog::DialogEvent;
    use crate::views::playlists::{PlaylistAction, PlaylistsAction};

    #[test]
    fn opening_a_playlist_from_the_list_shows_its_rows() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.act(AppAction::Open(Page::Playlists));
        let names = s.names();
        assert_eq!(names, ["Mix"]);
        s.act(AppAction::Playlists(PlaylistsAction::Open("Mix".into())));
        assert_eq!(*s.model.nav().current(), Page::Playlist("Mix".into()));
        assert_eq!(s.titles(), ["One", "Two"]);
    }

    #[test]
    fn adding_to_a_playlist_updates_its_tile() {
        let mut s = setup_with(&["One", "Two"]);
        s.save("Mix", &["One"]);
        s.save("Other", &["Two"]);
        s.act(AppAction::Open(Page::Playlists));
        let meta = |s: &mut Setup| {
            let data = s.model.playlists_data();
            data.tiles
                .iter()
                .find(|t| t.name == "Mix")
                .map(|t| t.meta.clone())
        };
        s.act(AppAction::Playlists(PlaylistsAction::Open("Other".into())));
        assert_eq!(s.titles(), ["Two"]);
        assert_eq!(meta(&mut s).as_deref(), Some("1 track · 1 min"));
        s.act(AppAction::Menu(
            Origin::Playlist("Other".into()),
            vec![0],
            MenuAction::AddTo("Mix".into()),
        ));
        assert_eq!(meta(&mut s).as_deref(), Some("2 tracks · 2 min"));
    }

    #[test]
    fn the_list_has_a_tile_per_playlist_with_its_length_and_covers() {
        let mut s = setup_with(&["One", "Two"]);
        s.save("Mix", &["One", "Two", "Elsewhere"]);
        s.save("Empty", &[]);
        s.act(AppAction::Open(Page::Playlists));
        let data = s.model.playlists_data();
        let tiles: Vec<_> = data
            .tiles
            .iter()
            .map(|t| (t.name.as_str(), t.meta.as_str(), t.covers.len()))
            .collect();
        // Both library tracks are on album "First": one cover, not two.
        assert_eq!(
            tiles,
            [
                ("Empty", "No tracks yet", 0),
                ("Mix", "3 tracks · 2 min", 1)
            ]
        );
    }

    #[test]
    fn the_page_shows_the_covers_the_length_and_when_it_was_edited() {
        let mut s = setup_with(&["One"]);
        s.save("Mix", &["One", "Elsewhere"]);
        s.open_playlist("Mix");
        let data = s.model.playlist_data().unwrap();
        assert_eq!(data.covers.len(), 1);
        assert_eq!(data.meta, "2 tracks · 1 min");
        assert_eq!(data.edited.as_deref(), Some("Edited just now"));
        let rows = data.rows.unwrap();
        assert!(rows.albums[0].is_some());
        assert!(rows.albums[1].is_none());
    }

    #[test]
    fn shuffle_plays_every_row_from_the_start() {
        let mut s = setup();
        s.save("Mix", &["One", "Two", "Three"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Shuffle));
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("a Play was sent");
        };
        assert_eq!((items.len(), start), (3, 0));
        assert!(s.playing_now());
    }

    #[test]
    fn undo_puts_back_rows_removed_from_a_playlist() {
        let mut s = setup();
        s.save("Mix", &["One", "Two", "Three"]);
        s.open_playlist("Mix");
        s.row(RowAction::Menu(vec![1], MenuAction::Remove));
        assert_eq!(s.titles(), ["One", "Three"]);
        s.act(AppAction::Undo);
        assert_eq!(s.titles(), ["One", "Two", "Three"]);
    }

    #[test]
    fn a_move_keeps_the_rows_selected_and_undo_puts_back_the_order() {
        let mut s = setup();
        s.save("Mix", &["One", "Two", "Three"]);
        s.open_playlist("Mix");
        s.row(RowAction::Drop {
            rows: vec![2],
            gap: 0,
        });
        assert_eq!(s.titles(), ["Three", "One", "Two"]);
        assert_eq!(s.selected(), [0]);
        s.act(AppAction::Undo);
        assert_eq!(s.titles(), ["One", "Two", "Three"]);
        // The rows were read again, so the selection went with the old ones.
        assert_eq!(s.selected(), Vec::<usize>::new());
    }

    #[test]
    fn leaving_the_playlist_drops_its_undo() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.open_playlist("Mix");
        s.model.poll(Instant::now());
        s.row(RowAction::Menu(vec![0], MenuAction::Remove));
        s.act(AppAction::Open(Page::Playlists));
        s.model.poll(Instant::now());
        s.open_playlist("Mix");
        s.act(AppAction::Undo);
        assert_eq!(s.titles(), ["Two"]);
    }

    #[test]
    fn a_new_playlist_named_in_the_dialog_opens() {
        let mut s = setup();
        s.act(AppAction::Open(Page::Playlists));
        s.act(AppAction::Playlists(PlaylistsAction::New));
        s.act(AppAction::NameDialog(DialogEvent::Submit("Fresh".into())));
        assert!(s.model.dialog_data().is_none());
        assert_eq!(*s.model.nav().current(), Page::Playlist("Fresh".into()));
        assert_eq!(s.titles(), Vec::<String>::new());
    }

    #[test]
    fn renaming_in_the_dialog_renames_the_open_page() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Rename));
        s.act(AppAction::NameDialog(DialogEvent::Submit("Mix 2".into())));
        assert!(s.model.dialog_data().is_none());
        assert_eq!(*s.model.nav().current(), Page::Playlist("Mix 2".into()));
        assert_eq!(s.titles(), ["One"]);
    }

    #[test]
    fn a_dialog_name_that_cannot_be_used_keeps_the_dialog_with_the_error() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.act(AppAction::Open(Page::Playlists));
        s.act(AppAction::Playlists(PlaylistsAction::New));
        s.act(AppAction::NameDialog(DialogEvent::Submit("Mix".into())));
        assert!(s.name_error().is_some());
        assert_eq!(*s.model.nav().current(), Page::Playlists);
    }

    #[test]
    fn editing_the_name_clears_the_error() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.act(AppAction::Open(Page::Playlists));
        s.act(AppAction::Playlists(PlaylistsAction::New));
        s.submit("Mix");
        s.act(AppAction::NameDialog(DialogEvent::Edited));
        assert!(s.model.dialog_data().is_some());
        assert_eq!(s.name_error(), None);
    }

    #[test]
    fn cancelling_the_name_dialog_closes_it() {
        let mut s = setup();
        s.act(AppAction::Open(Page::Playlists));
        s.act(AppAction::Playlists(PlaylistsAction::New));
        s.act(AppAction::NameDialog(DialogEvent::Cancel));
        assert!(s.model.dialog_data().is_none());
        assert_eq!(s.names(), Vec::<String>::new());
    }

    #[test]
    fn saving_rows_in_the_dialog_writes_the_playlist() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.open_playlist("Mix");
        let rows = s.model.playlist_data().unwrap().rows.unwrap().rows.to_vec();
        // The Save dialog opens from pages not yet moved to the model.
        s.model.ask_save("Save as playlist", "", Some(rows));
        s.submit("Copy");
        assert!(s.model.dialog_data().is_none());
        s.open_playlist("Copy");
        assert_eq!(s.titles(), ["One", "Two"]);
    }

    #[test]
    fn delete_removes_the_open_playlist_at_once_and_undo_brings_it_back() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Delete));
        assert!(s.model.dialog_data().is_none());
        assert_eq!(*s.model.nav().current(), Page::Playlists);
        assert_eq!(s.names(), Vec::<String>::new());
        assert_eq!(s.toast_texts(), ["Deleted Mix"]);
        assert!(s.model.toast_data().toasts[0].undo);
        s.model.poll(Instant::now());
        s.act(AppAction::Undo);
        assert_eq!(s.names(), ["Mix"]);
        s.open_playlist("Mix");
        assert_eq!(s.titles(), ["One", "Two"]);
    }

    #[test]
    fn undoing_a_delete_keeps_a_playlist_made_since_under_its_name() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Delete));
        s.save("Mix", &["Two"]);
        s.act(AppAction::Undo);
        s.open_playlist("Mix");
        assert_eq!(s.titles(), ["Two"]);
    }

    #[test]
    fn a_delete_that_fails_says_so() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        std::fs::remove_file(s.playlists_dir().join("Mix.m3u8")).unwrap();
        s.act(AppAction::Playlist(PlaylistAction::Delete));
        assert!(s.toast_texts()[0].starts_with("Couldn't delete Mix"));
    }

    #[test]
    fn play_play_from_and_queue_send_the_shown_rows() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::PlayFrom(1)));
        let Some(PlayerCommand::Play { items, start }) = s.last_sent() else {
            panic!("a Play was sent");
        };
        assert_eq!((items.len(), start), (2, 1));
        assert!(s.playing_now());
        s.act(AppAction::Playlist(PlaylistAction::Play));
        assert!(matches!(
            s.last_sent(),
            Some(PlayerCommand::Play { start: 0, .. })
        ));
        s.act(AppAction::Playlist(PlaylistAction::Queue));
        let Some(PlayerCommand::Append { items }) = s.last_sent() else {
            panic!("an Append was sent");
        };
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn a_renamed_playlist_that_is_playing_still_shows_as_playing() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Play));
        s.act(AppAction::Playlist(PlaylistAction::Rename));
        s.submit("Mix 2");
        assert!(s.playing_now());
    }

    #[test]
    fn a_deleted_playlist_that_was_playing_is_forgotten() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        s.act(AppAction::Playlist(PlaylistAction::Play));
        s.act(AppAction::Playlist(PlaylistAction::Delete));
        // A new playlist of the same name is not the one that was playing.
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        assert!(!s.playing_now());
    }

    #[test]
    fn a_playlist_acts_on_its_rows_before_a_frame_shows_it() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.act(AppAction::Open(Page::Playlist("Mix".into())));
        s.act(AppAction::Playlist(PlaylistAction::Play));
        assert!(matches!(s.last_sent(), Some(PlayerCommand::Play { .. })));
    }
}
