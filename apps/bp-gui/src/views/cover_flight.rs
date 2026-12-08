//! A cover flying from where it was clicked to its place on the view that opens: from
//! an album tile to the album page, or from the pill to Now Playing.

use std::time::Duration;

use egui::{Context, Id, Rect};

use crate::backend::AlbumId;
use crate::theme::{MOTION_SLOW, ease_decelerate};

/// How often a flying cover is redrawn.
const FLIGHT_FRAME: Duration = Duration::from_millis(16);

/// Where a cover flies to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Landing {
    AlbumPage,
    NowPlaying,
}

/// A cover on its way from `from` to its place on `to`.
#[derive(Clone, Copy)]
struct Flight {
    to: Landing,
    album: AlbumId,
    from: Rect,
    /// When the view first drew it; until then, not yet set off.
    start: Option<f64>,
    /// The frame it was clicked in, whose navigation is the one it flies with.
    frame: u64,
}

fn flight_id() -> Id {
    Id::unique("cover_flight")
}

/// Sets `album`'s cover to fly from `from` to its place on `to`, about to open; with
/// motion off it is simply there.
pub(crate) fn fly(ctx: &Context, to: Landing, album: AlbumId, from: Rect) {
    if MOTION_SLOW.secs(ctx) > 0.0 {
        let flight = Flight {
            to,
            album,
            from,
            start: None,
            frame: ctx.cumulative_frame_nr(),
        };
        ctx.data_mut(|d| d.insert_temp(flight_id(), flight));
    }
}

/// Lands any cover still flying when the window moves to another page, unless the
/// move is its own click's: so Back and Forward, or a menu's Go to album, never show a
/// flight.
pub(crate) fn navigated(ctx: &Context) {
    let frame = ctx.cumulative_frame_nr();
    let ours = ctx
        .data(|d| d.get_temp::<Flight>(flight_id()))
        .is_some_and(|f| f.frame == frame);
    if !ours {
        ctx.data_mut(|d| d.remove::<Flight>(flight_id()));
    }
}

/// Where `album`'s cover is on its way to `slot` on `to`, the first call setting it off,
/// and how far along it is, 0 to 1; `None` once it has landed, or when no cover is
/// flying there.
pub(crate) fn flying(
    ctx: &Context,
    to: Landing,
    album: AlbumId,
    slot: Rect,
) -> Option<(Rect, f32)> {
    let mut flight: Flight = ctx.data(|d| d.get_temp(flight_id()))?;
    let now = ctx.input(|i| i.time);
    let start = *flight.start.get_or_insert(now);
    let t = ((now - start) as f32 / MOTION_SLOW.secs(ctx)).min(1.0);
    if flight.to != to || flight.album != album || t.is_nan() || t >= 1.0 {
        ctx.data_mut(|d| d.remove::<Flight>(flight_id()));
        return None;
    }
    ctx.data_mut(|d| d.insert_temp(flight_id(), flight));
    ctx.request_repaint_after(FLIGHT_FRAME);
    let eased = ease_decelerate(t);
    Some((flight.from.lerp_towards(&slot, eased), eased))
}
