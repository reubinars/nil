//! Spectrum bars: one per band, rising from the bottom of their rect.

use egui::{CornerRadius, Pos2, Rect, Role, Sense, Ui, WidgetInfo};

use crate::theme::{SPECTRUM_BOTTOM, SPECTRUM_MINI, SPECTRUM_TOP};
use crate::views::gradient_rect;

/// The corners of a bar in the bar's mini spectrum.
const MINI_BAR_RADIUS: u8 = 1;
/// The space between bars, large and mini.
const LARGE_BAR_GAP: f32 = 3.0;
const MINI_BAR_GAP: f32 = 2.0;

#[derive(Clone, Copy)]
pub enum Style {
    /// The now-playing view: wider gaps, white fading downward.
    Large,
    /// The bar: thin bars in translucent white.
    Mini,
}

/// Paints `levels` (0…1) as bars filling `rect`; one accessibility node, "Spectrum".
pub fn show(ui: &mut Ui, rect: Rect, levels: &[f32], style: Style) {
    let resp = ui.allocate_rect(rect, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Spectrum"));
    if levels.is_empty() || !ui.is_rect_visible(rect) {
        return;
    }
    let n = levels.len() as f32;
    let gap = match style {
        Style::Large => LARGE_BAR_GAP,
        Style::Mini => MINI_BAR_GAP,
    };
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
        match style {
            Style::Large => gradient_rect(p, bar, SPECTRUM_TOP, SPECTRUM_BOTTOM),
            Style::Mini => {
                p.rect_filled(bar, CornerRadius::same(MINI_BAR_RADIUS), SPECTRUM_MINI);
            }
        }
    }
}
