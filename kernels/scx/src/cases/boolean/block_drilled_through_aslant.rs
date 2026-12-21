use crate::kit::*;
use crate::params::param;

/// The block drilled by a cylinder along the hole's leaning axis, run well past top and bottom.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let (tilt, turn) = (param("tilt", 0.0).to_radians(), param("turn", 0.0).to_radians());
    let r = param("radius", 3.0);
    let (x, y) = (param("x", 5.0), param("y", 5.0));
    let d = [tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos()];
    // half the hole's length between the faces, plus its lean across the radius, plus a margin
    let half = 0.5 * h / tilt.cos() + r * tilt.tan() + 1.0;
    let base = [x - half * d[0], y - half * d[1], 0.5 * h - half * d[2]];
    cut(&boxed([0.0; 3], [l, w, h])?, &cyl(base, d, r, 2.0 * half)?)
}
