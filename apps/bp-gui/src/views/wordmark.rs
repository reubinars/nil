//! The "nil" wordmark, drawn from the logo's rounded strokes with a zero ring for the i's
//! dot. Coordinates are in a 122 × 100 box, scaled to the height asked for.

use egui::{
    Color32, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, vec2,
};

use crate::theme::TEXT;

/// Width over height of the wordmark's box.
const ASPECT: f32 = 1.22;
const STROKE: f32 = 12.0;
/// The ring is a little larger than a dot would be, so the zero reads at title-bar size.
const RING_RADIUS: f32 = 9.0;
const RING_STROKE: f32 = 5.0;
/// The thinnest the ring's stroke gets, so it stays a ring at the smallest sizes.
const RING_STROKE_MIN: f32 = 1.2;
/// The box's height: its coordinates scale by the wordmark's height over this.
const BOX_HEIGHT: f32 = 100.0;
/// The n's arch: a half circle from the stem over to the right leg.
const ARCH_CENTRE: Vec2 = vec2(33.0, 62.0);
const ARCH_RADIUS: f32 = 19.0;
/// The points the arch is drawn with between its two ends.
const ARCH_STEPS: usize = 24;
/// The n's stem and right leg stand on the arch's two ends.
const N_STEM_X: f32 = ARCH_CENTRE.x - ARCH_RADIUS;
const N_LEG_X: f32 = ARCH_CENTRE.x + ARCH_RADIUS;
/// The top of the n's stem, above the arch.
const N_TOP: f32 = 44.0;
/// Where every stroke ends at the bottom.
const BASELINE: f32 = 86.0;
/// The i's stem, and the centre of its ring.
const I_X: f32 = 80.0;
const I_TOP: f32 = 48.0;
const RING_Y: f32 = 23.0;
/// The l's stem.
const L_X: f32 = 108.0;
const L_TOP: f32 = 14.0;

/// The wordmark `height` px tall in the middle of `rect`, labelled "nil" for screen
/// readers.
pub fn show_in(ui: &mut Ui, rect: Rect, height: f32) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("wordmark"), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, "nil"));
    if ui.is_rect_visible(rect) {
        let mark = Rect::from_center_size(rect.center(), vec2(height * ASPECT, height));
        paint(ui.painter(), mark, TEXT);
    }
    resp
}

pub fn paint(p: &Painter, rect: Rect, color: Color32) {
    let s = rect.height() / BOX_HEIGHT;
    let at = |x: f32, y: f32| rect.min + vec2(x * s, y * s);
    let width = STROKE * s;
    let stroke = Stroke::new(width, color);
    // egui strokes end square: a dot on each end rounds them like the logo's.
    let line = |points: Vec<Pos2>| {
        for end in [points[0], points[points.len() - 1]] {
            p.circle_filled(end, width / 2.0, color);
        }
        p.add(Shape::line(points, stroke));
    };
    // n: the stem, then the arch from the stem over to the right leg.
    line(vec![at(N_STEM_X, N_TOP), at(N_STEM_X, BASELINE)]);
    let mut arch = vec![at(N_STEM_X, ARCH_CENTRE.y)];
    arch.extend((1..ARCH_STEPS).map(|i| {
        let a = std::f32::consts::PI * (1.0 - i as f32 / ARCH_STEPS as f32);
        at(
            ARCH_CENTRE.x + ARCH_RADIUS * a.cos(),
            ARCH_CENTRE.y - ARCH_RADIUS * a.sin(),
        )
    }));
    arch.extend([at(N_LEG_X, ARCH_CENTRE.y), at(N_LEG_X, BASELINE)]);
    line(arch);
    // i, with a zero for its dot; l.
    line(vec![at(I_X, I_TOP), at(I_X, BASELINE)]);
    p.circle_stroke(
        at(I_X, RING_Y),
        RING_RADIUS * s,
        Stroke::new((RING_STROKE * s).max(RING_STROKE_MIN), color),
    );
    line(vec![at(L_X, L_TOP), at(L_X, BASELINE)]);
}
