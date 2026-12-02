use crate::kit::*;
use crate::kit_shell::*;

/// Walls joined by rounding: the body eroded by a ball.
pub fn build() -> R<Brep> {
    let b = prism(
        &[
            [0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [14.0, 4.0], [14.0, 0.0], [24.0, 0.0],
            [24.0, 10.0], [14.0, 10.0], [14.0, 6.0], [10.0, 6.0], [10.0, 10.0], [0.0, 10.0],
        ],
        0.0,
        6.0,
    )?;
    shell(&b, &[[5.0, 5.0, 6.0]], -1.5, Join::Round)
}
