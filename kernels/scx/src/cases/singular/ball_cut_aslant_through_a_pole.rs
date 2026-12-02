use crate::kit::*;
use crate::kit_misc::*;

/// The ball (poles on z) less the block beyond the plane x + z = 5.
pub fn build() -> R<Brep> {
    cut(&ball([0.0; 3], 5.0)?, &beyond([2.5, 0.0, 2.5], [1.0, 0.0, 1.0], [1.0, 0.0, -1.0], 20.0)?)
}
