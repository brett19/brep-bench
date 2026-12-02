use crate::kit::*;
use crate::kit_swept::*;

/// The box 10 x 6 x 4 with every edge rounded to 1, slid by (8, 5, 3).
pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [10.0, 6.0, 4.0])?;
    let rounded = fillet(&b, all_edges(&b), 1.0)?;
    swept(&rounded, slide([8.0, 5.0, 3.0]))
}
