use crate::kit::*;

pub fn build() -> R<Brep> {
    let h = 5.0 * 3f64.sqrt();
    let a = common(&ball([0.0; 3], 10.0)?, &ball([10.0, 0.0, 0.0], 10.0)?)?;
    let b = common(&a, &ball([5.0, h, 0.0], 10.0)?)?;
    common(&b, &ball([5.0, h / 3.0, 10.0 * (2.0f64 / 3.0).sqrt()], 10.0)?)
}
