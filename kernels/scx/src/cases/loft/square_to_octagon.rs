use crate::kit::*;
use crate::kit_sweep::*;

/// scx's hull loft (the sheet-metal transition: a corner joined to a whole side).
pub fn build() -> R<Brep> {
    let foot = section(at([0.0; 3]), polygon(&[[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]));
    let oct = [[6.0, -14.0], [14.0, -6.0], [14.0, 6.0], [6.0, 14.0], [-6.0, 14.0], [-14.0, 6.0], [-14.0, -6.0], [-6.0, -14.0]];
    let top = section(at([0.0, 0.0, 30.0]), polygon(&oct));
    Ok(with_cx(|cx| scx_make::loft::loft_hull(&[foot, top], cx))?.body)
}
