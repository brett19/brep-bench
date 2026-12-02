use crate::kit::*;
use crate::kit_sweep::*;

/// The hollow square (18 outside, 14 inside) in the xz plane at x = 30, swept a quarter turn
/// along the arc of radius 30.
pub fn build() -> R<Brep> {
    let plane = frame([30.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let sq = |h: f64| polygon(&[[-h, -h], [h, -h], [h, h], [-h, h]]);
    let duct = region(sq(9.0), vec![sq(7.0)])?;
    sweep(&duct, &plane, &[arc([0.0; 3], [0.0, 0.0, 1.0], [30.0, 0.0, 0.0], FRAC_PI_2)?])
}
