use material3_render::Rect;

/// A hinge or a fold that crosses the window of a foldable device.
#[doc(alias = "HingeInfo")]
#[doc(alias = "FoldingFeature")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hinge {
    /// The bounds in the window, in dp. A fold without an extent has a width or a height of zero.
    pub bounds: Rect,
    /// Whether the device is fully open, and not partly folded.
    pub is_flat: bool,
    /// Whether the window should be seen as two areas, one on each side.
    pub is_separating: bool,
}

impl Hinge {
    /// Returns whether the areas are next to each other instead of one above the other.
    pub fn is_vertical(&self) -> bool {
        self.bounds.height() >= self.bounds.width()
    }

    /// Returns whether the hinge hides a part of the content.
    pub fn is_occluding(&self) -> bool {
        self.bounds.width() > 0.0 && self.bounds.height() > 0.0
    }
}
