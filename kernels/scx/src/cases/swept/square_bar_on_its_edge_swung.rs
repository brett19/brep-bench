use crate::kit::*;
use crate::kit_swept::*;

/// The square bar on its edge (the diamond (4, 0), (6, 2), (8, 0), (6, -2), from z 0 to 3)
/// turned 90 degrees about z.
pub fn build() -> R<Brep> {
    let diamond = region(polygon(&[[4.0, 0.0], [6.0, 2.0], [8.0, 0.0], [6.0, -2.0]]), vec![])?;
    swept(&extrude(&diamond, &at([0.0; 3]), 0.0, 3.0)?, turn([0.0; 3], UP, 90.0))
}
