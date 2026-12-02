//! The play queue: nil's copy of the engine's queue, the track playing now, and the
//! inserts and queue edits sent to the engine and not yet answered.

use std::collections::VecDeque;

use bp_engine::{Event, RearrangeRefusal};
use serde_json::{Value, json};

use crate::backend::{PlayerCommand, QueueItem};
use crate::catalog::path_key;
use crate::plugins::rpc::{Call, RpcError};
use queue_edit::EditKind;

/// The edits as pure functions over the upcoming rows; only the play queue makes them.
mod queue_edit;

/// The notice for an undo that can't be made.
pub(crate) const MOVED_ON: &str = "The queue moved on. Can't undo.";
/// The notice for an edit the engine refused because the queue changed under it.
pub(crate) const CHANGED: &str = "The queue changed. Try again.";

/// Mirrors the engine's queue from the commands sent to it and the events it answers with.
/// It never sends anything itself and never reads the clock: what to do comes back as
/// [`Effect`]s.
#[derive(Debug, Default)]
pub struct PlayQueue {
    items: Vec<QueueItem>,
    index: Option<usize>,
    /// Every insert and queue edit sent and not yet answered, in send order.
    in_flight: VecDeque<InFlight>,
    /// A queue edit made while something was in flight; made once nothing is.
    held: Option<Held>,
}

/// A queue edit held until nothing is in flight, and who asked for it.
#[derive(Debug)]
struct Held {
    edit: QueueEdit,
    by: By,
}

/// Something sent to the engine and waiting for its answer.
#[derive(Debug)]
struct InFlight {
    sent: Sent,
    /// Play, Stop, the queue's end or a fatal error came after it was sent. It still takes
    /// its own answer, so that answer can't be read as a newer entry's, and the answer is
    /// ignored.
    void: bool,
}

#[derive(Debug)]
enum Sent {
    /// Tracks to splice in once the engine says where they went.
    Insert(Vec<QueueItem>),
    /// A queue edit, sent as one rearrange.
    Edit(Ticket),
}

/// A queue edit as sent, and what its answer is for.
#[derive(Debug)]
pub(crate) struct Ticket {
    from: usize,
    /// The tracks from `from` on as sent (the rearrange's `expected`).
    before: Vec<QueueItem>,
    /// What replaces them (the rearrange's `items`).
    after: Vec<QueueItem>,
    kind: EditKind,
    by: By,
    /// The queue indices where a move's or play next's rows land.
    moved: Vec<usize>,
    /// The position in `before` each row of `after` came from, so an edit held behind
    /// this one can follow its rows; None if that is not known.
    order: Option<Vec<usize>>,
}

/// Who asked for a queue edit.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum By {
    NowPlaying,
    /// A plugin call: the host's `plugin` and call `id` for it.
    Plugin {
        plugin: String,
        id: serde_json::Value,
    },
}

/// A queue edit, made in Now Playing or by a plugin; rows are queue indices.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum QueueEdit {
    Remove(Vec<usize>),
    PlayNext(Vec<usize>),
    /// The rows dragged in front of queue row `gap` (a drop between rows, `0..=len`).
    Move {
        rows: Vec<usize>,
        gap: usize,
    },
    /// Every upcoming row.
    Clear,
    /// Puts back what an earlier queue edit changed, from its undo record.
    Undo(QueueUndo),
}

impl QueueEdit {
    /// The rows it is for; None for a clear, which is for whatever is upcoming, and for
    /// an undo, which is checked against the queue when it is made.
    fn rows_mut(&mut self) -> Option<&mut Vec<usize>> {
        match self {
            QueueEdit::Remove(rows) | QueueEdit::PlayNext(rows) | QueueEdit::Move { rows, .. } => {
                Some(rows)
            }
            QueueEdit::Clear | QueueEdit::Undo(_) => None,
        }
    }

    /// Whether a row it names, or a move's gap, is at or before the current track, for
    /// upcoming rows starting at queue row `from`.
    fn reaches_before(&self, from: usize) -> bool {
        let gap = match self {
            QueueEdit::Move { gap, .. } => Some(*gap),
            _ => None,
        };
        let rows = match self {
            QueueEdit::Remove(rows) | QueueEdit::PlayNext(rows) | QueueEdit::Move { rows, .. } => {
                rows.as_slice()
            }
            QueueEdit::Clear | QueueEdit::Undo(_) => &[],
        };
        rows.iter().any(|&r| r < from) || gap.is_some_and(|g| g < from)
    }

    /// Follows rows (and a move's gap) pushed down by `count` tracks inserted at queue
    /// index `at`.
    fn shift(&mut self, at: usize, count: usize) {
        for r in self.rows_mut().into_iter().flatten() {
            if *r >= at {
                *r += count;
            }
        }
        if let QueueEdit::Move { gap, .. } = self
            && *gap >= at
        {
            *gap += count;
        }
    }

    /// Follows its rows (and a move's gap, see [`queue_edit::remap_gap`]) through an
    /// answered edit that replaced the `before_len` rows at `from` with rows from positions
    /// `order` (see [`queue_edit::remap`]). Rows that edit removed drop out; false if none
    /// is left. A clear or an undo has no rows to follow and is always kept.
    fn follow(&mut self, from: usize, before_len: usize, order: &[usize]) -> bool {
        if let QueueEdit::Move { gap, .. } = self {
            *gap = queue_edit::remap_gap(from, before_len, order, *gap);
        }
        let Some(rows) = self.rows_mut() else {
            return true;
        };
        *rows = queue_edit::remap(from, before_len, order, rows);
        !rows.is_empty()
    }
}

/// What Undo puts back after a queue edit: the tracks from `from` on before and after it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct QueueUndo {
    pub from: usize,
    pub before: Vec<QueueItem>,
    pub after: Vec<QueueItem>,
}

/// What the app does for the play queue, in order.
#[derive(Debug, PartialEq)]
pub(crate) enum Effect {
    /// Send this to the engine; the play queue has already recorded it.
    Send(PlayerCommand),
    /// Show this notice. `undo` is what Undo would put back, if the app keeps it.
    Notice {
        text: String,
        undo: Option<QueueUndo>,
    },
    /// Take the notice down.
    HideNotice,
    /// Forget the Undo, whatever it is for.
    DropUndo,
    /// Forget the Undo if it is for a queue edit.
    DropQueueUndo,
    /// The queue's rows moved: a drag or row menu on them ends. The queue selection is
    /// cleared, or with `select`, becomes those rows.
    RowsMoved { select: Option<Vec<usize>> },
    /// Answer the plugin call `by`.
    Reply {
        by: By,
        result: Result<Value, RpcError>,
    },
}

/// What [`PlayQueue::prepare`] hands back for the caller to act on.
pub struct PreparedCommand {
    /// The command to send to the engine.
    pub command: PlayerCommand,
    /// The command replaces the queue: old row indices no longer mean anything.
    pub starts_queue: bool,
    /// What the app does first: a new queue or a stop voids everything in flight.
    pub(crate) effects: Vec<Effect>,
}

/// A plugin's reply to its applied edit; a clear says how many tracks went.
fn edit_done(kind: EditKind, removed: usize) -> Value {
    match kind {
        EditKind::Clear { .. } => json!({ "removed": removed }),
        _ => json!({}),
    }
}

/// `data.reason` of the reply to a plugin edit the engine refused.
fn reason(r: RearrangeRefusal) -> &'static str {
    match r {
        RearrangeRefusal::Started => "started",
        RearrangeRefusal::Changed => "changed",
        RearrangeRefusal::Stopped => "stopped",
    }
}

/// The reply refusing the plugin call `by`, `why`; nothing for an edit made in Now
/// Playing, which needs no answer.
fn refuse(by: By, why: &str) -> Vec<Effect> {
    match by {
        By::NowPlaying => Vec::new(),
        By::Plugin { .. } => vec![Effect::Reply {
            by,
            result: Err(RpcError::queue_changed(why)),
        }],
    }
}

/// What the upcoming rows allow, for Now Playing: which rows drag, whether Clear
/// upcoming shows, and which row-menu items are enabled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpcomingEdits {
    /// The first upcoming row; None with nothing playing or after a fatal error.
    first: Option<usize>,
    /// How many upcoming rows there are.
    len: usize,
    /// How many upcoming rows from the first on are the same track: Play next on one of
    /// them changes nothing.
    same_run: usize,
    /// The menu of a selected row, which is for the whole selection.
    selected: (usize, bool),
}

impl UpcomingEdits {
    /// The first upcoming row: it and the rows after it drag. None with nothing playing
    /// or after a fatal error.
    pub fn first(&self) -> Option<usize> {
        self.first
    }

    /// Whether any row is upcoming, for Clear upcoming.
    pub fn any(&self) -> bool {
        self.len > 0
    }

    /// For the menu of queue row `row` (`selected` if it is in the queue selection, so
    /// the menu is for the selection): how many of its rows are upcoming, and whether
    /// Play next would change the queue.
    pub fn row_menu(&self, row: usize, selected: bool) -> (usize, bool) {
        if selected {
            return self.selected;
        }
        match self.first {
            Some(first) if (first..first + self.len).contains(&row) => {
                (1, row - first >= self.same_run)
            }
            _ => (0, false),
        }
    }
}

/// "1 track", "3 tracks".
fn tracks(n: usize) -> String {
    if n == 1 {
        "1 track".to_owned()
    } else {
        format!("{n} tracks")
    }
}

impl PlayQueue {
    /// Every track in the queue, played or not.
    pub fn items(&self) -> &[QueueItem] {
        &self.items
    }

    /// The track playing or paused now; `None` once the queue has ended or stopped.
    pub fn index(&self) -> Option<usize> {
        self.index
    }

    /// The queue entry at [`index`](Self::index).
    pub fn current(&self) -> Option<&QueueItem> {
        self.items.get(self.index?)
    }

    /// What the upcoming rows allow, for Now Playing, with queue rows `selected` selected.
    /// Nothing is upcoming with playback `stopped_by_error`.
    pub fn upcoming_edits(&self, selected: &[usize], stopped_by_error: bool) -> UpcomingEdits {
        let Some(tail) = queue_edit::tail(&self.items, self.index).filter(|_| !stopped_by_error)
        else {
            return UpcomingEdits::default();
        };
        let same_run = tail.rows.first().map_or(0, |first| {
            let key = path_key(&first.path);
            tail.rows
                .iter()
                .take_while(|r| path_key(&r.path) == key)
                .count()
        });
        UpcomingEdits {
            first: Some(tail.from),
            len: tail.rows.len(),
            same_run,
            selected: queue_edit::counts(Some(&tail), selected),
        }
    }

    /// Records `command` and returns what to send. `stopped_by_error` says a fatal error
    /// stopped the engine with a track still current: an insert then starts a new queue,
    /// as it does when nothing is playing. Queue edits go through [`edit`](Self::edit).
    pub fn prepare(&mut self, command: PlayerCommand, stopped_by_error: bool) -> PreparedCommand {
        debug_assert!(
            !matches!(command, PlayerCommand::Rearrange { .. }),
            "queue edits go through PlayQueue::edit"
        );
        let stopped = self.index.is_none() || stopped_by_error;
        let mut effects = Vec::new();
        let starts_queue = match &command {
            PlayerCommand::Play { items, start } => {
                effects = self.void_all();
                self.start(items, *start);
                true
            }
            PlayerCommand::Append { items } if !items.is_empty() => {
                if stopped {
                    self.start(items, 0);
                } else {
                    // The engine appends without answering, so the copy changes now.
                    self.items.extend(items.iter().cloned());
                }
                stopped
            }
            PlayerCommand::Insert { items } if !items.is_empty() => {
                if stopped {
                    effects = self.void_all();
                    self.start(items, 0);
                } else {
                    // Spliced only once the engine says where it went.
                    self.in_flight.push_back(InFlight {
                        sent: Sent::Insert(items.clone()),
                        void: false,
                    });
                }
                stopped
            }
            PlayerCommand::Stop => {
                effects = self.void_all();
                self.index = None;
                false
            }
            _ => false,
        };
        PreparedCommand {
            command,
            starts_queue,
            effects,
        }
    }

    /// Checks a plugin's `player.remove`, `player.move` or `player.clear_upcoming`
    /// against the queue the plugin saw, and turns it into the queue edit to make through
    /// [`edit`](Self::edit). In order: bad params (`to` past the end), nothing playing
    /// (`"stopped"`), a row whose index or path does not match the queue (`"changed"`), a
    /// row or `to` at or before the current track (`"started"`). A clear is never
    /// `"changed"`.
    pub(crate) fn plugin_edit(
        &self,
        call: &Call,
        stopped_by_error: bool,
    ) -> Result<QueueEdit, RpcError> {
        let (tracks, to) = match call {
            Call::PlayerRemove { tracks } => (tracks.as_slice(), None),
            Call::PlayerMove { tracks, to } => (tracks.as_slice(), Some(*to)),
            Call::PlayerClearUpcoming => (&[][..], None),
            _ => return Err(RpcError::internal("not a queue edit")),
        };
        if to.is_some_and(|to| to > self.items.len()) {
            return Err(RpcError::bad_params("to is past the end of the queue"));
        }
        let Some(current) = self.index.filter(|_| !stopped_by_error) else {
            return Err(RpcError::queue_changed("stopped"));
        };
        let stale = |(i, path): &(usize, std::path::PathBuf)| {
            self.items
                .get(*i)
                .is_none_or(|item| path_key(&item.path) != path_key(path))
        };
        if tracks.iter().any(stale) {
            return Err(RpcError::queue_changed("changed"));
        }
        let rows: Vec<usize> = tracks.iter().map(|&(i, _)| i).collect();
        let edit = match to {
            Some(gap) => QueueEdit::Move { rows, gap },
            None if matches!(call, Call::PlayerRemove { .. }) => QueueEdit::Remove(rows),
            None => QueueEdit::Clear,
        };
        if edit.reaches_before(current + 1) {
            return Err(RpcError::queue_changed("started"));
        }
        Ok(edit)
    }

    /// Makes `edit`, asked for `by` Now Playing or a plugin, on the upcoming rows. While
    /// an insert or another edit is in flight it is held (a newer one replaces it, and a
    /// plugin whose edit it replaced is told the queue changed) and made by
    /// [`release_held`](Self::release_held). With nothing upcoming to change or with
    /// playback `stopped_by_error`, nothing is sent; a plugin is answered at once.
    pub(crate) fn edit(&mut self, edit: QueueEdit, by: By, stopped_by_error: bool) -> Vec<Effect> {
        // An undo is never held: it goes now, against the queue as it is, and an edit
        // already held is dropped when it is answered.
        if self.settling() && !matches!(edit, QueueEdit::Undo(_)) {
            let effects = self.drop_held("changed");
            self.held = Some(Held { edit, by });
            return effects;
        }
        self.make(edit, by, stopped_by_error)
    }

    /// Forgets the held edit; a plugin that asked for it is told `why`.
    fn drop_held(&mut self, why: &str) -> Vec<Effect> {
        match self.held.take() {
            Some(Held { by, .. }) => refuse(by, why),
            None => Vec::new(),
        }
    }

    /// Plans `edit` on the queue as it is now and sends it.
    fn make(&mut self, edit: QueueEdit, by: By, stopped_by_error: bool) -> Vec<Effect> {
        if let QueueEdit::Undo(undo) = edit {
            return self.make_undo(undo, by);
        }
        let tail = queue_edit::tail(&self.items, self.index).filter(|_| !stopped_by_error);
        let Some(tail) = tail else {
            return refuse(by, "stopped");
        };
        let plugin = matches!(by, By::Plugin { .. });
        // Checked when the plugin asked; the track playing may have moved on since.
        if plugin && edit.reaches_before(tail.from) {
            return refuse(by, "started");
        }
        let (kind, after, order, moved) = match &edit {
            QueueEdit::Remove(rows) => (
                EditKind::Remove,
                queue_edit::remove(&tail, rows),
                queue_edit::remove_order(&tail, rows),
                vec![],
            ),
            QueueEdit::PlayNext(rows) => {
                let (n, _) = queue_edit::counts(Some(&tail), rows);
                let moved = (tail.from..tail.from + n).collect();
                (
                    EditKind::PlayNext,
                    queue_edit::play_next(&tail, rows),
                    queue_edit::play_next_order(&tail, rows),
                    moved,
                )
            }
            QueueEdit::Move { rows, gap } => {
                let order = queue_edit::moved_order(&tail, rows, *gap);
                // Where the upcoming rows land, for the selection and the notice.
                let end = tail.from + tail.rows.len();
                let upcoming: Vec<usize> = rows
                    .iter()
                    .copied()
                    .filter(|r| (tail.from..end).contains(r))
                    .collect();
                let moved = queue_edit::remap(tail.from, tail.rows.len(), &order, &upcoming);
                (
                    EditKind::Move,
                    queue_edit::moved(&tail, rows, *gap),
                    order,
                    moved,
                )
            }
            // Every upcoming row goes, so none of them lands anywhere.
            QueueEdit::Clear => (
                EditKind::Clear { retried: false },
                (!tail.rows.is_empty()).then(Vec::new),
                Vec::new(),
                vec![],
            ),
            QueueEdit::Undo(_) => unreachable!("made by make_undo"),
        };
        // Nothing would change: a plugin is told so at once.
        let Some(after) = after else {
            return match by {
                By::NowPlaying => Vec::new(),
                By::Plugin { .. } => vec![Effect::Reply {
                    by,
                    result: Ok(edit_done(kind, 0)),
                }],
            };
        };
        let ticket = Ticket {
            from: tail.from,
            before: tail.rows.to_vec(),
            after,
            kind,
            by,
            moved,
            order: Some(order),
        };
        // A plugin's edit keeps the undo until it is answered.
        let mut effects = if plugin {
            Vec::new()
        } else {
            vec![Effect::DropUndo]
        };
        effects.push(self.send_edit(ticket));
        effects
    }

    /// Undoes the queue edit `undo` is for: its rows go back as they were, with whatever
    /// was appended since after them. Refused once the current track is at or past where
    /// the edit started, or the rows it left have changed.
    fn make_undo(&mut self, undo: QueueUndo, by: By) -> Vec<Effect> {
        let now = self.items.get(undo.from..).unwrap_or_default();
        let items = if self.index.is_none_or(|c| undo.from <= c) {
            None
        } else {
            queue_edit::undo(now, &undo.before, &undo.after)
        };
        let Some(items) = items else {
            return vec![Effect::Notice {
                text: MOVED_ON.to_owned(),
                undo: None,
            }];
        };
        // Rows an undo puts back came from nowhere in `before`, which an order cannot
        // say: an edit held behind it is dropped.
        let ticket = Ticket {
            from: undo.from,
            before: now.to_vec(),
            after: items,
            kind: EditKind::Undo,
            by,
            moved: Vec::new(),
            order: None,
        };
        vec![self.send_edit(ticket)]
    }

    /// Makes the held edit, once nothing is in flight.
    pub(crate) fn release_held(&mut self, stopped_by_error: bool) -> Vec<Effect> {
        if self.settling() {
            return Vec::new();
        }
        match self.held.take() {
            Some(Held { edit, by }) => self.make(edit, by, stopped_by_error),
            None => Vec::new(),
        }
    }

    /// A clear refused once is sent again, once, for `by`, clearing everything from queue
    /// row `from` on: after the starting track when the next track was starting, from the
    /// next track when a plugin's clear found the queue changed. With nothing left there
    /// nothing is sent: a plugin is told none went, and Now Playing keeps its "Already
    /// starting" notice, with no undo.
    fn clear_again(&mut self, by: By, from: usize) -> Vec<Effect> {
        let before = self.items.get(from..).unwrap_or_default().to_vec();
        if before.is_empty() {
            return match by {
                By::NowPlaying => Vec::new(),
                By::Plugin { .. } => vec![Effect::Reply {
                    by,
                    result: Ok(json!({ "removed": 0 })),
                }],
            };
        }
        vec![self.send_edit(Ticket {
            from,
            before,
            after: Vec::new(),
            kind: EditKind::Clear { retried: true },
            by,
            moved: Vec::new(),
            order: Some(Vec::new()),
        })]
    }

    /// Records `ticket` as in flight and returns the rearrange that carries it.
    fn send_edit(&mut self, ticket: Ticket) -> Effect {
        let command = PlayerCommand::Rearrange {
            from: ticket.from,
            expected: ticket.before.clone(),
            items: ticket.after.clone(),
        };
        self.in_flight.push_back(InFlight {
            sent: Sent::Edit(ticket),
            void: false,
        });
        Effect::Send(command)
    }

    /// True while a live insert or queue edit awaits the engine's answer.
    pub fn settling(&self) -> bool {
        self.in_flight.iter().any(|f| !f.void)
    }

    fn start(&mut self, items: &[QueueItem], start: usize) {
        self.items = items.to_vec();
        self.index = Some(start);
    }

    /// Play, Stop, the queue's end or a fatal error: the queue everything in flight was
    /// for is gone. Each entry is void and still takes its own answer; a plugin waiting on
    /// one, or on the held edit, is told playback stopped now. The held edit and the queue
    /// undo go.
    fn void_all(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        for f in &mut self.in_flight {
            if let (false, Sent::Edit(ticket)) = (f.void, &f.sent)
                && let By::Plugin { .. } = ticket.by
            {
                effects.push(Effect::Reply {
                    by: ticket.by.clone(),
                    result: Err(RpcError::queue_changed("stopped")),
                });
            }
            f.void = true;
        }
        effects.extend(self.drop_held("stopped"));
        effects.push(Effect::DropQueueUndo);
        effects
    }

    /// The queue finished or a fatal error stopped it. The engine only answers inserts
    /// while playing, so inserts in flight are dropped; queue edits are made void.
    fn playback_ended(&mut self) -> Vec<Effect> {
        self.in_flight
            .retain(|f| !matches!(f.sent, Sent::Insert(_)));
        self.void_all()
    }

    /// Takes the oldest entry in flight that `answers` matches.
    fn take_answered(&mut self, answers: impl Fn(&Sent) -> bool) -> Option<InFlight> {
        let at = self.in_flight.iter().position(|f| answers(&f.sent))?;
        self.in_flight.remove(at)
    }

    /// Updates the copy from an engine event, and says what the app does about it.
    pub(crate) fn apply(&mut self, event: &Event) -> Vec<Effect> {
        match *event {
            Event::TrackStarted { index, .. } => self.index = Some(index),
            Event::QueueFinished => {
                self.index = None;
                return self.playback_ended();
            }
            Event::Error(_) => return self.playback_ended(),
            Event::Inserted { at, count } => {
                if let Some(InFlight {
                    sent: Sent::Insert(items),
                    void: false,
                }) = self.take_answered(|s| matches!(s, Sent::Insert(_)))
                {
                    let splice_at = at.min(self.items.len());
                    self.items.splice(splice_at..splice_at, items);
                    if let Some(held) = &mut self.held {
                        held.edit.shift(at, count);
                    }
                    return vec![Effect::RowsMoved { select: None }];
                }
            }
            Event::Rearranged { .. } => return self.answer(None),
            Event::RearrangeRefused { reason, .. } => return self.answer(Some(reason)),
            _ => {}
        }
        Vec::new()
    }

    /// The engine answered the oldest queue edit in flight.
    fn answer(&mut self, refusal: Option<RearrangeRefusal>) -> Vec<Effect> {
        let Some(InFlight {
            sent: Sent::Edit(ticket),
            void: false,
        }) = self.take_answered(|s| matches!(s, Sent::Edit(_)))
        else {
            return Vec::new();
        };
        if refusal.is_none() {
            // Only the rows the engine checked are replaced.
            let end = (ticket.from + ticket.before.len()).min(self.items.len());
            self.items
                .splice(ticket.from.min(end)..end, ticket.after.iter().cloned());
        }
        // An edit held behind this one was made on the queue as it was before it.
        let follow = refusal
            .is_none()
            .then(|| (ticket.from, ticket.before.len(), ticket.order.clone()));
        let mut effects = match ticket.by {
            By::NowPlaying => self.now_playing_answer(ticket, refusal),
            By::Plugin { .. } => self.plugin_answer(ticket, refusal),
        };
        if let Some((from, before_len, order)) = follow
            && let Some(held) = &mut self.held
        {
            match order {
                Some(order) => {
                    if !held.edit.follow(from, before_len, &order) {
                        effects.extend(self.drop_held("changed"));
                    }
                }
                // Rows an undo puts back came from nowhere in `before`, which an order
                // cannot say: the held edit is dropped.
                None => {
                    if held.by == By::NowPlaying {
                        effects.push(Effect::Notice {
                            text: CHANGED.to_owned(),
                            undo: None,
                        });
                    }
                    effects.extend(self.drop_held("changed"));
                }
            }
        }
        effects
    }

    /// The reply to a plugin's edit, once the engine has answered it. An applied edit
    /// shows no notice; the queue undo and a queue selection, made on the rows as they
    /// were, go. A clear refused once is sent again, see [`clear_again`](Self::clear_again).
    fn plugin_answer(&mut self, t: Ticket, refusal: Option<RearrangeRefusal>) -> Vec<Effect> {
        let first_clear = t.kind == (EditKind::Clear { retried: false });
        let result = match refusal {
            None => {
                return vec![
                    Effect::DropQueueUndo,
                    Effect::RowsMoved { select: None },
                    Effect::Reply {
                        by: t.by,
                        result: Ok(edit_done(t.kind, t.before.len())),
                    },
                ];
            }
            // Answered when the clear after the starting track is.
            Some(RearrangeRefusal::Started) if first_clear => {
                return self.clear_again(t.by, t.from + 1);
            }
            // A clear names no rows, so nothing the plugin saw is stale: it is made again
            // on the queue as it is now.
            Some(RearrangeRefusal::Changed) if first_clear => match self.index {
                Some(current) => return self.clear_again(t.by, current + 1),
                None => Err(RpcError::queue_changed("stopped")),
            },
            Some(r) => Err(RpcError::queue_changed(reason(r))),
        };
        vec![Effect::Reply { by: t.by, result }]
    }

    /// The notice, undo record and rows moved for the answer to an edit made in Now
    /// Playing.
    fn now_playing_answer(&mut self, t: Ticket, refusal: Option<RearrangeRefusal>) -> Vec<Effect> {
        let notice = |text: &str| Effect::Notice {
            text: text.to_owned(),
            undo: None,
        };
        let undoing = t.kind == EditKind::Undo;
        match refusal {
            None => {
                let text = match t.kind {
                    EditKind::Remove => {
                        format!("Removed {}", tracks(t.before.len() - t.after.len()))
                    }
                    EditKind::Move => format!("Moved {}", tracks(t.moved.len())),
                    EditKind::PlayNext => format!("Playing {} next", tracks(t.moved.len())),
                    EditKind::Clear { .. } => format!("Cleared {}", tracks(t.before.len())),
                    // The undo's own notice goes; nothing is left to undo. The rows are
                    // back where they were, so a selection made since means nothing.
                    EditKind::Undo => {
                        return vec![Effect::HideNotice, Effect::RowsMoved { select: None }];
                    }
                };
                // The rows moved: a move keeps its rows selected where they landed.
                let select = (t.kind == EditKind::Move).then_some(t.moved);
                vec![
                    Effect::RowsMoved { select },
                    Effect::Notice {
                        text,
                        undo: Some(QueueUndo {
                            from: t.from,
                            before: t.before,
                            after: t.after,
                        }),
                    },
                ]
            }
            Some(RearrangeRefusal::Started | RearrangeRefusal::Changed) if undoing => {
                vec![notice(MOVED_ON)]
            }
            Some(RearrangeRefusal::Started) => {
                let text = match self.items.get(t.from) {
                    Some(item) => format!("Already starting: {}", item.title),
                    None => CHANGED.to_owned(),
                };
                let mut effects = vec![notice(&text)];
                if t.kind == (EditKind::Clear { retried: false }) {
                    effects.extend(self.clear_again(t.by, t.from + 1));
                }
                effects
            }
            Some(RearrangeRefusal::Changed) => vec![notice(CHANGED)],
            // The queue already shows that playback stopped.
            Some(RearrangeRefusal::Stopped) => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
