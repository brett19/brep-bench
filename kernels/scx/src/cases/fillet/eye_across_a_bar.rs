use crate::kit::*;
use crate::kit_fillet::*;

/// The eye's four junction lines with the bar's top and bottom, rounded 3.
pub fn build() -> R<Brep> {
    let bar = boxed([-40.0, -8.0, -5.0], [40.0, 8.0, 5.0])?;
    let b = union(&bar, &cyl([0.0, -8.0, 0.0], [0.0, 1.0, 0.0], 14.0, 16.0)?)?;
    let s = 171.0_f64.sqrt();
    fillet(&b, edges_at(&b, &[[s, 0.0, 5.0], [-s, 0.0, 5.0], [s, 0.0, -5.0], [-s, 0.0, -5.0]])?, 3.0)
}
