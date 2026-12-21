use crate::kit::*;
use crate::kit_swept::*;
use crate::params::param;

/// The drum swept by scx's sweep of a solid along the push, from its axis 2.5 radii below the
/// plate to 3.5 radii above it, and cut from the plate.
pub fn build() -> R<Brep> {
    let (l, w, t) = (param("length", 20.0), param("width", 10.0), param("thickness", 4.0));
    let (tilt, r) = (param("tilt", 0.0), param("radius", 2.0));
    let (lean, span) = (param("lean", 90.0), param("span", 8.0));
    let u = [cosd(lean), sind(lean) * sind(tilt), sind(lean) * cosd(tilt)];
    let mid = [l / 2.0, 0.0, t / 2.0];
    let (s0, s1) = ((-2.5 * r - t / 2.0) / u[2], (t + 3.5 * r - t / 2.0) / u[2]);
    let start = along(mid, s0, u);
    let drum = cyl(along(start, -span / 2.0, EX), EX, r, span)?;
    let slot = swept(&drum, slide(u.map(|c| c * (s1 - s0))))?;
    cut_big(&boxed([0.0, -w / 2.0, 0.0], [l, w / 2.0, t])?, &slot)
}
