use crate::kit::*;
use crate::kit_swept::*;

/// The ball turned 180 degrees about z while slid by (25, 0, 0), the two run together.
pub fn build() -> R<Brep> {
    let b = ball([5.0, 0.0, 0.0], 1.0)?;
    swept(&b, composed(s_turn([0.0; 3], UP, 180.0), s_slide([25.0, 0.0, 0.0])))
}
