use crate::kit::*;
use crate::kit_sweep::*;

/// The square swept along the two runs; scx's plain sweep mitres the corner.
pub fn build() -> R<Brep> {
    let plane = frame([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?;
    let corner = [40.0, 0.0, 0.0];
    let end = [20.0, 20.0 * 3f64.sqrt(), 0.0];
    sweep(&rect(-5.0, -5.0, 5.0, 5.0)?, &plane, &[line([0.0; 3], corner), line(corner, end)])
}
