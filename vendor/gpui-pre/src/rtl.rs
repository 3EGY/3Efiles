//! 3Efiles: right-to-left layout. While it is on, every element is placed mirrored inside its parent (the first child of a row
//! stands at the right, a sidebar on the left goes to the right) and text that is aligned to one side goes to the other. The
//! application turns it on for a right-to-left interface language (Arabic, Hebrew, Persian); it is read at every layout, so the
//! next frame is drawn the new way.
//!
//! What is not mirrored, as in CSS, where `left` and `right` keep their physical meaning in a right-to-left page: an absolutely
//! positioned element with a `left` or `right` offset of its own (a selection rectangle, a caret, a thumb on a slider: places
//! worked out from the mouse or from measured text), and what an element paints itself at coordinates it computes (glyphs, canvases).

use std::sync::atomic::{AtomicBool, Ordering};

use crate::TextAlign;

static LAYOUT_RTL: AtomicBool = AtomicBool::new(false);

/// Lays every window out right to left (true) or left to right (false). Refresh the windows after a change.
pub fn set_layout_rtl(on: bool) {
    LAYOUT_RTL.store(on, Ordering::Relaxed);
}

/// Whether windows are laid out right to left.
pub fn layout_rtl() -> bool {
    LAYOUT_RTL.load(Ordering::Relaxed)
}

/// The alignment text is drawn with: left and right swap places in a right-to-left layout.
pub fn mirrored_text_align(align: TextAlign) -> TextAlign {
    if !layout_rtl() {
        return align;
    }
    match align {
        TextAlign::Left => TextAlign::Right,
        TextAlign::Right => TextAlign::Left,
        TextAlign::Center => TextAlign::Center,
    }
}

/// The x of a child's outer box inside its parent, mirrored: `container` is the width it is mirrored across (the parent's, or
/// the width of its content when that is wider, so that content which scrolls sideways stays where the scrolling can reach it).
pub(crate) fn mirrored_x(x: f32, width: f32, container: f32) -> f32 {
    container - x - width
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_child_is_mirrored_inside_its_parent() {
        // a 20 wide child at 10 in a 100 wide parent ends 10 before the right edge
        assert_eq!(mirrored_x(10.0, 20.0, 100.0), 70.0);
        // a child that fills the parent stays where it is
        assert_eq!(mirrored_x(0.0, 100.0, 100.0), 0.0);
        // mirrored twice: back where it was
        assert_eq!(mirrored_x(mirrored_x(15.0, 30.0, 200.0), 30.0, 200.0), 15.0);
    }
}
