use crate::kit::*;
use crate::kit_fillet::*;

/// The rim's radius runs linearly along the arc, so linearly in its angle.
pub fn build() -> R<Brep> {
    let b = common(&zcyl(0.0, 0.0, 5.0, 0.0, 6.0)?, &boxed([0.0, -6.0, -1.0], [6.0, 6.0, 7.0])?)?;
    let rim = on_circle(&b, [0.0, 0.0, 6.0], 5.0);
    blend(&b, &[law_round(&b, rim, [0.0, -5.0, 6.0], 1.0, 2.0)?])
}
