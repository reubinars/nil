//! Now Playing's spectrum: one bar per band, rising from the bottom of its rect, white
//! fading downward.

use egui::{Pos2, Rect, Role, Sense, Ui, WidgetInfo};

use crate::theme::{SPECTRUM_BOTTOM, SPECTRUM_TOP};
use crate::views::gradient_rect;

/// The space between bars.
const BAR_GAP: f32 = 3.0;

/// Paints `levels` (0…1) as bars filling `rect`; one accessibility node, "Spectrum".
pub fn show(ui: &mut Ui, rect: Rect, levels: &[f32]) {
    let resp = ui.allocate_rect(rect, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Spectrum"));
    if levels.is_empty() || !ui.is_rect_visible(rect) {
        return;
    }
    let n = levels.len() as f32;
    let gap = BAR_GAP;
    let gaps = (levels.len() - 1) as f32;
    let w = ((rect.width() - gap * gaps) / n).max(1.0);
    let p = ui.painter();
    for (i, &level) in levels.iter().enumerate() {
        let h = level.clamp(0.0, 1.0) * rect.height();
        if h < 0.5 {
            continue;
        }
        let x = rect.left() + i as f32 * (w + gap);
        let bar = Rect::from_min_max(
            Pos2::new(x, rect.bottom() - h),
            Pos2::new(x + w, rect.bottom()),
        );
        gradient_rect(p, bar, SPECTRUM_TOP, SPECTRUM_BOTTOM);
    }
}
