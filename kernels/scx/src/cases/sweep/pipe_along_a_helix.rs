use crate::kit::*;
use crate::kit_sweep::*;
use crate::params::param;

/// The disk square to the helix at its start, swept along `turns` turns of it.
pub fn build() -> R<Brep> {
    let (radius, pitch) = (param("radius", 10.0), param("pitch", 5.0));
    let (turns, section) = (param("turns", 3.0), param("section", 1.0));
    let rise = pitch / TAU;
    let plane = axis([radius, 0.0, 0.0], [0.0, radius, rise])?;
    let helix = Piece::Helix {
        centre: p3([0.0; 3]),
        axis: unit([0.0, 0.0, 1.0])?,
        start: p3([radius, 0.0, 0.0]),
        angle: turns * TAU,
        rise,
    };
    sweep(&region(circle(0.0, 0.0, section), vec![])?, &plane, &[helix])
}
