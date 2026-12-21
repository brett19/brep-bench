use crate::kit::*;
use crate::kit_offset::*;

/// The common part of the four balls of radius 10 about a regular tetrahedron's corners, grown by 1.
pub fn build() -> R<Brep> {
    let h = 5.0 * 3f64.sqrt();
    let a = common(&ball([0.0; 3], 10.0)?, &ball([10.0, 0.0, 0.0], 10.0)?)?;
    let b = common(&a, &ball([5.0, h, 0.0], 10.0)?)?;
    let rt = common(&b, &ball([5.0, h / 3.0, 10.0 * (2.0f64 / 3.0).sqrt()], 10.0)?)?;
    grow_round(&rt, 1.0)
}
