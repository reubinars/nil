use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;

use super::{By, Effect, PlayQueue, PreparedCommand, QueueEdit, QueueUndo};
use crate::backend::{PlayerCommand, QueueItem};
use crate::plugins::rpc::{Call, RpcError};
use crate::state::support::testutil::pcm;
use bp_engine::{Event, RearrangeRefusal};

fn items(titles: &[&str]) -> Vec<QueueItem> {
    titles
        .iter()
        .map(|title| QueueItem {
            path: PathBuf::from(format!("/music/{title}.flac")),
            source: pcm(44_100, 16),
            duration: Duration::from_secs(120),
            title: (*title).into(),
        })
        .collect()
}

fn titles(queue: &PlayQueue) -> Vec<&str> {
    queue
        .items()
        .iter()
        .map(|item| item.title.as_str())
        .collect()
}

fn play(queue: &mut PlayQueue, titles: &[&str]) {
    queue.prepare(
        PlayerCommand::Play {
            items: items(titles),
            start: 0,
        },
        false,
    );
}

fn insert(queue: &mut PlayQueue, title: &str) -> PreparedCommand {
    queue.prepare(
        PlayerCommand::Insert {
            items: items(&[title]),
        },
        false,
    )
}

fn append(queue: &mut PlayQueue, titles: &[&str]) -> PreparedCommand {
    queue.prepare(
        PlayerCommand::Append {
            items: items(titles),
        },
        false,
    )
}

/// Removes queue rows `rows` from Now Playing.
fn remove(queue: &mut PlayQueue, rows: &[usize]) -> Vec<Effect> {
    queue.edit(QueueEdit::Remove(rows.to_vec()), By::NowPlaying, false)
}

/// The rows-moved signal an answered insert brings.
fn spliced() -> Vec<Effect> {
    vec![Effect::RowsMoved { select: None }]
}

#[test]
fn append_returns_the_command_and_extends_the_queue_immediately() {
    let mut queue = PlayQueue::default();
    let play = PlayerCommand::Play {
        items: items(&["a", "b"]),
        start: 1,
    };
    assert!(queue.prepare(play, false).starts_queue);

    let append = PlayerCommand::Append {
        items: items(&["c", "d"]),
    };
    let prepared = queue.prepare(append.clone(), false);
    assert_eq!(prepared.command, append);
    assert!(!prepared.starts_queue);
    assert_eq!(titles(&queue), ["a", "b", "c", "d"]);
    assert_eq!(queue.index(), Some(1));
    assert_eq!(queue.current().map(|i| i.title.as_str()), Some("b"));
}

#[test]
fn append_after_queue_end_starts_a_new_queue() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b"]);
    queue.apply(&Event::QueueFinished);
    assert!(append(&mut queue, &["c"]).starts_queue);
    assert_eq!(titles(&queue), ["c"]);
    assert_eq!(queue.index(), Some(0));
}

#[test]
fn appending_or_inserting_nothing_changes_nothing() {
    let mut queue = PlayQueue::default();
    assert!(!append(&mut queue, &[]).starts_queue);
    assert!(queue.items().is_empty() && queue.index().is_none());
    play(&mut queue, &["a", "b"]);
    append(&mut queue, &[]);
    queue.prepare(PlayerCommand::Insert { items: vec![] }, false);
    assert_eq!(titles(&queue), ["a", "b"]);
    assert!(!queue.settling());
}

#[test]
fn insert_waits_for_the_engine_and_splices_at_its_reported_position() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    let command = PlayerCommand::Insert {
        items: items(&["x", "y"]),
    };
    let prepared = queue.prepare(command.clone(), false);
    assert_eq!(prepared.command, command);
    assert!(!prepared.starts_queue);
    assert_eq!(titles(&queue), ["a", "b", "c"]);
    assert!(queue.settling());

    assert_eq!(queue.apply(&Event::Inserted { at: 2, count: 2 }), spliced());
    assert_eq!(titles(&queue), ["a", "b", "x", "y", "c"]);
    assert_eq!(queue.index(), Some(0));
    assert!(!queue.settling());
}

#[test]
fn inserted_with_nothing_pending_is_ignored() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b"]);
    assert_eq!(queue.apply(&Event::Inserted { at: 1, count: 1 }), []);
    assert_eq!(titles(&queue), ["a", "b"]);
}

#[test]
fn play_voids_an_insert_and_its_answer_cannot_consume_a_newer_insert() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a"]);
    insert(&mut queue, "old");
    play(&mut queue, &["b", "c"]);
    assert!(!queue.settling());

    insert(&mut queue, "new");
    let answer = Event::Inserted { at: 1, count: 1 };
    assert_eq!(queue.apply(&answer), []);
    assert_eq!(titles(&queue), ["b", "c"]);
    assert!(queue.settling());
    assert_eq!(queue.apply(&answer), spliced());
    assert_eq!(titles(&queue), ["b", "new", "c"]);
}

#[test]
fn stop_voids_an_insert_and_an_insert_while_stopped_starts_a_new_queue() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a"]);
    insert(&mut queue, "old");
    queue.prepare(PlayerCommand::Stop, false);
    assert_eq!(queue.index(), None);
    assert!(!queue.settling());

    let prepared = insert(&mut queue, "b");
    assert_eq!(
        prepared.command,
        PlayerCommand::Insert {
            items: items(&["b"])
        }
    );
    assert!(prepared.starts_queue);
    assert_eq!(queue.index(), Some(0));
    insert(&mut queue, "new");
    let answer = Event::Inserted { at: 1, count: 1 };
    assert_eq!(queue.apply(&answer), []);
    assert_eq!(titles(&queue), ["b"]);
    assert_eq!(queue.apply(&answer), spliced());
    assert_eq!(titles(&queue), ["b", "new"]);
}

#[test]
fn queue_end_drops_inserts_the_engine_will_never_answer() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a"]);
    insert(&mut queue, "old");
    queue.apply(&Event::QueueFinished);
    assert_eq!(queue.index(), None);
    assert!(!queue.settling());

    play(&mut queue, &["b"]);
    insert(&mut queue, "new");
    queue.apply(&Event::Inserted { at: 1, count: 1 });
    assert_eq!(titles(&queue), ["b", "new"]);
}

#[test]
fn fatal_error_drops_inserts_but_keeps_the_current_index_for_retry() {
    let mut queue = PlayQueue::default();
    queue.prepare(
        PlayerCommand::Play {
            items: items(&["a", "b"]),
            start: 1,
        },
        false,
    );
    insert(&mut queue, "old");
    queue.apply(&Event::Error(bp_core::EngineError::NoDevice));
    assert_eq!(queue.index(), Some(1));
    assert!(!queue.settling());
    assert_eq!(titles(&queue), ["a", "b"]);

    let prepared = queue.prepare(
        PlayerCommand::Append {
            items: items(&["c"]),
        },
        true,
    );
    assert!(prepared.starts_queue);
    insert(&mut queue, "new");
    queue.apply(&Event::Inserted { at: 1, count: 1 });
    assert_eq!(titles(&queue), ["c", "new"]);
}

#[test]
fn an_applied_edit_replaces_the_rows_from_its_start() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    assert_eq!(titles(&queue), ["a", "b", "c", "d"]);
    assert!(queue.settling());
    queue.apply(&Event::Rearranged { from: 1 });
    assert_eq!(titles(&queue), ["a", "d"]);
    assert!(!queue.settling());
}

#[test]
fn rearranged_keeps_tracks_appended_after_it_was_sent() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    append(&mut queue, &["y"]);
    queue.apply(&Event::Rearranged { from: 1 });
    assert_eq!(titles(&queue), ["a", "d", "y"]);
}

#[test]
fn a_refused_edit_leaves_the_queue() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    queue.apply(&Event::RearrangeRefused {
        from: 1,
        reason: RearrangeRefusal::Changed,
    });
    assert_eq!(titles(&queue), ["a", "b", "c", "d"]);
    assert!(!queue.settling());
}

#[test]
fn inserts_and_queue_edits_follow_their_own_answers() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    insert(&mut queue, "y");
    queue.apply(&Event::Rearranged { from: 1 });
    assert_eq!(titles(&queue), ["a", "d"]);
    assert!(queue.settling());
    queue.apply(&Event::Inserted { at: 1, count: 1 });
    assert_eq!(titles(&queue), ["a", "y", "d"]);
}

#[test]
fn an_edit_answered_after_play_does_not_touch_the_new_queue() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    play(&mut queue, &["r0", "r1", "r2"]);
    remove(&mut queue, &[1]);
    queue.apply(&Event::Rearranged { from: 1 });
    assert_eq!(titles(&queue), ["r0", "r1", "r2"]);
    queue.apply(&Event::Rearranged { from: 1 });
    assert_eq!(titles(&queue), ["r0", "r2"]);
}

#[test]
fn remove_from_now_playing_is_sent_and_its_answer_offers_undo() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    let all = items(&["a", "b", "c", "d"]);
    let effects = queue.edit(QueueEdit::Remove(vec![2]), By::NowPlaying, false);
    assert_eq!(
        effects,
        [
            Effect::DropUndo,
            Effect::Send(PlayerCommand::Rearrange {
                from: 1,
                expected: all[1..].to_vec(),
                items: vec![all[1].clone(), all[3].clone()],
            }),
        ]
    );
    assert_eq!(titles(&queue), ["a", "b", "c", "d"]);

    let effects = queue.apply(&Event::Rearranged { from: 1 });
    assert_eq!(
        effects,
        [
            Effect::RowsMoved { select: None },
            Effect::Notice {
                text: "Removed 1 track".into(),
                undo: Some(QueueUndo {
                    from: 1,
                    before: all[1..].to_vec(),
                    after: vec![all[1].clone(), all[3].clone()],
                }),
            },
        ]
    );
    assert_eq!(titles(&queue), ["a", "b", "d"]);
}

/// The commands among `effects`.
fn sent(effects: &[Effect]) -> Vec<&PlayerCommand> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Send(command) => Some(command),
            _ => None,
        })
        .collect()
}

/// The notice texts among `effects`.
fn notices(effects: &[Effect]) -> Vec<&str> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Notice { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn refused(reason: RearrangeRefusal) -> Event {
    Event::RearrangeRefused { from: 1, reason }
}

const ANSWERED: Event = Event::Rearranged { from: 1 };

#[test]
fn play_next_and_move_say_how_many_tracks_and_a_move_keeps_its_rows_selected() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    queue.edit(QueueEdit::PlayNext(vec![3]), By::NowPlaying, false);
    let effects = queue.apply(&ANSWERED);
    assert_eq!(effects[0], Effect::RowsMoved { select: None });
    assert_eq!(notices(&effects), ["Playing 1 track next"]);
    assert_eq!(titles(&queue), ["a", "d", "b", "c"]);

    queue.edit(
        QueueEdit::Move {
            rows: vec![1, 2],
            gap: 4,
        },
        By::NowPlaying,
        false,
    );
    let effects = queue.apply(&ANSWERED);
    assert_eq!(
        effects[0],
        Effect::RowsMoved {
            select: Some(vec![2, 3])
        }
    );
    assert_eq!(notices(&effects), ["Moved 2 tracks"]);
    assert_eq!(titles(&queue), ["a", "c", "d", "b"]);
}

#[test]
fn removing_two_rows_says_two_tracks() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    assert_eq!(notices(&queue.apply(&ANSWERED)), ["Removed 2 tracks"]);
}

#[test]
fn clear_takes_every_upcoming_track() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    let effects = queue.edit(QueueEdit::Clear, By::NowPlaying, false);
    assert_eq!(
        sent(&effects),
        [&PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["b", "c"]),
            items: vec![],
        }]
    );
    assert_eq!(notices(&queue.apply(&ANSWERED)), ["Cleared 2 tracks"]);
    assert_eq!(titles(&queue), ["a"]);
}

#[test]
fn an_edit_with_nothing_upcoming_or_after_a_fatal_error_sends_nothing() {
    let mut queue = PlayQueue::default();
    assert_eq!(queue.edit(QueueEdit::Clear, By::NowPlaying, false), []);
    play(&mut queue, &["a"]);
    assert_eq!(queue.edit(QueueEdit::Clear, By::NowPlaying, false), []);
    play(&mut queue, &["a", "b"]);
    assert_eq!(
        queue.edit(QueueEdit::Remove(vec![1]), By::NowPlaying, true),
        []
    );
    assert!(!queue.settling());
}

#[test]
fn an_edit_made_while_an_insert_is_in_flight_is_held_and_follows_the_splice() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    insert(&mut queue, "x");
    assert_eq!(
        queue.edit(QueueEdit::Remove(vec![2]), By::NowPlaying, false),
        []
    );
    assert_eq!(queue.release_held(false), []);

    assert_eq!(queue.apply(&Event::Inserted { at: 1, count: 1 }), spliced());
    let effects = queue.release_held(false);
    assert_eq!(
        sent(&effects),
        [&PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["x", "b", "c", "d"]),
            items: items(&["x", "b", "d"]),
        }]
    );
    queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["a", "x", "b", "d"]);
    assert_eq!(queue.release_held(false), []);
}

#[test]
fn a_held_move_behind_an_insert_lands_where_it_was_dropped() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d", "e"]);
    insert(&mut queue, "x");
    // Dropped above d, as the rows were shown before the insert landed.
    queue.edit(
        QueueEdit::Move {
            rows: vec![4],
            gap: 3,
        },
        By::NowPlaying,
        false,
    );
    queue.apply(&Event::Inserted { at: 1, count: 1 });
    queue.release_held(false);
    let effects = queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["a", "x", "b", "c", "e", "d"]);
    assert_eq!(notices(&effects), ["Moved 1 track"]);
}

#[test]
fn an_edit_held_behind_an_edit_follows_its_rows_through_the_answer() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d", "e"]);
    remove(&mut queue, &[2]);
    remove(&mut queue, &[3]);
    let effects = queue.apply(&ANSWERED);
    assert_eq!(notices(&effects), ["Removed 1 track"]);
    let effects = queue.release_held(false);
    assert_eq!(
        sent(&effects),
        [&PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["b", "d", "e"]),
            items: items(&["b", "e"]),
        }]
    );
    queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["a", "b", "e"]);
}

#[test]
fn a_held_move_behind_an_edit_lands_where_it_was_dropped() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d", "e"]);
    remove(&mut queue, &[2]);
    // Dropped above d, as the rows were shown before the remove was answered.
    queue.edit(
        QueueEdit::Move {
            rows: vec![4],
            gap: 3,
        },
        By::NowPlaying,
        false,
    );
    queue.apply(&ANSWERED);
    queue.release_held(false);
    let effects = queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["a", "b", "e", "d"]);
    assert_eq!(notices(&effects), ["Moved 1 track"]);
}

#[test]
fn a_newer_held_edit_replaces_the_older_one() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    insert(&mut queue, "x");
    remove(&mut queue, &[1]);
    remove(&mut queue, &[3]);
    queue.apply(&Event::Inserted { at: 4, count: 1 });
    queue.release_held(false);
    queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["a", "b", "c", "x"]);
    assert_eq!(queue.release_held(false), []);
}

#[test]
fn an_edit_held_on_a_row_the_answered_edit_removed_is_dropped() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[2]);
    queue.edit(QueueEdit::PlayNext(vec![2]), By::NowPlaying, false);
    queue.apply(&ANSWERED);
    assert_eq!(queue.release_held(false), []);
    assert_eq!(titles(&queue), ["a", "b", "d"]);
}

#[test]
fn an_edit_answered_after_play_is_ignored_and_play_drops_the_held_edit() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    remove(&mut queue, &[1]);
    remove(&mut queue, &[2]);
    let prepared = queue.prepare(
        PlayerCommand::Play {
            items: items(&["r0", "r1", "r2"]),
            start: 0,
        },
        false,
    );
    assert_eq!(prepared.effects, [Effect::DropQueueUndo]);
    assert_eq!(queue.apply(&ANSWERED), []);
    assert_eq!(titles(&queue), ["r0", "r1", "r2"]);
    assert_eq!(queue.release_held(false), []);
}

#[test]
fn stop_queue_end_and_a_fatal_error_void_edits_in_flight() {
    let end_playback = [
        |q: &mut PlayQueue| q.prepare(PlayerCommand::Stop, false).effects,
        |q: &mut PlayQueue| q.apply(&Event::QueueFinished),
        |q: &mut PlayQueue| q.apply(&Event::Error(bp_core::EngineError::NoDevice)),
    ];
    for end in end_playback {
        let mut queue = PlayQueue::default();
        play(&mut queue, &["a", "b", "c"]);
        remove(&mut queue, &[1]);
        remove(&mut queue, &[2]);
        assert_eq!(end(&mut queue), [Effect::DropQueueUndo]);
        assert!(!queue.settling());
        assert_eq!(queue.apply(&ANSWERED), []);
        assert_eq!(queue.release_held(false), []);
    }
}

#[test]
fn an_edit_held_behind_an_insert_ignores_a_void_insert_answer() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b"]);
    insert(&mut queue, "old");
    play(&mut queue, &["c", "d", "e", "f"]);
    insert(&mut queue, "x");
    remove(&mut queue, &[3]);
    // The void insert's answer: the held edit must wait for the next one.
    queue.apply(&Event::Inserted { at: 1, count: 1 });
    assert_eq!(queue.release_held(false), []);
    queue.apply(&Event::Inserted { at: 1, count: 1 });
    queue.release_held(false);
    queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["c", "x", "d", "e"]);
}

#[test]
fn an_answer_with_nothing_in_flight_is_ignored() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b"]);
    assert_eq!(queue.apply(&ANSWERED), []);
    assert_eq!(queue.apply(&refused(RearrangeRefusal::Changed)), []);
    assert_eq!(titles(&queue), ["a", "b"]);
}

#[test]
fn a_refused_edit_says_why_and_offers_no_undo() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    remove(&mut queue, &[2]);
    assert_eq!(
        queue.apply(&refused(RearrangeRefusal::Changed)),
        [Effect::Notice {
            text: "The queue changed. Try again.".into(),
            undo: None,
        }]
    );
    remove(&mut queue, &[1]);
    assert_eq!(
        notices(&queue.apply(&refused(RearrangeRefusal::Started))),
        ["Already starting: b"]
    );
    remove(&mut queue, &[1]);
    assert_eq!(queue.apply(&refused(RearrangeRefusal::Stopped)), []);
    assert_eq!(titles(&queue), ["a", "b", "c"]);
}

#[test]
fn a_clear_refused_as_starting_clears_after_the_starting_track() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    queue.edit(QueueEdit::Clear, By::NowPlaying, false);
    let effects = queue.apply(&refused(RearrangeRefusal::Started));
    assert_eq!(notices(&effects), ["Already starting: b"]);
    assert_eq!(
        sent(&effects),
        [&PlayerCommand::Rearrange {
            from: 2,
            expected: items(&["c", "d"]),
            items: vec![],
        }]
    );
    let effects = queue.apply(&Event::Rearranged { from: 2 });
    assert_eq!(notices(&effects), ["Cleared 2 tracks"]);
    assert_eq!(titles(&queue), ["a", "b"]);
}

#[test]
fn a_clear_of_only_the_starting_track_sends_nothing_more() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b"]);
    queue.edit(QueueEdit::Clear, By::NowPlaying, false);
    let effects = queue.apply(&refused(RearrangeRefusal::Started));
    assert_eq!(notices(&effects), ["Already starting: b"]);
    assert!(sent(&effects).is_empty());
    assert!(!queue.settling());
}

// --- Undo ---

/// The undo record the answer to an edit made in Now Playing offers.
fn undo_record(effects: &[Effect]) -> QueueUndo {
    effects
        .iter()
        .find_map(|e| match e {
            Effect::Notice { undo: Some(u), .. } => Some(u.clone()),
            _ => None,
        })
        .expect("an undo record")
}

fn undo(queue: &mut PlayQueue, record: QueueUndo) -> Vec<Effect> {
    queue.edit(QueueEdit::Undo(record), By::NowPlaying, false)
}

#[test]
fn undo_puts_the_rows_back_with_tracks_appended_since_after_them() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    append(&mut queue, &["y"]);
    assert_eq!(
        undo(&mut queue, record),
        [Effect::Send(PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["d", "y"]),
            items: items(&["b", "c", "d", "y"]),
        })]
    );
    assert_eq!(
        queue.apply(&ANSWERED),
        [Effect::HideNotice, Effect::RowsMoved { select: None }]
    );
    assert_eq!(titles(&queue), ["a", "b", "c", "d", "y"]);
}

#[test]
fn undo_after_the_queue_moved_on_says_so_and_sends_nothing() {
    let moved_on = [Effect::Notice {
        text: "The queue moved on. Can't undo.".into(),
        undo: None,
    }];
    // The track playing reached where the edit started.
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    remove(&mut queue, &[2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    queue.apply(&started(1));
    assert_eq!(undo(&mut queue, record), moved_on);
    // The rows the edit left changed.
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    remove(&mut queue, &[1]);
    queue.apply(&ANSWERED);
    assert_eq!(undo(&mut queue, record), moved_on);
    assert!(!queue.settling());
}

#[test]
fn undo_the_engine_refuses_says_the_queue_moved_on() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    remove(&mut queue, &[2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    undo(&mut queue, record);
    assert_eq!(
        notices(&queue.apply(&refused(RearrangeRefusal::Started))),
        ["The queue moved on. Can't undo."]
    );
}

#[test]
fn an_undo_is_sent_at_once_even_while_something_is_in_flight() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[1, 2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    insert(&mut queue, "y");
    assert!(queue.settling());
    let effects = undo(&mut queue, record);
    assert!(
        matches!(
            effects[..],
            [Effect::Send(PlayerCommand::Rearrange { from: 1, .. })]
        ),
        "{effects:?}"
    );
}

#[test]
fn an_edit_held_before_an_undo_is_dropped_with_a_notice_when_the_undo_is_answered() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    remove(&mut queue, &[1]);
    assert_eq!(remove(&mut queue, &[2]), []);
    assert!(matches!(undo(&mut queue, record)[..], [Effect::Send(_)]));
    queue.apply(&ANSWERED);
    assert_eq!(
        queue.apply(&ANSWERED),
        [
            Effect::HideNotice,
            Effect::RowsMoved { select: None },
            Effect::Notice {
                text: "The queue changed. Try again.".into(),
                undo: None,
            },
        ]
    );
    assert_eq!(queue.release_held(false), []);
}

#[test]
fn an_edit_held_behind_an_undo_is_dropped_with_a_notice() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[2]);
    let record = undo_record(&queue.apply(&ANSWERED));
    undo(&mut queue, record);
    remove(&mut queue, &[1]);
    assert_eq!(
        queue.apply(&ANSWERED),
        [
            Effect::HideNotice,
            Effect::RowsMoved { select: None },
            Effect::Notice {
                text: "The queue changed. Try again.".into(),
                undo: None,
            },
        ]
    );
    assert_eq!(queue.release_held(false), []);
}

// --- What Now Playing offers ---

#[test]
fn the_row_menu_offers_remove_for_upcoming_rows_and_play_next_where_it_changes_something() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    let edits = queue.upcoming_edits(&[], false);
    assert_eq!(edits.first(), Some(1));
    assert_eq!(edits.row_menu(0, false), (0, false));
    // b is next already.
    assert_eq!(edits.row_menu(1, false), (1, false));
    assert_eq!(edits.row_menu(3, false), (1, true));
    // A selected row's menu is for the whole selection.
    let edits = queue.upcoming_edits(&[0, 2, 3], false);
    assert_eq!(edits.row_menu(2, true), (2, true));
    assert_eq!(edits.row_menu(1, false), (1, false));
    let edits = queue.upcoming_edits(&[1], false);
    assert_eq!(edits.row_menu(1, true), (1, false));
}

#[test]
fn play_next_on_a_copy_of_the_next_track_changes_nothing() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "b", "c", "b"]);
    let edits = queue.upcoming_edits(&[], false);
    assert_eq!(edits.row_menu(2, false), (1, false));
    assert_eq!(edits.row_menu(4, false), (1, true));
}

#[test]
fn nothing_is_upcoming_when_stopped_after_a_fatal_error_or_at_the_last_track() {
    let mut queue = PlayQueue::default();
    assert_eq!(queue.upcoming_edits(&[], false).first(), None);
    play(&mut queue, &["a", "b"]);
    let edits = queue.upcoming_edits(&[1], true);
    assert_eq!(edits.first(), None);
    assert!(!edits.any());
    assert_eq!(edits.row_menu(1, true), (0, false));
    assert!(queue.upcoming_edits(&[], false).any());
    play(&mut queue, &["a"]);
    let edits = queue.upcoming_edits(&[], false);
    assert_eq!(edits.first(), Some(1));
    assert!(!edits.any());
}

// --- Plugin queue edits ---

fn plugin() -> By {
    By::Plugin {
        plugin: "dj".into(),
        id: json!(7),
    }
}

fn path(title: &str) -> PathBuf {
    PathBuf::from(format!("/music/{title}.flac"))
}

/// A plugin's queue-edit call, as the app passes it: checked against the queue the
/// plugin saw, then made through the same entry point as a Now Playing edit; a check
/// that fails is answered at once.
fn ask(queue: &mut PlayQueue, call: Call) -> Vec<Effect> {
    match queue.plugin_edit(&call, false) {
        Ok(edit) => queue.edit(edit, plugin(), false),
        Err(e) => vec![reply(Err(e))],
    }
}

fn reply(result: Result<serde_json::Value, RpcError>) -> Effect {
    Effect::Reply {
        by: plugin(),
        result,
    }
}

fn remove_call(rows: &[(usize, &str)]) -> Call {
    Call::PlayerRemove {
        tracks: rows.iter().map(|&(i, t)| (i, path(t))).collect(),
    }
}

#[test]
fn a_plugin_remove_is_sent_and_its_answer_replies_to_the_plugin() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    let effects = ask(&mut queue, remove_call(&[(2, "c")]));
    assert_eq!(
        effects,
        [Effect::Send(PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["b", "c", "d"]),
            items: items(&["b", "d"]),
        })]
    );
    assert_eq!(
        queue.apply(&ANSWERED),
        [
            Effect::DropQueueUndo,
            Effect::RowsMoved { select: None },
            reply(Ok(json!({}))),
        ]
    );
    assert_eq!(titles(&queue), ["a", "b", "d"]);
}

/// The engine's word that queue row `index` started playing.
fn started(index: usize) -> Event {
    Event::TrackStarted {
        index,
        path: path("b"),
        playback: bp_core::PlaybackPath {
            source: pcm(44_100, 16),
            device: bp_core::DeviceFormat {
                sample_rate: 44_100,
                channels: 2,
                encoding: bp_core::SampleEncoding::Int {
                    container: 24,
                    valid: 24,
                },
            },
            kind: bp_core::PathKind::Native,
        },
        duration: None,
    }
}

fn changed(why: &str) -> Effect {
    reply(Err(RpcError::queue_changed(why)))
}

#[test]
fn a_plugin_edit_on_rows_it_did_not_see_is_refused_at_once() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    // A path that is not at that row, or a row past the end.
    assert_eq!(
        ask(&mut queue, remove_call(&[(2, "b")])),
        [changed("changed")]
    );
    assert_eq!(
        ask(&mut queue, remove_call(&[(9, "b")])),
        [changed("changed")]
    );
    // The current track, or a move in front of it.
    assert_eq!(
        ask(&mut queue, remove_call(&[(0, "a")])),
        [changed("started")]
    );
    let to_front = Call::PlayerMove {
        tracks: vec![(2, path("c"))],
        to: 0,
    };
    assert_eq!(ask(&mut queue, to_front), [changed("started")]);
    let past_end = Call::PlayerMove {
        tracks: vec![(2, path("c"))],
        to: 5,
    };
    let [Effect::Reply { result: Err(e), .. }] = &ask(&mut queue, past_end)[..] else {
        panic!("a refusal");
    };
    assert_eq!(e.code, -32602);
    assert!(!queue.settling());
}

#[test]
fn a_plugin_edit_with_nothing_playing_is_refused_as_stopped() {
    let mut queue = PlayQueue::default();
    assert_eq!(
        ask(&mut queue, Call::PlayerClearUpcoming),
        [changed("stopped")]
    );
    play(&mut queue, &["a", "b"]);
    let call = remove_call(&[(1, "b")]);
    assert_eq!(
        queue.plugin_edit(&call, true).map_err(|e| e.data),
        Err(Some(json!({ "reason": "stopped" })))
    );
}

#[test]
fn a_plugin_edit_the_engine_refuses_is_told_why() {
    for (refusal, why) in [
        (RearrangeRefusal::Started, "started"),
        (RearrangeRefusal::Changed, "changed"),
        (RearrangeRefusal::Stopped, "stopped"),
    ] {
        let mut queue = PlayQueue::default();
        play(&mut queue, &["a", "b", "c"]);
        ask(&mut queue, remove_call(&[(2, "c")]));
        assert_eq!(queue.apply(&refused(refusal)), [changed(why)]);
        assert_eq!(titles(&queue), ["a", "b", "c"]);
    }
}

#[test]
fn a_plugin_edit_that_changes_nothing_is_answered_at_once() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    let in_place = Call::PlayerMove {
        tracks: vec![(1, path("b"))],
        to: 1,
    };
    assert_eq!(ask(&mut queue, in_place), [reply(Ok(json!({})))]);
    play(&mut queue, &["a"]);
    assert_eq!(
        ask(&mut queue, Call::PlayerClearUpcoming),
        [reply(Ok(json!({ "removed": 0 })))]
    );
    assert!(!queue.settling());
}

#[test]
fn a_plugin_clear_refused_as_starting_clears_after_the_starting_track_and_counts_it() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    ask(&mut queue, Call::PlayerClearUpcoming);
    let effects = queue.apply(&refused(RearrangeRefusal::Started));
    assert_eq!(
        effects,
        [Effect::Send(PlayerCommand::Rearrange {
            from: 2,
            expected: items(&["c", "d"]),
            items: vec![],
        })]
    );
    let effects = queue.apply(&Event::Rearranged { from: 2 });
    assert_eq!(effects.last(), Some(&reply(Ok(json!({ "removed": 2 })))));
    assert_eq!(titles(&queue), ["a", "b"]);
}

#[test]
fn a_plugin_clear_of_only_the_starting_track_removes_none() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b"]);
    ask(&mut queue, Call::PlayerClearUpcoming);
    assert_eq!(
        queue.apply(&refused(RearrangeRefusal::Started)),
        [reply(Ok(json!({ "removed": 0 })))]
    );
    assert!(!queue.settling());
}

#[test]
fn a_plugin_clear_refused_twice_is_answered_once_with_the_second_reason() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    ask(&mut queue, Call::PlayerClearUpcoming);
    queue.apply(&refused(RearrangeRefusal::Started));
    assert_eq!(
        queue.apply(&refused(RearrangeRefusal::Started)),
        [changed("started")]
    );
    assert!(!queue.settling());
}

#[test]
fn a_plugin_clear_refused_as_changed_clears_what_is_upcoming_now() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    ask(&mut queue, Call::PlayerClearUpcoming);
    // The engine moved on to b before the clear reached it.
    queue.apply(&started(1));
    let effects = queue.apply(&refused(RearrangeRefusal::Changed));
    assert_eq!(
        sent(&effects),
        [&PlayerCommand::Rearrange {
            from: 2,
            expected: items(&["c", "d"]),
            items: vec![],
        }]
    );
    let effects = queue.apply(&Event::Rearranged { from: 2 });
    assert_eq!(effects.last(), Some(&reply(Ok(json!({ "removed": 2 })))));
}

#[test]
fn a_plugin_edit_made_while_an_edit_is_in_flight_is_held_and_follows_its_rows() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d", "e"]);
    remove(&mut queue, &[2]);
    // The plugin saw the queue before the remove was answered.
    assert_eq!(ask(&mut queue, remove_call(&[(3, "d")])), []);
    queue.apply(&ANSWERED);
    let effects = queue.release_held(false);
    assert_eq!(
        effects,
        [Effect::Send(PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["b", "d", "e"]),
            items: items(&["b", "e"]),
        })]
    );
    assert_eq!(queue.apply(&ANSWERED).last(), Some(&reply(Ok(json!({})))));
    assert_eq!(titles(&queue), ["a", "b", "e"]);
}

#[test]
fn a_held_plugin_edit_that_is_replaced_or_loses_its_rows_is_told_the_queue_changed() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[2]);
    ask(&mut queue, remove_call(&[(3, "d")]));
    assert_eq!(remove(&mut queue, &[1]), [changed("changed")]);

    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    remove(&mut queue, &[2]);
    ask(&mut queue, remove_call(&[(2, "c")]));
    assert_eq!(queue.apply(&ANSWERED).last(), Some(&changed("changed")));
    assert_eq!(queue.release_held(false), []);
}

#[test]
fn a_held_plugin_edit_is_told_playback_stopped_when_it_is_voided() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    remove(&mut queue, &[1]);
    ask(&mut queue, remove_call(&[(2, "c")]));
    assert_eq!(
        queue.prepare(PlayerCommand::Stop, false).effects,
        [changed("stopped"), Effect::DropQueueUndo]
    );
    assert_eq!(queue.release_held(false), []);
}

#[test]
fn a_held_plugin_edit_on_a_track_that_has_started_since_is_refused() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    insert(&mut queue, "x");
    ask(&mut queue, remove_call(&[(1, "b")]));
    queue.apply(&Event::Inserted { at: 4, count: 1 });
    queue.apply(&started(1));
    assert_eq!(queue.release_held(false), [changed("started")]);
    assert!(!queue.settling());
}

#[test]
fn a_plugin_move_keeps_the_order_it_gave_and_may_move_to_the_end() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c", "d"]);
    let call = Call::PlayerMove {
        tracks: vec![(3, path("d")), (2, path("c"))],
        to: 1,
    };
    assert_eq!(
        sent(&ask(&mut queue, call)),
        [&PlayerCommand::Rearrange {
            from: 1,
            expected: items(&["b", "c", "d"]),
            items: items(&["d", "c", "b"]),
        }]
    );
    queue.apply(&ANSWERED);
    let call = Call::PlayerMove {
        tracks: vec![(1, path("d"))],
        to: 4,
    };
    ask(&mut queue, call);
    queue.apply(&ANSWERED);
    assert_eq!(titles(&queue), ["a", "c", "b", "d"]);
}

#[test]
fn stop_ends_settling_with_a_queue_edit_pending() {
    let mut queue = PlayQueue::default();
    play(&mut queue, &["a", "b", "c"]);
    queue.edit(QueueEdit::Clear, By::NowPlaying, false);
    assert!(queue.settling());
    queue.prepare(PlayerCommand::Stop, false);
    assert!(!queue.settling());
}
