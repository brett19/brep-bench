use crate::kit::*;
use crate::kit_edit::*;
use crate::params::param;

/// The block drilled aslant as `boolean/block-drilled-through-aslant` drills it, then the
/// hole's wall deleted.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 20.0), param("width", 10.0), param("height", 10.0));
    let (tilt, turn) = (param("tilt", 0.0).to_radians(), param("turn", 0.0).to_radians());
    let r = param("radius", 3.0);
    let (x, y) = (param("x", 10.0), param("y", 5.0));
    let d = [tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos()];
    let half = 0.5 * h / tilt.cos() + r * tilt.tan() + 1.0;
    let base = [x - half * d[0], y - half * d[1], 0.5 * h - half * d[2]];
    let block = cut(&boxed([0.0; 3], [l, w, h])?, &cyl(base, d, r, 2.0 * half)?)?;
    // on the wall at mid-height, square to the axis along the level (−sin turn, cos turn, 0)
    delete_at(&block, &[[x - r * turn.sin(), y + r * turn.cos(), 0.5 * h]])
}
