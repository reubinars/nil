//! Now-playing state, reduced from player commands and events.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use bp_core::{PathKind, PlaybackPath};
use bp_engine::Event;

use crate::backend::{PlayerCommand, PlayerEvent, QueueItem};

use super::play_queue::{By, Effect, PlayQueue, PreparedCommand, QueueEdit, UpcomingEdits};
use crate::plugins::rpc::{Call, RpcError};

/// `Previous` past this position restarts the current track.
const RESTART_AFTER: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Badge {
    #[default]
    Idle,
    /// A command is (re)starting the stream.
    Opening,
    BitPerfect,
    /// A lossy source: what reaches the DAC is decoded, not the original samples.
    NotBitPerfect {
        cause: String,
    },
}

#[derive(Debug, Default)]
pub struct NowPlaying {
    play_queue: PlayQueue,
    pub position: Duration,
    pub duration: Option<Duration>,
    pub path: Option<PlaybackPath>,
    pub paused: bool,
    pub badge: Badge,
    pub underruns: u64,
    pub fatal: Option<String>,
    pub track_errors: HashMap<PathBuf, String>,
}

// The queue readers stay here while the views and plugin bridge read `NowPlaying` alone;
// the app model (part B) gives them their own Data.
impl NowPlaying {
    /// The play queue's tracks; see [`PlayQueue::items`].
    pub fn queue(&self) -> &[QueueItem] {
        self.play_queue.items()
    }

    /// See [`PlayQueue::index`]. Still set after a fatal error, for Retry.
    pub fn index(&self) -> Option<usize> {
        self.play_queue.index()
    }

    /// The queue entry at [`index`](Self::index).
    pub fn current_item(&self) -> Option<&QueueItem> {
        self.play_queue.current()
    }

    /// The queue position actually playing or paused: none after a fatal error, which
    /// leaves the index set with nothing playing.
    pub fn active_index(&self) -> Option<usize> {
        self.index().filter(|_| self.fatal.is_none())
    }

    /// Makes a queue edit asked for `by` Now Playing or a plugin; see [`PlayQueue::edit`].
    pub(crate) fn edit_queue(&mut self, edit: QueueEdit, by: By) -> Vec<Effect> {
        self.play_queue.edit(edit, by, self.fatal.is_some())
    }

    /// See [`PlayQueue::plugin_edit`].
    pub(crate) fn plugin_edit(&self, call: &Call) -> Result<QueueEdit, RpcError> {
        self.play_queue.plugin_edit(call, self.fatal.is_some())
    }

    /// See [`PlayQueue::upcoming_edits`].
    pub fn upcoming_edits(&self, selected: &[usize]) -> UpcomingEdits {
        self.play_queue
            .upcoming_edits(selected, self.fatal.is_some())
    }

    /// See [`PlayQueue::release_held`].
    pub(crate) fn release_held(&mut self) -> Vec<Effect> {
        self.play_queue.release_held(self.fatal.is_some())
    }

    /// Prepares the command in the play queue and updates the playback readouts.
    pub fn prepare_command(&mut self, command: PlayerCommand) -> PreparedCommand {
        let prepared = self.play_queue.prepare(command, self.fatal.is_some());
        if prepared.starts_queue {
            self.position = Duration::ZERO;
            self.duration = self.current_item().map(|item| item.duration);
            self.paused = false;
            self.opening();
            return prepared;
        }
        match &prepared.command {
            // These restart a stream; with nothing playing the player ignores them.
            PlayerCommand::Next => {
                if self.index().is_some() {
                    self.opening();
                }
            }
            // A stopped player (after a fatal error) only switches devices; Retry stays.
            // Re-probe is only offered for the selected device, which the player reopens
            // after probing.
            PlayerCommand::SelectDevice { .. } | PlayerCommand::Reprobe { .. } => {
                if self.index().is_some() && self.fatal.is_none() {
                    self.badge = Badge::Opening;
                }
            }
            PlayerCommand::Previous => {
                if self.index().is_some() {
                    if self.position > RESTART_AFTER {
                        self.position = Duration::ZERO;
                    }
                    self.opening();
                }
            }
            PlayerCommand::Seek { position } => {
                if self.index().is_some() {
                    self.position = *position;
                    self.opening();
                }
            }
            PlayerCommand::Stop => {
                self.badge = Badge::Idle;
                self.paused = false;
            }
            _ => {}
        }
        prepared
    }

    fn opening(&mut self) {
        self.badge = Badge::Opening;
        self.fatal = None;
    }

    /// Applies a player event, and says what the app does for it: the play queue's
    /// effects, after the notice for a skipped track.
    pub(crate) fn apply(&mut self, ev: &PlayerEvent) -> Vec<Effect> {
        let PlayerEvent::Engine(ev) = ev else {
            return Vec::new();
        };
        let mut skipped = None;
        match ev {
            // Idempotent: the engine re-emits this for the same track after a seek.
            Event::TrackStarted {
                index,
                playback,
                duration,
                ..
            } => {
                if self.index() != Some(*index) {
                    self.position = Duration::ZERO;
                }
                self.path = Some(*playback);
                self.duration = *duration;
                self.paused = false;
                self.badge = if playback.source.codec.is_lossy() {
                    Badge::NotBitPerfect {
                        cause: format!(
                            "{} is lossy: decoded and rounded to 24-bit",
                            playback.source.codec
                        ),
                    }
                } else {
                    match playback.kind {
                        PathKind::Native | PathKind::Padded { .. } | PathKind::Dop => {
                            Badge::BitPerfect
                        }
                    }
                };
            }
            Event::Position { index, position } => {
                if self.index() == Some(*index) {
                    self.position = *position;
                }
            }
            Event::TrackSkipped {
                index,
                path,
                reason,
            } => {
                let title = match self.queue().get(*index) {
                    Some(item) => item.title.clone(),
                    None => path.display().to_string(),
                };
                skipped = Some(format!("Skipped: {title} — {reason}"));
            }
            Event::Paused => self.paused = true,
            Event::Resumed => self.paused = false,
            Event::QueueFinished => {
                self.badge = Badge::Idle;
                self.paused = false;
            }
            Event::Inserted { .. }
            | Event::Rearranged { .. }
            | Event::RearrangeRefused { .. }
            | Event::DevicesChanged => {}
            Event::Underrun { total } => self.underruns = *total,
            Event::TrackError { path, error, .. } => {
                self.track_errors.insert(path.clone(), error.to_string());
            }
            Event::Error(e) => {
                self.fatal = Some(e.to_string());
                self.badge = Badge::Idle;
                self.paused = false;
            }
        }
        let mut effects = self.play_queue.apply(ev);
        if let Some(text) = skipped {
            effects.insert(0, Effect::Notice { text, undo: None });
        }
        effects
    }

    pub fn is_playing(&self) -> bool {
        self.active_index().is_some() && !self.paused
    }

    /// Replays the queue from the current track after a fatal error.
    pub fn retry_command(&self) -> Option<PlayerCommand> {
        self.fatal.as_ref()?;
        Some(PlayerCommand::Play {
            items: self.queue().to_vec(),
            start: self.index().unwrap_or(0),
        })
    }
}

#[cfg(test)]
mod tests {
    use bp_core::{DeviceFormat, EngineError, SampleEncoding, UnsupportedReason};

    use super::*;
    use crate::state::support::testutil::pcm;

    fn t(secs: f64) -> Duration {
        Duration::from_secs_f64(secs)
    }

    fn items(n: usize) -> Vec<QueueItem> {
        (0..n)
            .map(|i| QueueItem {
                path: PathBuf::from(format!("/music/{i}.flac")),
                source: pcm(44_100, 16),
                duration: Duration::from_secs(120),
                title: if i == 0 { "x".into() } else { format!("t{i}") },
            })
            .collect()
    }

    fn play(n: usize, start: usize) -> PlayerCommand {
        PlayerCommand::Play {
            items: items(n),
            start,
        }
    }

    #[test]
    fn append_when_idle_starts_the_queue() {
        let mut np = NowPlaying::default();
        np.prepare_command(PlayerCommand::Append { items: items(2) });
        assert_eq!(np.queue().len(), 2);
        assert_eq!(np.index(), Some(0));
        assert_eq!(np.badge, Badge::Opening);
    }

    #[test]
    fn append_after_a_fatal_error_replaces_the_queue() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(3, 1));
        np.apply(&engine(Event::Error(EngineError::NoDevice)));
        assert!(np.fatal.is_some());
        np.prepare_command(PlayerCommand::Append { items: items(2) });
        assert_eq!(np.queue().len(), 2);
        assert_eq!(np.index(), Some(0));
        assert!(np.fatal.is_none());
    }

    #[test]
    fn insert_when_stopped_starts_a_fresh_queue() {
        let mut np = NowPlaying::default();
        np.prepare_command(PlayerCommand::Insert { items: items(2) });
        assert_eq!(np.queue().len(), 2);
        assert_eq!(np.index(), Some(0));
        assert_eq!(np.badge, Badge::Opening);
    }

    fn engine(ev: Event) -> PlayerEvent {
        PlayerEvent::Engine(ev)
    }

    fn started(index: usize, kind: PathKind) -> PlayerEvent {
        engine(Event::TrackStarted {
            index,
            path: PathBuf::from(format!("/music/{index}.flac")),
            playback: PlaybackPath {
                source: pcm(44_100, 16),
                device: DeviceFormat {
                    sample_rate: 44_100,
                    channels: 2,
                    encoding: SampleEncoding::Int {
                        container: 24,
                        valid: 24,
                    },
                },
                kind,
            },
            duration: Some(Duration::from_secs(120)),
        })
    }

    fn position(index: usize, secs: f64) -> PlayerEvent {
        engine(Event::Position {
            index,
            position: t(secs),
        })
    }

    #[test]
    fn badge_sequence() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        assert_eq!(np.badge, Badge::Opening);
        np.apply(&started(0, PathKind::Padded { pad_bits: 8 }));
        assert_eq!(np.badge, Badge::BitPerfect);
        np.apply(&engine(Event::QueueFinished));
        assert_eq!(np.badge, Badge::Idle);
        assert_eq!(np.index(), None);
    }

    #[test]
    fn lossy_track_is_not_bit_perfect() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(1, 0));
        let mut ev = started(0, PathKind::Native);
        if let PlayerEvent::Engine(Event::TrackStarted { playback, .. }) = &mut ev {
            playback.source.codec = bp_core::Codec::Aac;
        }
        np.apply(&ev);
        assert_eq!(
            np.badge,
            Badge::NotBitPerfect {
                cause: "AAC is lossy: decoded and rounded to 24-bit".into()
            }
        );
    }

    #[test]
    fn dop_and_native_are_bit_perfect() {
        for kind in [PathKind::Native, PathKind::Dop] {
            let mut np = NowPlaying::default();
            np.prepare_command(play(1, 0));
            np.apply(&started(0, kind));
            assert_eq!(np.badge, Badge::BitPerfect);
            assert!(np.is_playing());
        }
    }

    #[test]
    fn stop_goes_idle() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&started(0, PathKind::Native));
        np.prepare_command(PlayerCommand::Stop);
        assert_eq!(np.badge, Badge::Idle);
        assert_eq!(np.index(), None);
        assert!(!np.is_playing());
    }

    #[test]
    fn a_skip_asks_for_a_notice() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        let reason = UnsupportedReason::DopDisabled;
        let effects = np.apply(&engine(Event::TrackSkipped {
            index: 0,
            path: PathBuf::from("/music/0.flac"),
            reason: reason.clone(),
        }));
        let expected = format!("Skipped: x — {reason}");
        assert_eq!(
            effects.first(),
            Some(&Effect::Notice {
                text: expected,
                undo: None
            })
        );
    }

    #[test]
    fn fatal_error_then_retry() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(3, 0));
        np.apply(&started(1, PathKind::Native));
        np.apply(&engine(Event::Error(EngineError::NoDevice)));
        assert_eq!(np.fatal.as_deref(), Some("no audio device available"));
        assert_eq!(np.badge, Badge::Idle);
        assert!(!np.is_playing());
        assert_eq!(
            np.retry_command(),
            Some(PlayerCommand::Play {
                items: items(3),
                start: 1
            })
        );
        np.prepare_command(np.retry_command().unwrap());
        assert_eq!(np.fatal, None);
        assert_eq!(np.retry_command(), None);
    }

    #[test]
    fn select_device_after_fatal_keeps_retry() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(3, 0));
        np.apply(&started(1, PathKind::Native));
        np.apply(&engine(Event::Error(EngineError::NoDevice)));
        np.prepare_command(PlayerCommand::SelectDevice {
            id: bp_core::DeviceId("dac-b".into()),
        });
        assert_eq!(np.badge, Badge::Idle);
        assert!(np.fatal.is_some());
        assert!(np.retry_command().is_some());
    }

    #[test]
    fn track_errors_and_underruns_are_recorded() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&engine(Event::TrackError {
            index: 0,
            path: PathBuf::from("/music/0.flac"),
            error: bp_core::DecodeError::Corrupt("bad frame".into()),
        }));
        np.apply(&engine(Event::Underrun { total: 4 }));
        assert_eq!(
            np.track_errors
                .get(&PathBuf::from("/music/0.flac"))
                .map(String::as_str),
            Some("corrupt file: bad frame")
        );
        assert_eq!(np.underruns, 4);
    }

    #[test]
    fn pause_and_resume() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(1, 0));
        np.apply(&started(0, PathKind::Native));
        np.apply(&engine(Event::Paused));
        assert!(np.paused);
        assert!(!np.is_playing());
        np.apply(&engine(Event::Resumed));
        assert!(!np.paused);
    }

    #[test]
    fn stale_position_is_ignored() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&started(0, PathKind::Native));
        np.apply(&position(0, 1.0));
        np.apply(&started(1, PathKind::Native));
        assert_eq!(np.position, Duration::ZERO);
        np.apply(&position(0, 1.25));
        assert_eq!(np.position, Duration::ZERO);
        np.apply(&position(1, 0.25));
        assert_eq!(np.position, t(0.25));
    }

    #[test]
    fn seek_restart_does_not_reset_position() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&started(0, PathKind::Native));
        np.apply(&position(0, 5.0));
        np.prepare_command(PlayerCommand::Seek { position: t(60.0) });
        assert_eq!(np.position, t(60.0));
        assert_eq!(np.badge, Badge::Opening);
        np.apply(&started(0, PathKind::Native));
        assert_eq!(np.position, t(60.0));
        assert_eq!(np.badge, Badge::BitPerfect);
    }

    #[test]
    fn previous_past_3s_restarts_at_zero() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&started(1, PathKind::Native));
        np.apply(&position(1, 4.0));
        np.prepare_command(PlayerCommand::Previous);
        assert_eq!(np.position, Duration::ZERO);
        np.apply(&started(1, PathKind::Native));
        assert_eq!(np.position, Duration::ZERO);

        np.apply(&position(1, 2.0));
        np.prepare_command(PlayerCommand::Previous);
        assert_eq!(np.position, t(2.0));
    }

    #[test]
    fn reprobe_while_playing_shows_opening_until_the_track_restarts() {
        let reprobe = PlayerCommand::Reprobe {
            id: bp_core::DeviceId("dac-a".into()),
        };
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&started(0, PathKind::Native));
        np.apply(&position(0, 1.0));
        np.prepare_command(reprobe.clone());
        assert_eq!(np.badge, Badge::Opening);
        np.apply(&started(0, PathKind::Native));
        assert_eq!(np.badge, Badge::BitPerfect);
        assert_eq!(np.position, t(1.0));

        // Idle or stopped by a fatal error: nothing restarts.
        let mut idle = NowPlaying::default();
        idle.prepare_command(reprobe.clone());
        assert_eq!(idle.badge, Badge::Idle);
        np.apply(&engine(Event::Error(EngineError::NoDevice)));
        np.prepare_command(reprobe);
        assert_eq!(np.badge, Badge::Idle);
    }

    #[test]
    fn set_dop_while_playing_leaves_the_stream_alone() {
        let mut np = NowPlaying::default();
        np.prepare_command(play(2, 0));
        np.apply(&started(0, PathKind::Dop));
        np.prepare_command(PlayerCommand::SetDop {
            id: bp_core::DeviceId("dac-a".into()),
            enabled: false,
        });
        assert_eq!(np.badge, Badge::BitPerfect);
    }

    #[test]
    fn commands_while_idle_do_not_show_opening() {
        let mut np = NowPlaying::default();
        np.prepare_command(PlayerCommand::SelectDevice {
            id: bp_core::DeviceId("dac-b".into()),
        });
        np.prepare_command(PlayerCommand::Next);
        assert_eq!(np.badge, Badge::Idle);
    }
}
