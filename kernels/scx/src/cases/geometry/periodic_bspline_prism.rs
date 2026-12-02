use crate::kit::*;
use crate::kit_misc::*;

/// The periodic quadratic B-spline on the square, as its four Bezier spans, extruded up 10.
pub fn build() -> R<Brep> {
    let s = region(periodic_spans(&[[10.0, 10.0], [-10.0, 10.0], [-10.0, -10.0], [10.0, -10.0]], 2)?, vec![])?;
    extrude(&s, &at([0.0; 3]), 0.0, 10.0)
}
