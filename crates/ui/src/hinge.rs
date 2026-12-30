use material3_render::Rect;

#[doc(alias = "HingeInfo")]
#[doc(alias = "FoldingFeature")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hinge {
    pub bounds: Rect,
    pub is_flat: bool,
    pub is_separating: bool,
}

impl Hinge {
    pub fn is_vertical(&self) -> bool {
        self.bounds.height() >= self.bounds.width()
    }

    pub fn is_occluding(&self) -> bool {
        self.bounds.width() > 0.0 && self.bounds.height() > 0.0
    }
}
