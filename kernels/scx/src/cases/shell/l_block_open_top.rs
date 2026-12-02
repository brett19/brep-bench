use crate::kit::*;
use crate::kit_shell::*;

/// Walls joined by rounding: the body eroded by a ball.
pub fn build() -> R<Brep> {
    let b = prism(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 15.0], [0.0, 15.0]], 0.0, 8.0)?;
    shell(&b, &[[2.0, 2.0, 8.0]], -1.0, Join::Round)
}
