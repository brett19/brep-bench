use crate::kit::*;
use crate::kit_fillet::*;

/// The curve where the post meets the bar, rounded 1.
pub fn build() -> R<Brep> {
    let b = union(&cyl([-20.0, 0.0, 0.0], [1.0, 0.0, 0.0], 6.0, 40.0)?, &zcyl(0.0, 0.0, 3.0, 0.0, 15.0)?)?;
    let join = edges_all(&b, |p| (p[0].hypot(p[1]) - 3.0).abs() < 1e-6 && p[2] > 5.19 && p[2] < 6.0001);
    fillet(&b, join, 1.0)
}
