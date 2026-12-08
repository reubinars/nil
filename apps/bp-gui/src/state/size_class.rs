//! The window's size class: which of a page's two layouts it uses.

/// The narrowest window width, in points, that is Expanded.
pub(crate) const EXPANDED_FROM: f32 = 1008.0;

/// Which layout the pages use for the window's width: Medium below 1008 px, Expanded
/// from 1008 px up. Widths are egui points, the prototype's CSS px, so display scaling
/// leaves the class alone. Within a class, sizes follow the width smoothly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SizeClass {
    /// Narrower than 1008 px.
    Medium,
    /// 1008 px and wider.
    #[default]
    Expanded,
}

impl SizeClass {
    /// The size class of a window `width` points wide.
    pub fn of_width(width: f32) -> SizeClass {
        if width >= EXPANDED_FROM {
            SizeClass::Expanded
        } else {
            SizeClass::Medium
        }
    }
}
