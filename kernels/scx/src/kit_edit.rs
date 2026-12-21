//! What the edit cases share: turned profiles drawn with lines and arcs, prisms, and the local
//! edits `scx_local` makes (`delete_faces`, `move_faces`) on faces picked by a point on each.
#![allow(dead_code)]

use crate::kit::*;
pub use scx_local::Motion;
use scx_surface::Surface;

/// The point at distance `rho` from the z axis, 135 degrees round it (off every seam), at `z`.
pub fn rz(rho: f64, z: f64) -> [f64; 3] {
    let a = 135.0_f64.to_radians();
    [rho * a.cos(), rho * a.sin(), z]
}

pub fn ln(a: [f64; 2], b: [f64; 2]) -> Segment {
    Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
}

/// The arc about `c` from `s` to `e`, counter-clockwise or not.
pub fn arc(c: [f64; 2], s: [f64; 2], e: [f64; 2], ccw: bool) -> Segment {
    let sense = if ccw { scx_num::frame::Sense::Forward } else { scx_num::frame::Sense::Reversed };
    Segment::arc(p2(c[0], c[1]), p2(s[0], s[1]), p2(e[0], e[1]), sense)
}

/// The section drawn in (radius, height), turned a whole turn about the z axis.
pub fn turned(section: Vec<Segment>) -> R<Brep> {
    revolve_z(&region(section, vec![])?, 360.0)
}

/// The polygon in (radius, height), turned a whole turn about the z axis.
pub fn turned_poly(pts: &[[f64; 2]]) -> R<Brep> {
    turned(polygon(pts))
}

/// The outline in the plane z = `z0`, extruded up `h`.
pub fn prism(outline: Vec<Segment>, z0: f64, h: f64) -> R<Brep> {
    extrude(&region(outline, vec![])?, &at([0.0, 0.0, z0]), 0.0, h)
}

/// The polygon of `pts` read as (x, z) in the plane y = `y0`, extruded along y for `h`.
pub fn xz_prism(pts: &[[f64; 2]], y0: f64, h: f64) -> R<Brep> {
    // the frame's z is the world's y and its x the world's x, so its y is the world's -z
    let f = frame([0.0, y0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let flipped: Vec<[f64; 2]> = pts.iter().map(|p| [p[0], -p[1]]).collect();
    extrude(&region(polygon(&flipped), vec![])?, &f, 0.0, h)
}

fn unit(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    [dx / l, dy / l]
}

/// The polygon through `corners`, each corner rounded to its radius (zero: sharp): the lines
/// between the tangent points and the arc at each rounded corner.
pub fn rounded(corners: &[([f64; 2], f64)]) -> Vec<Segment> {
    let n = corners.len();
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
            out.push(ln(*t2, next));
        }
    }
    out
}

/// The middle of the arc `rounded` puts at corner `i`.
pub fn round_mid(corners: &[([f64; 2], f64)], i: usize) -> [f64; 2] {
    let n = corners.len();
    let (v, r) = corners[i];
    let (p, q) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
    let (u1, u2) = (unit(v, p), unit(v, q));
    let half = (u1[0] * u2[0] + u1[1] * u2[1]).acos() / 2.0;
    let bis = unit([0.0, 0.0], [u1[0] + u2[0], u1[1] + u2[1]]);
    let d = r / half.sin() - r;
    [v[0] + bis[0] * d, v[1] + bis[1] * d]
}

/// The edges of `body` whose midpoints are the points `at`.
pub fn edges_at(body: &Brep, at: &[[f64; 3]]) -> Vec<EdgeId> {
    edges_mid(body, |m| at.iter().any(|p| (0..3).all(|k| near(m[k], p[k]))))
}

/// The edges of `body` on the circle of radius `rho` about the z axis at height `z`.
pub fn rim(body: &Brep, z: f64, rho: f64) -> Vec<EdgeId> {
    edges_mid(body, |m| near(m[2], z) && (m[0].hypot(m[1]) - rho).abs() < 1e-6)
}

/// The faces of `body` through the points `at`.
pub fn faces_at(body: &Brep, at: &[[f64; 3]]) -> R<Vec<FaceId>> {
    let mut out = Vec::new();
    for p in at {
        let f = face_at(body, *p)?;
        if !out.contains(&f) {
            out.push(f);
        }
    }
    Ok(out)
}

/// The faces of `body` whose surface satisfies `keep`.
pub fn faces_on(body: &Brep, keep: impl Fn(&Surface) -> bool) -> Vec<FaceId> {
    body.faces().filter(|f| keep(f.surface())).map(|f| f.id()).collect()
}

/// `body` with `faces` deleted, the gap closed by the faces round them.
pub fn delete(body: &Brep, faces: &[FaceId]) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_local::delete_faces(body, faces, cx))?))
}

/// `body` with the faces through the points `at` deleted.
pub fn delete_at(body: &Brep, at: &[[f64; 3]]) -> R<Brep> {
    delete(body, &faces_at(body, at)?)
}

/// `body` with every face that is not a plane deleted.
pub fn delete_curved(body: &Brep) -> R<Brep> {
    delete(body, &faces_on(body, |s| !matches!(s, Surface::Plane(_))))
}

/// `body` with every face on a torus deleted.
pub fn delete_tori(body: &Brep) -> R<Brep> {
    delete(body, &faces_on(body, |s| matches!(s, Surface::Torus(_))))
}

/// `body` with the faces through the points `at` moved by `by`.
pub fn move_at(body: &Brep, at: &[[f64; 3]], by: Motion) -> R<Brep> {
    let faces = faces_at(body, at)?;
    Ok(kept(with_cx(|cx| scx_local::move_faces(body, &faces, by, cx))?))
}

pub fn translate(v: [f64; 3]) -> Motion {
    Motion::Translate(v3(v))
}

/// Each face moved along its outward normal by `d` (negative: into the solid).
pub fn offset(d: f64) -> Motion {
    Motion::Offset(mm(d))
}
