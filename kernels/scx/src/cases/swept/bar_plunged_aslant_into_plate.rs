use crate::kit::*;
use crate::kit_swept::*;

/// The diamond bar along x, slid aslant into the plate, its sweep cut from the plate.
pub fn build() -> R<Brep> {
    let diamond = region(polygon(&[[0.0, -7.0], [1.0, -6.0], [0.0, -5.0], [-1.0, -6.0]]), vec![])?;
    let bar = extrude(&diamond, &frame([6.0, 0.0, 0.0], EX, EY)?, 0.0, 8.0)?;
    let k = 0.91_f64.sqrt();
    let groove = swept(&bar, slide([2.4, 0.0, 8.0 * k]))?;
    cut_big(&boxed([0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?, &groove)
}
