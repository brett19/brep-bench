use crate::kit::*;
use crate::kit_sweep::*;

/// The outside (half-width 9 to 6) and the hole (7 to 4), each a square swept along the arc and
/// scaled linearly to its end (scx's end-scale law), the hole cut from the outside.
pub fn build() -> R<Brep> {
    let plane = frame([30.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let bend = [arc([0.0; 3], [0.0, 0.0, 1.0], [30.0, 0.0, 0.0], FRAC_PI_2)?];
    let swept = |h: f64, end: f64| {
        let shape = Shape { orientation: Orientation::Perpendicular, twist: 0.0, end_scale: end / h };
        sweep_by(&rect(-h, -h, h, h)?, &plane, &bend, PathFrame::Shaped(shape))
    };
    cut(&swept(9.0, 6.0)?, &swept(7.0, 4.0)?)
}
