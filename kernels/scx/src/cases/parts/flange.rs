use crate::kit::*;

/// The plate and hub joined, less the bore and six bolt holes cut in one call.
pub fn build() -> R<Brep> {
    let body = union(&zcyl(0.0, 0.0, 32.0, 0.0, 6.0)?, &zcyl(0.0, 0.0, 15.0, 6.0, 16.0)?)?;
    let mut tools = vec![zcyl(0.0, 0.0, 8.0, -1.0, 17.0)?];
    for k in 0..6 {
        let a = (60.0 * k as f64).to_radians();
        tools.push(zcyl(24.0 * a.cos(), 24.0 * a.sin(), 3.0, -1.0, 7.0)?);
    }
    boolean_all(&body, &tools, BooleanOp::Subtract)
}
