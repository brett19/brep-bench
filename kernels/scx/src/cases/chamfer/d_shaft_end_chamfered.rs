use crate::kit::*;
use crate::kit_fillet::*;

/// The shaft of radius 10 on the z axis from 0 to 30, flattened where y > 7; its end's rim, the
/// arc and the flat's edge, chamfered 2.
pub fn build() -> R<Brep> {
    let b = cut(&zcyl(0.0, 0.0, 10.0, 0.0, 30.0)?, &boxed([-11.0, 7.0, -1.0], [11.0, 11.0, 31.0])?)?;
    chamfer(&b, at_height(&b, 30.0), 2.0)
}
