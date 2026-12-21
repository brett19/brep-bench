//! Helpers the boolean and tangent cases share: primitives placed in a given frame (where a case
//! says where a seam or pole goes), and the solid paraboloid turned from its parabola.
#![allow(dead_code)]
use crate::kit::*;

/// The ball of radius `r` about the frame's origin, its poles on the frame's z axis and its seam
/// the meridian through the frame's x axis.
pub fn ball_in(f: &Frame, r: f64) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::sphere(f, mm(r), cx))?))
}

/// The cylinder of radius `r` up the frame's z axis for `h`, its seam on the frame's x axis.
pub fn cyl_in(f: &Frame, r: f64, h: f64) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::cylinder(f, mm(r), mm(h), cx))?))
}

/// The torus about the frame's z axis, its section's seam the meridian through the frame's x axis.
pub fn torus_in(f: &Frame, major: f64, minor: f64) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::torus(f, mm(major), mm(minor), cx))?))
}

/// `v` scaled to length 1.
pub fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / l)
}

/// The solid paraboloid `x² + y² ≤ k z`, `z ≤ top`: the parabola `z = ρ²/k` turned about the z
/// axis, the parabola given exactly as a polynomial cubic Bézier (the quadratic one raised).
pub fn paraboloid(k: f64, top: f64) -> R<Brep> {
    let a = (k * top).sqrt();
    let section = region(
        vec![
            Segment::cubic(p2(0.0, 0.0), p2(a / 3.0, 0.0), p2(2.0 * a / 3.0, top / 3.0), p2(a, top)),
            Segment::line(p2(a, top), p2(0.0, top)),
            Segment::line(p2(0.0, top), p2(0.0, 0.0)),
        ],
        vec![],
    )?;
    revolve_z(&section, 360.0)
}
