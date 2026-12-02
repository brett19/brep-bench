use crate::kit::*;
use crate::kit_sweep::*;

/// The disk square to the helix at its start, swept along three turns of it.
pub fn build() -> R<Brep> {
    helical_pipe(3.0)
}

pub fn helical_pipe(turns: f64) -> R<Brep> {
    let rise = 5.0 / TAU;
    let plane = axis([10.0, 0.0, 0.0], [0.0, 10.0, rise])?;
    let helix = Piece::Helix {
        centre: p3([0.0; 3]),
        axis: unit([0.0, 0.0, 1.0])?,
        start: p3([10.0, 0.0, 0.0]),
        angle: turns * TAU,
        rise,
    };
    sweep(&region(circle(0.0, 0.0, 1.0), vec![])?, &plane, &[helix])
}
