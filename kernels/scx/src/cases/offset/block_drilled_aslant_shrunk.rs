use crate::kit::*;
use crate::kit_offset::*;

/// The block drilled through by a hole of radius 4 about the line through (20, 15, 10) leaning
/// 30 degrees from z toward +x, shrunk by 3/2.
pub fn build() -> R<Brep> {
    let (s, c) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
    let hole = cyl_between([20.0 - 20.0 * s, 15.0, 10.0 - 20.0 * c], [20.0 + 20.0 * s, 15.0, 10.0 + 20.0 * c], 4.0)?;
    let block = cut(&boxed([0.0; 3], [40.0, 30.0, 20.0])?, &hole)?;
    grow_round(&block, -1.5)
}
