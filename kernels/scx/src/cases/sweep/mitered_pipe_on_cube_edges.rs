use crate::kit::*;
use crate::kit_sweep::*;

/// The disk swept along the three edges; scx's plain sweep mitres the corners.
pub fn build() -> R<Brep> {
    let plane = frame([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?;
    let (a, b, c, d) = ([0.0; 3], [30.0, 0.0, 0.0], [30.0, 30.0, 0.0], [30.0, 30.0, 30.0]);
    sweep(&region(circle(0.0, 0.0, 2.0), vec![])?, &plane, &[line(a, b), line(b, c), line(c, d)])
}
