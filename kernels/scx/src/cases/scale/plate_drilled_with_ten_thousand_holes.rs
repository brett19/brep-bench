use crate::kit::*;

/// The plate drilled by its ten thousand holes in one Boolean of many tools, each a cylinder
/// from z = -1 to 3.
pub fn build() -> R<Brep> {
    let plate = boxed([0.0; 3], [400.0, 400.0, 2.0])?;
    let mut holes = Vec::with_capacity(10_000);
    for i in 0..100 {
        for j in 0..100 {
            holes.push(zcyl(2.0 + 4.0 * f64::from(i), 2.0 + 4.0 * f64::from(j), 1.5, -1.0, 3.0)?);
        }
    }
    boolean_all(&plate, &holes, BooleanOp::Subtract)
}
