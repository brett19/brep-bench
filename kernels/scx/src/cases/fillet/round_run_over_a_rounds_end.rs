use crate::kit::*;
use crate::kit_fillet::*;

/// The box from the origin to (30, 20, 12), its edge along x at y = 0, z = 12 rounded to 4; and
/// the rim of its end at x = 30, from the back across the top, the round and the front down to
/// the floor, one tangent chain.
pub fn rounded_box() -> R<(Brep, Vec<EdgeId>)> {
    let b = boxed([0.0; 3], [30.0, 20.0, 12.0])?;
    let b = fillet(&b, edges_at(&b, &[[15.0, 0.0, 12.0]])?, 4.0)?;
    let k = 4.0 * std::f64::consts::FRAC_1_SQRT_2;
    let rim = edges_at(&b, &[[30.0, 12.0, 12.0], [30.0, 4.0 - k, 8.0 + k], [30.0, 0.0, 4.0]])?;
    Ok((b, rim))
}

pub fn build() -> R<Brep> {
    let (b, rim) = rounded_box()?;
    fillet(&b, rim, 1.5)
}
