use crate::kit::*;

pub fn build() -> R<Brep> {
    let mut ring = ball([10.0, 0.0, 0.0], 3.0)?;
    for k in 1..12 {
        let a = (30.0 * f64::from(k)).to_radians();
        ring = union(&ring, &ball([10.0 * a.cos(), 10.0 * a.sin(), 0.0], 3.0)?)?;
    }
    Ok(ring)
}
