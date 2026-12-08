//! Queue edits: the play queue checks, plans, holds, voids and answers them, Now Playing's
//! and plugins' alike; the app acts on the effects it returns.

use serde_json::Value;

use crate::plugins::rpc::{Call, RpcError};
use crate::state::play_queue::{By, Effect, QueueEdit};
use crate::state::selection::ListId;

use super::{Model, Undo};

impl Model {
    /// Makes `edit`, asked for in Now Playing, through the play queue.
    pub(crate) fn edit_queue(&mut self, edit: QueueEdit) {
        let effects = self.now_playing.edit_queue(edit, By::NowPlaying);
        self.apply_queue_effects(effects);
    }

    /// Does what the play queue asks, in order.
    pub(crate) fn apply_queue_effects(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Send(cmd) => self.player.send(cmd),
                Effect::Notice { text, undo } => {
                    // Undo works only in Now Playing; closed before the answer, it has none.
                    let undo = undo.filter(|_| self.now_playing_open);
                    let offers_undo = undo.is_some();
                    if let Some(undo) = undo {
                        self.undo = Some(Undo::Queue(undo));
                    }
                    self.notify(text, offers_undo);
                }
                Effect::HideNotice => self.end_undo_toast(),
                Effect::DropUndo => self.drop_undo(),
                Effect::DropQueueUndo => self.drop_queue_undo(),
                Effect::RowsMoved { select: None } => self.clear_queue_selection(),
                Effect::RowsMoved { select: Some(rows) } => {
                    self.queue_rows_moved = true;
                    self.selection.set(&ListId::Queue, rows);
                }
                Effect::Reply { by, result } => self.reply(&by, result),
            }
        }
    }

    /// Makes a plugin's `player.remove`, `player.move` or `player.clear_upcoming`, `by`,
    /// through the same play queue entry point as a Now Playing edit. None while the
    /// engine has yet to answer; a check that fails, or an edit that changes nothing, is
    /// answered now.
    pub(crate) fn plugin_edit(&mut self, call: &Call, by: By) -> Option<Result<Value, RpcError>> {
        let edit = match self.now_playing.plugin_edit(call) {
            Ok(edit) => edit,
            Err(e) => return Some(Err(e)),
        };
        let mut effects = self.now_playing.edit_queue(edit, by.clone());
        let now = effects
            .iter()
            .position(|e| matches!(e, Effect::Reply { by: b, .. } if *b == by));
        let answer = now.map(|i| match effects.remove(i) {
            Effect::Reply { result, .. } => result,
            _ => unreachable!("found as a reply"),
        });
        self.apply_queue_effects(effects);
        answer
    }

    /// Sends the undo record back into the play queue as a queue edit. The undo is used
    /// up either way.
    pub(crate) fn undo_queue(&mut self) {
        let Some(Undo::Queue(undo)) = self.undo.take() else {
            return;
        };
        self.drop_undo();
        self.edit_queue(QueueEdit::Undo(undo));
    }
}
