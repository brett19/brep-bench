use crate::kit::*;
use crate::kit_misc::revolve_about;
use crate::kit_swept::*;
use crate::params::{count, param};

/// The drum turned from its meridian (radius from the axis, distance along it), its rounded ends'
/// corners quarter circles of radius `radius` − `flat`; swept by scx's sweep of a solid along
/// the push and cut from the plate.
pub fn build() -> R<Brep> {
    let (l, w, t) = (param("length", 20.0), param("width", 10.0), param("thickness", 4.0));
    let (tilt, r) = (param("tilt", 0.0), param("radius", 2.0));
    let (rounded, flat, span) = (count("rounded", 0), param("flat", 0.0), param("span", 8.0));
    let rr = r - flat;
    let (lo, hi) = (-span / 2.0, span / 2.0);
    // counter-clockwise in (radius, along): the −x end, the side, the +x end, back down the axis
    let mut segs = Vec::new();
    if rounded >= 2 {
        if flat > 0.0 {
            segs.push(ln([0.0, lo], [flat, lo]));
        }
        segs.push(arc([flat, lo + rr], [flat, lo], [r, lo + rr], true));
        segs.push(ln([r, lo + rr], if rounded >= 1 { [r, hi - rr] } else { [r, hi] }));
    } else {
        segs.push(ln([0.0, lo], [r, lo]));
        segs.push(ln([r, lo], if rounded >= 1 { [r, hi - rr] } else { [r, hi] }));
    }
    if rounded >= 1 {
        segs.push(arc([flat, hi - rr], [r, hi - rr], [flat, hi], true));
        if flat > 0.0 {
            segs.push(ln([flat, hi], [0.0, hi]));
        }
    } else {
        segs.push(ln([r, hi], [0.0, hi]));
    }
    segs.push(ln([0.0, hi], [0.0, lo]));
    let u = [0.0, sind(tilt), cosd(tilt)];
    let mid = [l / 2.0, 0.0, t / 2.0];
    let (s0, s1) = ((-2.5 * r - t / 2.0) / u[2], (t + 3.5 * r - t / 2.0) / u[2]);
    let drum = revolve_about(&region(segs, vec![])?, along(mid, s0, u), EX, UP, None)?;
    let slot = swept(&drum, slide(u.map(|c| c * (s1 - s0))))?;
    cut_big(&boxed([0.0, -w / 2.0, 0.0], [l, w / 2.0, t])?, &slot)
}
