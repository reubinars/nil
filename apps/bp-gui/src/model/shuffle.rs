//! A random order for a shuffled play: each item once, never in the order given.

use std::time::{SystemTime, UNIX_EPOCH};

/// A seed for the shuffle from the clock, so each run plays a different order.
pub(super) fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// The next random number of the SplitMix64 sequence `state` is at.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// `items` in a random order drawn from `seed`, which moves on. With two or more
/// items the order is never the one given: a draw that keeps it is turned by one.
pub(super) fn shuffled<T>(mut items: Vec<T>, seed: &mut u64) -> Vec<T> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    for i in (1..order.len()).rev() {
        let j = (next(seed) % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    if order.iter().enumerate().all(|(i, &o)| i == o) {
        order.rotate_left(1);
    }
    let mut slots: Vec<Option<T>> = items.drain(..).map(Some).collect();
    order
        .into_iter()
        .map(|o| slots[o].take().expect("each index once"))
        .collect()
}
