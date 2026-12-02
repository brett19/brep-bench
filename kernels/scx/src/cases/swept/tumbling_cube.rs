use crate::kit::*;
use crate::kit_swept::*;

/// The cube of edge 1.2 about (3, 0, 2), turned t/4 about the vertical line through (2, 0, 0)
/// and -t about the line along x through (0, 0.5, 0.5), t from -75 to 75 degrees.
pub fn build() -> R<Brep> {
    let cube = boxed([2.4, -0.6, 1.4], [3.6, 0.6, 2.6])?;
    let a = Spin { origin: [2.0, 0.0, 0.0], axis: UP, rate: 0.25 };
    let b = Spin { origin: [0.0, 0.5, 0.5], axis: EX, rate: -1.0 };
    composed_turns(&cube, a, b, -75.0, 75.0)
}
