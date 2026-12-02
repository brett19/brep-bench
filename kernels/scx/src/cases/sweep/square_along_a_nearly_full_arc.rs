use crate::kit::*;
use crate::kit_sweep::*;

/// The square drawn in the xz plane (the frame's x along +x), centred on the arc's start.
pub fn build() -> R<Brep> {
    let plane = frame([10.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let most = arc([0.0; 3], [0.0, 0.0, 1.0], [10.0, 0.0, 0.0], 350f64.to_radians())?;
    sweep(&rect(-1.0, -1.0, 1.0, 1.0)?, &plane, &[most])
}
