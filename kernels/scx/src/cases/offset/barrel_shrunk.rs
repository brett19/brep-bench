use crate::kit::*;
use crate::kit_offset::*;

/// The ball of radius 5 cut by z = +-3 (its common part with a slab), shrunk by 1.
pub fn build() -> R<Brep> {
    let barrel = common(&ball([0.0; 3], 5.0)?, &zcyl(0.0, 0.0, 6.0, -3.0, 3.0)?)?;
    grow_sharp(&barrel, -1.0)
}
