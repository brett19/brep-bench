use crate::kit::*;
use crate::kit_offset::*;

/// The ball of radius 5 cut by z = 0 (its common part with a box above), the rim rounded to 1.
pub fn build() -> R<Brep> {
    let dome = common(&ball([0.0; 3], 5.0)?, &boxed([-6.0, -6.0, 0.0], [6.0, 6.0, 6.0])?)?;
    let rim = edges_mid(&dome, |p| near(p[2], 0.0) && near(p[0].hypot(p[1]), 5.0));
    grow_sharp(&fillet(&dome, rim, 1.0)?, -1.5)
}
