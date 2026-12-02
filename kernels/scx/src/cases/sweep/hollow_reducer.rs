use crate::kit::*;
use crate::kit_sweep::*;

/// The outside lofted from the square 24 at y = 0 to 12 at y = 40, less the hole lofted from 20
/// to 8.
pub fn build() -> R<Brep> {
    let sq = |y: f64, h: f64| -> R<Section> {
        Ok(section(frame([0.0, y, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?, polygon(&[[-h, -h], [h, -h], [h, h], [-h, h]])))
    };
    let outside = loft(&[sq(0.0, 12.0)?, sq(40.0, 6.0)?])?;
    let hole = loft(&[sq(0.0, 10.0)?, sq(40.0, 4.0)?])?;
    cut(&outside, &hole)
}
