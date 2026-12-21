use crate::kit::*;
use crate::kit_misc::*;

/// The cone from its point at -20w to its base at 50w (half-angle 25), turned 150 about z.
pub fn build() -> R<Brep> {
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let w = [c, 0.0, s];
    let f = frame([-20.0 * c, 0.0, -20.0 * s], w, [-s, 0.0, c])?;
    let k = with_cx(|cx| scx_make::cone(&f, [mm(0.0), mm(70.0 * 25f64.to_radians().tan())], mm(70.0), cx))?.body;
    sweep_body(&k, &turn_motion([0.0; 3], [0.0, 0.0, 1.0], 150.0))
}
