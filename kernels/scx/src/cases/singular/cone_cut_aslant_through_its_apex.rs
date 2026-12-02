use crate::kit::*;
use crate::kit_misc::*;

/// The cone less the block beyond the plane 4x + z = 10.
pub fn build() -> R<Brep> {
    let k = cone([0.0; 3], [0.0, 0.0, 1.0], 5.0, 0.0, 10.0)?;
    cut(&k, &beyond([2.5, 0.0, 0.0], [4.0, 0.0, 1.0], [1.0, 0.0, -4.0], 30.0)?)
}
