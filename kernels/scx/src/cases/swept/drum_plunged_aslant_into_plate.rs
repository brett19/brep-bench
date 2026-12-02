use crate::kit::*;
use crate::kit_swept::*;

/// The drum (radius 2 along x from 6 to 14, under the plate) slid aslant up into it.
pub fn build() -> R<Brep> {
    let drum = cyl([6.0, 0.0, -5.0], EX, 2.0, 8.0)?;
    let k = 0.91_f64.sqrt();
    let groove = swept(&drum, slide([2.4, 0.0, 8.0 * k]))?;
    cut_big(&boxed([0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?, &groove)
}
