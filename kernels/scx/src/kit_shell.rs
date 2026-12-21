//! Helpers the shell and draft cases share: sections in (rho, z) with arcs and rounded corners,
//! turned about the z axis; the shell of a body opened at faces named by a point on each; the
//! draft of faces named by a point on each about a plane z = const.
#![allow(dead_code)]

use crate::kit::*;
use scx_planar::Sense;

pub use scx_offset::Join;
pub use std::f64::consts::FRAC_1_SQRT_2;

/// The arc about `c` from `s` to `e`, counter-clockwise when `ccw`.
pub fn arc(c: [f64; 2], s: [f64; 2], e: [f64; 2], ccw: bool) -> Segment {
    let sense = if ccw { Sense::Forward } else { Sense::Reversed };
    Segment::arc(p2(c[0], c[1]), p2(s[0], s[1]), p2(e[0], e[1]), sense)
}

pub fn line(a: [f64; 2], b: [f64; 2]) -> Segment {
    Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
}

/// A quarter of the axis-aligned ellipse about `c` with semi-axes `a` (along x) and `b` (along
/// y), counter-clockwise from `s` to `e`, each on an axis.
pub fn quarter(c: [f64; 2], a: f64, b: f64, s: [f64; 2], e: [f64; 2]) -> Segment {
    let (major, ratio) = if a >= b {
        (scx_num::vector2d::Vec2::new(a, 0.0), b / a)
    } else {
        (scx_num::vector2d::Vec2::new(0.0, b), a / b)
    };
    Segment::ellipse(p2(c[0], c[1]), major, ratio, [p2(s[0], s[1]), p2(e[0], e[1])], Sense::Forward)
}

/// The polygon through `corners`, each corner rounded to its radius (0: sharp), in order.
pub fn rounded(corners: &[([f64; 2], f64)]) -> Vec<Segment> {
    let n = corners.len();
    let unit = |a: [f64; 2], b: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        [dx / l, dy / l]
    };
    // per corner: the tangent points on the incoming and outgoing sides, and the arc between
    let mut cut = Vec::new();
    for i in 0..n {
        let (v, r) = corners[i];
        let (p, q) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
        if r == 0.0 {
            cut.push((v, v, None));
            continue;
        }
        let (u1, u2) = (unit(v, p), unit(v, q));
        let half = (u1[0] * u2[0] + u1[1] * u2[1]).acos() / 2.0;
        let t = r / half.tan();
        let t1 = [v[0] + u1[0] * t, v[1] + u1[1] * t];
        let t2 = [v[0] + u2[0] * t, v[1] + u2[1] * t];
        let bis = unit([0.0, 0.0], [u1[0] + u2[0], u1[1] + u2[1]]);
        let d = r / half.sin();
        let c = [v[0] + bis[0] * d, v[1] + bis[1] * d];
        let left = (v[0] - p[0]) * (q[1] - v[1]) - (v[1] - p[1]) * (q[0] - v[0]) > 0.0;
        cut.push((t1, t2, Some(arc(c, t1, t2, left))));
    }
    let mut out = Vec::new();
    for i in 0..n {
        let (_, t2, a) = &cut[i];
        if let Some(a) = a {
            out.push(*a);
        }
        let next = cut[(i + 1) % n].0;
        if (t2[0] - next[0]).hypot(t2[1] - next[1]) > 1e-12 {
            out.push(line(*t2, next));
        }
    }
    out
}

/// The closed section `segs` in (rho, z) turned a whole turn about the z axis.
pub fn turned(segs: Vec<Segment>) -> R<Brep> {
    revolve_z(&region(segs, vec![])?, 360.0)
}

/// The polygon `pts` in (rho, z) turned a whole turn about the z axis.
pub fn turned_poly(pts: &[[f64; 2]]) -> R<Brep> {
    turned(polygon(pts))
}

/// The prism on the polygon `pts` in the plane z = `z0`, up to `z1`.
pub fn prism(pts: &[[f64; 2]], z0: f64, z1: f64) -> R<Brep> {
    extrude(&region(polygon(pts), vec![])?, &at([0.0; 3]), z0, z1)
}

/// The prism on the outline `segs` in the plane z = `z0`, up to `z1`.
pub fn prism_of(segs: Vec<Segment>, z0: f64, z1: f64) -> R<Brep> {
    extrude(&region(segs, vec![])?, &at([0.0; 3]), z0, z1)
}

/// A point at distance `rho` from the z axis, 135 degrees round it (off every seam), at `z`.
pub fn rz(rho: f64, z: f64) -> [f64; 3] {
    let a = 135.0_f64.to_radians();
    [rho * a.cos(), rho * a.sin(), z]
}

/// The faces of `body` through `pts`, one each.
pub fn faces_at(body: &Brep, pts: &[[f64; 3]]) -> R<Vec<FaceId>> {
    pts.iter().map(|p| face_at(body, *p)).collect()
}

/// `body` shelled to thickness `t` (negative: inward), opened at the faces through `open`.
pub fn shell(body: &Brep, open: &[[f64; 3]], t: f64, join: Join) -> R<Brep> {
    let open = faces_at(body, open)?;
    Ok(kept(with_cx(|cx| scx_offset::shell(body, &open, mm(t), join, cx))?))
}

/// `body` with the faces through `pts` drafted `deg` degrees about the plane z = `z0`, the pull
/// +z (or -z when `down`); positive turns each outward normal toward the pull.
pub fn draft(body: &Brep, pts: &[[f64; 3]], z0: f64, deg: f64, down: bool) -> R<Brep> {
    let faces = faces_at(body, pts)?;
    let plane = scx_surface::Plane::new(at([0.0, 0.0, z0]));
    let pull = v3([0.0, 0.0, if down { -1.0 } else { 1.0 }])
        .normalized()
        .ok_or_else(|| Refusal("no pull".into()))?;
    Ok(kept(with_cx(|cx| scx_local::draft_faces(body, &faces, &plane, pull, deg.to_radians(), cx))?))
}

/// The midpoints of a closed polygon's sides, at height `z`.
pub fn side_points(pts: &[[f64; 2]], z: f64) -> Vec<[f64; 3]> {
    (0..pts.len())
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, z]
        })
        .collect()
}
