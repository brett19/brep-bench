use crate::kit::*;
use crate::kit_misc::*;

/// The rod less what the box fills as it is screwed two turns about z, rising 400 a turn.
pub fn build() -> R<Brep> {
    let rod = zcyl(0.0, 0.0, 500.0, 0.0, 2000.0)?;
    let b = boxed([250.0, -50.0, 200.0], [350.0, 50.0, 300.0])?;
    let tunnel = sweep_body(&b, &screw_motion([0.0; 3], [0.0, 0.0, 1.0], 720.0, 400.0))?;
    cut(&rod, &tunnel)
}
