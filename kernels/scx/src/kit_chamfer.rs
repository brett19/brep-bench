//! Helpers the chamfer cases share: the three ways scx sizes a chamfer, the corner option, an
//! ellipse profile, the polyhedron, and picking an edge by the circle it lies on.
#![allow(dead_code)]

use crate::kit::*;
pub use scx_blend::{BlendAsk, BlendOptions, Chamfer, ChamferCorner, Size};
use scx_surface::blend::Section;

/// The ask chamfering `edges` by `c`.
pub fn ask(edges: Vec<EdgeId>, c: Chamfer) -> BlendAsk {
    BlendAsk { edges, size: Size::Chamfer(c), section: Section::Chord }
}

/// One `scx_blend::blend_with` call, with chamfers meeting three or more at a corner either
/// cut flat (`facet`) or run on to a point (the mitre).
pub fn blend_corner(body: &Brep, asks: &[BlendAsk], facet: bool) -> R<Brep> {
    let mut opts = BlendOptions::default();
    opts.chamfer_corner = if facet { ChamferCorner::Facet } else { ChamferCorner::Mitre };
    Ok(kept(with_cx(|cx| scx_blend::blend_with(body, asks, &opts, cx))?.done))
}

/// `edges` chamfered `first` back along the face through `on` and `second` along the other.
pub fn chamfer_two(body: &Brep, edges: Vec<EdgeId>, first: f64, second: f64, on: [f64; 3]) -> R<Brep> {
    let along = face_at(body, on)?;
    blend(body, &[ask(edges, Chamfer::Distances { first: mm(first), second: mm(second), along })])
}

/// `edges` chamfered `d` back along the face through `on`, the chamfer at `deg` degrees to it.
pub fn chamfer_angle(body: &Brep, edges: Vec<EdgeId>, d: f64, deg: f64, on: [f64; 3]) -> R<Brep> {
    let along = face_at(body, on)?;
    let c = Chamfer::DistanceAngle { distance: mm(d), angle: deg.to_radians(), along };
    blend(body, &[ask(edges, c)])
}

/// The edges of `body` lying on the circle of radius `r` about the z axis at height `z`
/// (checked at the ends and the middle).
pub fn on_zcircle(body: &Brep, z: f64, r: f64) -> Vec<EdgeId> {
    on_circle(body, [0.0, 0.0, z], r)
}

/// The edges of `body` lying on the horizontal circle of radius `r` about `c`.
pub fn on_circle(body: &Brep, c: [f64; 3], r: f64) -> Vec<EdgeId> {
    let on = |p: [f64; 3]| near(p[2], c[2]) && near((p[0] - c[0]).hypot(p[1] - c[1]), r);
    body.edges()
        .filter(|e| {
            on(pt(e.start().point())) && on(pt(e.end().point())) && midpoint(*e).is_some_and(on)
        })
        .map(|e| e.id())
        .collect()
}

/// A point at `rho` from the z axis, at 135 degrees round it (off every seam), at height `z`.
pub fn rz(rho: f64, z: f64) -> [f64; 3] {
    let a = 135.0_f64.to_radians();
    [rho * a.cos(), rho * a.sin(), z]
}

/// The ellipse about `(x, y)` with semi-axes `a` along x and `b` along y, as four quarter arcs.
pub fn ellipse(x: f64, y: f64, a: f64, b: f64) -> Vec<Segment> {
    let c = p2(x, y);
    let (major, ratio) = if a >= b { (scx_num::vector2d::Vec2::new(a, 0.0), b / a) } else { (scx_num::vector2d::Vec2::new(0.0, b), a / b) };
    let q = [p2(x + a, y), p2(x, y + b), p2(x - a, y), p2(x, y - b)];
    (0..4)
        .map(|i| Segment::ellipse(c, major, ratio, [q[i], q[(i + 1) % 4]], scx_num::frame::Sense::Forward))
        .collect()
}

/// The solid bounded by planar faces: its corners, and each face's ring of corner indices,
/// counter-clockwise seen from outside.
pub fn polyhedron(corners: &[[f64; 3]], rings: &[&[usize]]) -> R<Brep> {
    let pts: Vec<Point3> = corners.iter().map(|c| p3(*c)).collect();
    Ok(kept(with_cx(|cx| scx_make::polyhedron(&pts, rings, cx))?))
}

/// The octahedron `|x| + |y| + |z| <= a`.
pub fn octahedron(a: f64) -> R<Brep> {
    polyhedron(
        &[[a, 0.0, 0.0], [-a, 0.0, 0.0], [0.0, a, 0.0], [0.0, -a, 0.0], [0.0, 0.0, a], [0.0, 0.0, -a]],
        &[&[0, 2, 4], &[2, 1, 4], &[1, 3, 4], &[3, 0, 4], &[2, 0, 5], &[1, 2, 5], &[3, 1, 5], &[0, 3, 5]],
    )
}

/// The vertex of `body` at `p`, within a micron.
pub fn vertex_at(body: &Brep, p: [f64; 3]) -> R<scx_brep::VertexId> {
    let picked = scx_bodyq::pick_at(
        body,
        &[p3(p)],
        scx_brep::EntityKind::Vertex,
        mm(1e-6),
        &mut Budget::unlimited(),
        &Stop::new(),
    )?;
    match picked.first().and_then(|v| v.first()).map(|p| p.entity) {
        Some(scx_brep::Entity::Vertex(v)) => Ok(v),
        _ => refuse("no vertex there"),
    }
}
