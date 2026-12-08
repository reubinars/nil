//! The edges of a frame: the poll that takes in what the player, the library, the
//! plugins and the media session sent since the last frame, and the frame's end, which
//! tells plugins and the media session what changed and asks for the next repaint.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::backend::{PlayerEvent, ScanStatus};
use crate::media_session::{self, Snapshot};
use crate::plugins::host::HostEvent;
use crate::plugins::panel::{Panel, Place};
use crate::state::nav::Page;
use crate::state::now_playing::Badge;
use crate::state::play_queue::By;
use crate::state::size_class::SizeClass;
use crate::state::spectrum::FFT_SIZE;

use super::{Effect, Model};

/// Repaint interval while playing, opening a track or scanning.
const TICK: Duration = Duration::from_millis(250);
/// Repaint interval while the spectrum moves.
const SPECTRUM_FRAME: Duration = Duration::from_millis(33);

impl Model {
    /// Once a frame, before anything is drawn: takes in the player's events, the
    /// library's changes, the plugins' calls and panels and the media session's presses;
    /// ends gestures on queue rows that moved, closes Now Playing once the queue has
    /// ended, releases the album page once a grid replaces it and reads the one shown, scopes the selection and
    /// the undo to the page shown, and moves the spectrum to `now`.
    pub fn poll(&mut self, now: Instant) -> Vec<Effect> {
        self.drain_player();
        self.remember_last_played();
        // An edit held while something was in flight is made now.
        let effects = self.now_playing.release_held();
        self.apply_queue_effects(effects);
        self.poll_library();
        self.drain_plugins();
        self.end_queue_gestures();
        self.release_album_page();
        self.load_album_page();
        self.load_artist_page();
        self.close_now_playing_once_ended();
        if *self.nav.current() != self.selection_page {
            self.selection.clear();
            self.drop_undo();
            self.selection_page = self.nav.current().clone();
            // Playlists may have changed from other pages: the tiles are read again.
            if self.selection_page == Page::Playlists {
                self.playlist_tiles = None;
            }
        }
        // Opening or closing Now Playing swaps the list on screen.
        if self.now_playing_open != self.selection_np {
            self.selection.clear();
            self.selection_np = self.now_playing_open;
        }
        // Read once per frame: the top bar and Settings share the result. With no host
        // the list is left as `set_plugin_infos` made it.
        if let Some(host) = &self.plugins {
            self.plugin_infos = host.plugins();
        }
        self.media_presses();
        let window = self
            .player
            .analysis()
            .and_then(|tap| tap.window(FFT_SIZE, now));
        if self.spectrum.update(window.as_ref(), now) {
            self.effects.push(Effect::RepaintAfter(SPECTRUM_FRAME));
        }
        std::mem::take(&mut self.effects)
    }

    /// Once a frame, after everything is drawn: tells plugins and the media session
    /// what the frame changed, and asks for the repaints that keep the screen moving
    /// while nothing else wakes the window.
    pub fn end_frame(&mut self) -> Vec<Effect> {
        self.announce_player();
        self.publish_media();
        // The page drawn this frame has scrolled to the new result.
        self.result_arrived = None;
        let scanning = matches!(self.scan_status, ScanStatus::Scanning { .. });
        if self.now_playing.is_playing()
            || self.now_playing.badge == Badge::Opening
            || scanning
            || self.library_changed
        {
            self.effects.push(Effect::RepaintAfter(TICK));
        }
        // A toast must also go on time when nothing else repaints.
        if let Some(delay) = self.next_toast_expiry() {
            self.effects.push(Effect::RepaintAfter(delay));
        }
        std::mem::take(&mut self.effects)
    }

    /// The shell's word, once a frame before anything is drawn, on how wide the window
    /// is, in points: the size class every view's Data carries follows it.
    pub fn set_window_width(&mut self, width: f32) {
        let class = SizeClass::of_width(width);
        if class != self.size_class {
            self.up_next = None;
        }
        self.size_class = class;
    }

    /// The shell's answer to [`Effect::MediaThumbnail`]: the album's cached thumbnail,
    /// if it is on disk yet. The frame's snapshot goes out with it.
    pub fn media_thumbnail(&mut self, file: Option<PathBuf>) {
        let Some(mut snap) = self.media_pending.take() else {
            return;
        };
        if let Some(track) = &mut snap.track {
            track.art = file;
        }
        self.send_media(snap);
    }

    /// Shows `panel` as the plugin's tab. Public for tests that run without a host.
    pub fn set_panel(&mut self, plugin: String, panel: Panel) -> Vec<Effect> {
        self.put_panel(plugin, panel);
        std::mem::take(&mut self.effects)
    }

    /// The plugin's panel is gone: its tab and pages go with it.
    pub fn remove_panel(&mut self, plugin: &str) -> Vec<Effect> {
        self.drop_panel(plugin);
        std::mem::take(&mut self.effects)
    }

    /// Shows `panel` in the plugin's Settings entry, or removes it. Public for tests
    /// that run without a host.
    pub fn set_settings_panel(&mut self, plugin: String, panel: Option<Panel>) {
        match panel {
            Some(panel) => {
                self.settings_panels.insert(plugin, panel);
            }
            None => {
                self.settings_panels.remove(&plugin);
            }
        }
    }

    fn put_panel(&mut self, plugin: String, panel: Panel) {
        let open = *self.nav.current() == Page::Plugin(plugin.clone());
        if open && super::plugin_page::new_result(self.panels.get(&plugin), &panel) {
            self.result_arrived = Some(plugin.clone());
        }
        let old = self.panels.insert(plugin.clone(), panel);
        self.effects.push(Effect::SyncPanelInputs { plugin, old });
    }

    fn drop_panel(&mut self, plugin: &str) {
        self.panels.remove(plugin);
        self.effects
            .push(Effect::DropPanelInputs(plugin.to_owned()));
        let open = *self.nav.current() == Page::Plugin(plugin.to_owned());
        self.nav.drop_plugin(plugin);
        if open {
            self.effects.push(Effect::RestoreScroll(self.nav.scroll()));
        }
    }

    /// Takes in the player's events: the device list, the end of the queue and what
    /// `NowPlaying` makes of each.
    fn drain_player(&mut self) {
        while let Some(ev) = self.player.try_recv() {
            if matches!(ev, PlayerEvent::DevicesChanged) {
                self.refresh_devices();
                self.restore_device();
            }
            if matches!(ev, PlayerEvent::Engine(bp_engine::Event::QueueFinished)) {
                self.playing_playlist = None;
            }
            let effects = self.now_playing.apply(&ev);
            self.apply_queue_effects(effects);
        }
    }

    /// Handles everything the plugin host has queued: calls get an answer, panels are
    /// kept or dropped.
    fn drain_plugins(&mut self) {
        let Some(host) = &self.plugins else {
            return;
        };
        let mut events = Vec::new();
        while let Some(ev) = host.try_recv() {
            events.push(ev);
        }
        for ev in events {
            match ev {
                HostEvent::Call { plugin, id, call } => {
                    let by = By::Plugin { plugin, id };
                    if let Some(result) = self.answer_call(call, by.clone()) {
                        self.reply(&by, result);
                    }
                }
                HostEvent::Panel {
                    plugin,
                    place: Place::Tab,
                    panel,
                } => match panel {
                    Some(mut panel) => {
                        panel.mark_missing();
                        self.put_panel(plugin, panel);
                    }
                    None => self.drop_panel(&plugin),
                },
                HostEvent::Panel {
                    plugin,
                    place: Place::Settings,
                    panel,
                } => self.set_settings_panel(plugin, panel),
                HostEvent::Changed => {}
            }
        }
    }

    /// Tells Windows' media session what changed this frame. While a track with a
    /// library album plays, the snapshot waits for the shell's thumbnail answer.
    fn publish_media(&mut self) {
        if self.media.is_none() {
            return;
        }
        let status = media_session::status(&self.now_playing);
        let mut album_id = None;
        let title = match status {
            media_session::Status::Stopped => None,
            _ => self
                .now_playing
                .current_item()
                .map(|item| item.title.clone()),
        };
        let track = title.map(|title| {
            let album = self.playing_track_album();
            album_id = album.as_ref().map(|a| a.id);
            let (artist, album) = album.map(|a| (a.artist, a.title)).unwrap_or_default();
            media_session::Track {
                title,
                artist,
                album,
                art: None,
            }
        });
        let snap = Snapshot {
            status,
            track,
            timeline: media_session::timeline(&self.now_playing),
        };
        match album_id {
            Some(id) => {
                self.media_pending = Some(snap);
                self.effects.push(Effect::MediaThumbnail(id));
            }
            None => self.send_media(snap),
        }
    }

    fn send_media(&mut self, snap: Snapshot) {
        let now = self.clock.now();
        if let Some(media) = &mut self.media {
            media.publish(snap, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use bp_core::DeviceId;
    use crossbeam_channel::{Receiver, Sender};

    use crate::backend::mock_player::demo_devices;
    use crate::backend::{PlayerCommand, ScanStatus};
    use crate::media_session::{self, Button, MediaSession, Update};
    use crate::model::test_support::{Setup, open_album, page_titles, setup, setup_with};
    use crate::model::toasts::TOAST_TIME;
    use crate::model::{AppAction, Effect};
    use crate::plugins::panel::Panel;
    use crate::state::nav::Page;
    use crate::views::album_page::PageAction;
    use crate::views::context_menu::{MenuAction, RowAction};
    use crate::views::playlists::PlaylistAction;
    use crate::views::settings::SettingsAction;

    #[test]
    fn queue_rows_that_move_in_now_playing_end_its_gestures() {
        let mut s = setup();
        s.save("Mix", &["One"]);
        s.open_playlist("Mix");
        // Now Playing opens from the bar, which is not moved to the model yet.
        s.model.now_playing_open = true;
        s.act(AppAction::Playlist(PlaylistAction::Play));
        assert_eq!(
            s.model.poll(Instant::now()),
            [Effect::CancelDrag, Effect::ClosePopups]
        );
        assert_eq!(s.model.poll(Instant::now()), []);
    }

    /// Plays the library's first album from its first track and lets the player's
    /// answer in.
    fn play_first_album(s: &mut Setup) {
        open_album(s);
        page_titles(s);
        s.act(AppAction::AlbumPage(PageAction::Play(0)));
        s.model.poll(Instant::now());
    }

    /// A media session for the model, with the ends nil's Windows side would hold: the
    /// updates it would show and the presses it would send.
    fn attach_media(s: &mut Setup) -> (Receiver<Update>, Sender<Button>) {
        let (updates_tx, updates) = crossbeam_channel::unbounded();
        let (presses, presses_rx) = crossbeam_channel::unbounded();
        s.model.media = Some(MediaSession::new(updates_tx, presses_rx));
        (updates, presses)
    }

    #[test]
    fn the_poll_picks_up_a_new_device_list() {
        let mut s = setup();
        let mut devices = demo_devices();
        devices.remove(0);
        s.player.set_devices(devices);
        s.model.poll(Instant::now());
        assert_eq!(s.model.devices.len(), 1);
        assert_eq!(s.model.selected_device, Some(DeviceId("dac-b".into())));
    }

    #[test]
    fn the_poll_picks_up_what_the_player_plays() {
        let mut s = setup_with(&["One"]);
        play_first_album(&mut s);
        assert!(s.model.now_playing().is_playing());
    }

    #[test]
    fn the_poll_runs_presses_from_the_media_session() {
        let mut s = setup_with(&["One"]);
        let (_updates, presses) = attach_media(&mut s);
        play_first_album(&mut s);
        presses.send(Button::Pause).unwrap();
        s.model.poll(Instant::now());
        assert_eq!(s.last_sent(), Some(PlayerCommand::Pause));
    }

    #[test]
    fn the_poll_asks_for_spectrum_frames_while_music_plays() {
        let mut s = setup_with(&["One"]);
        play_first_album(&mut s);
        // The first poll that sees the track playing starts the audio the spectrum reads.
        s.clock.advance(Duration::from_secs(1));
        s.model.poll(Instant::now());
        s.clock.advance(Duration::from_secs(1));
        let effects = s.model.poll(Instant::now());
        assert!(effects.contains(&Effect::RepaintAfter(Duration::from_millis(33))));
    }

    #[test]
    fn a_quiet_spectrum_asks_for_no_frames() {
        let mut s = setup();
        assert_eq!(s.model.poll(Instant::now()), []);
    }

    #[test]
    fn the_frame_end_asks_for_a_tick_while_playing() {
        let mut s = setup_with(&["One"]);
        play_first_album(&mut s);
        assert!(
            s.model
                .end_frame()
                .contains(&Effect::RepaintAfter(Duration::from_millis(250)))
        );
    }

    #[test]
    fn the_frame_end_asks_for_a_tick_while_scanning() {
        let mut s = setup();
        s.act(AppAction::Open(Page::Settings));
        s.library
            .set_scan_status(ScanStatus::Scanning { done: 0, total: 2 });
        s.model.poll(Instant::now());
        s.model.settings_data();
        assert_eq!(
            s.model.end_frame(),
            [Effect::RepaintAfter(Duration::from_millis(250))]
        );
    }

    #[test]
    fn a_rescan_from_settings_ticks_until_the_poll_sees_it_done() {
        let mut s = setup();
        s.act(AppAction::Open(Page::Settings));
        s.act(AppAction::Settings(SettingsAction::Rescan));
        // The scan may finish before the next poll: the tick keeps the frames coming.
        assert_eq!(
            s.model.end_frame(),
            [Effect::RepaintAfter(Duration::from_millis(250))]
        );
        s.model.poll(Instant::now());
        assert_eq!(s.model.end_frame(), []);
    }

    #[test]
    fn an_idle_frame_end_asks_for_nothing() {
        let mut s = setup();
        assert_eq!(s.model.end_frame(), []);
    }

    #[test]
    fn the_frame_end_repaints_when_the_notice_goes() {
        let mut s = setup();
        s.save("Mix", &["One", "Two"]);
        s.open_playlist("Mix");
        s.row(RowAction::Menu(vec![0], MenuAction::Remove));
        assert_eq!(s.model.end_frame(), [Effect::RepaintAfter(TOAST_TIME)]);
        s.clock.advance(Duration::from_secs(1));
        assert_eq!(
            s.model.end_frame(),
            [Effect::RepaintAfter(TOAST_TIME - Duration::from_secs(1))]
        );
        s.clock.advance(TOAST_TIME);
        assert_eq!(s.model.end_frame(), []);
    }

    #[test]
    fn the_media_session_shows_the_playing_track_with_the_thumbnail_the_shell_found() {
        let mut s = setup_with(&["One"]);
        let (updates, _presses) = attach_media(&mut s);
        play_first_album(&mut s);
        let album = s.model.library.albums(None)[0].id;
        let effects = s.model.end_frame();
        assert!(effects.contains(&Effect::MediaThumbnail(album)));
        // Nothing goes out until the shell answers.
        assert!(updates.try_recv().is_err());
        let thumb = PathBuf::from("/thumbs/first.png");
        s.model.media_thumbnail(Some(thumb.clone()));
        let track = updates.try_iter().find_map(|u| match u {
            Update::Track(track) => Some(track),
            _ => None,
        });
        let track = track.flatten().expect("a track went out");
        assert_eq!(track.title, "One");
        assert_eq!(track.album, "First");
        assert_eq!(track.art, Some(thumb));
    }

    #[test]
    fn a_stopped_player_needs_no_media_thumbnail() {
        let mut s = setup();
        let (updates, _presses) = attach_media(&mut s);
        assert_eq!(s.model.end_frame(), []);
        assert!(
            updates
                .try_iter()
                .any(|u| u == Update::Status(media_session::Status::Stopped))
        );
    }

    #[test]
    fn a_new_panel_has_its_inputs_synced_against_the_one_it_replaces() {
        let mut s = setup();
        let first = Panel { elements: vec![] };
        let effects = s.model.set_panel("dj".into(), first.clone());
        assert_eq!(
            effects,
            [Effect::SyncPanelInputs {
                plugin: "dj".into(),
                old: None
            }]
        );
        let effects = s.model.set_panel("dj".into(), Panel { elements: vec![] });
        assert_eq!(
            effects,
            [Effect::SyncPanelInputs {
                plugin: "dj".into(),
                old: Some(first)
            }]
        );
    }

    #[test]
    fn removing_the_open_plugin_page_goes_back_and_drops_its_inputs() {
        let mut s = setup();
        s.model.set_panel("dj".into(), Panel { elements: vec![] });
        s.act(AppAction::Open(Page::Plugin("dj".into())));
        let effects = s.model.remove_panel("dj");
        assert_eq!(*s.model.nav().current(), Page::Home);
        assert_eq!(
            effects,
            [
                Effect::DropPanelInputs("dj".into()),
                Effect::RestoreScroll(0.0)
            ]
        );
        assert!(!s.model.panels.contains_key("dj"));
    }
}
