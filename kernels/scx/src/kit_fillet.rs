//! Shared by the fillet and fill cases: profile pieces (ellipses, arcs, polygons with rounded
//! corners), prisms, picking edges and vertices by where they lie, and the blend sizes the
//! cases name (a radius law, a conic). Each helper draws what a case describes or makes one
//! call into scx.
#![allow(dead_code)]

use crate::kit::*;
use scx_planar::Sense;

pub use scx_blend::{BlendAsk, EdgeLaw, Size};
pub use scx_surface::blend::{LawRound, Measure, Rho, Section};

// ---- profiles ----

/// The ellipse about `(cx, cy)` with semi-axes `a` along x and `b` along y, as four quarters.
pub fn ellipse(cx: f64, cy: f64, a: f64, b: f64) -> Vec<Segment> {
    let c = p2(cx, cy);
    let (major, ratio) = if a >= b {
        (scx_num::vector2d::Vec2::new(a, 0.0), b / a)
    } else {
        (scx_num::vector2d::Vec2::new(0.0, b), a / b)
    };
    let q = [p2(cx + a, cy), p2(cx, cy + b), p2(cx - a, cy), p2(cx, cy - b)];
    (0..4).map(|i| Segment::ellipse(c, major, ratio, [q[i], q[(i + 1) % 4]], Sense::Forward)).collect()
}

/// The arc about `c` from `s` to `e`, counter-clockwise when `ccw`.
pub fn arc(c: [f64; 2], s: [f64; 2], e: [f64; 2], ccw: bool) -> Segment {
    let sense = if ccw { Sense::Forward } else { Sense::Reversed };
    Segment::arc(p2(c[0], c[1]), p2(s[0], s[1]), p2(e[0], e[1]), sense)
}

pub fn ln(a: [f64; 2], b: [f64; 2]) -> Segment {
    Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
}

/// The polygon through `corners` in order, each corner rounded by the arc of its radius
/// tangent to both sides (0 for a sharp corner).
pub fn rounded(corners: &[([f64; 2], f64)]) -> Vec<Segment> {
    let n = corners.len();
    let unit = |a: [f64; 2], b: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        [dx / l, dy / l]
    };
    let mut cuts = Vec::new();
    for i in 0..n {
        let (v, r) = corners[i];
        let (p, q) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
        if r == 0.0 {
            cuts.push((v, v, None));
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
        cuts.push((t1, t2, Some(arc(c, t1, t2, left))));
    }
    let mut out = Vec::new();
    for i in 0..n {
        let (_, t2, a) = &cuts[i];
        if let Some(a) = a {
            out.push(a.clone());
        }
        let next = cuts[(i + 1) % n].0;
        if (t2[0] - next[0]).hypot(t2[1] - next[1]) > 1e-12 {
            out.push(ln(*t2, next));
        }
    }
    out
}

// ---- solids ----

/// The prism on `outer` in the plane z = `z0`, up `h`.
pub fn prism(outer: Vec<Segment>, z0: f64, h: f64) -> R<Brep> {
    extrude(&region(outer, vec![])?, &at([0.0, 0.0, z0]), 0.0, h)
}

/// The prism on the polygon `pts`, read as (x, z) in the plane y = `y0`, from there to `y0 + h`.
pub fn xz_prism(pts: &[[f64; 2]], y0: f64, h: f64) -> R<Brep> {
    // the frame's z is the world's y, its x the world's x, so its y is the world's -z
    let flipped: Vec<[f64; 2]> = pts.iter().map(|p| [p[0], -p[1]]).collect();
    let f = frame([0.0, y0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    extrude(&region(polygon(&flipped), vec![])?, &f, 0.0, h)
}

/// The polyhedron with `corners`, each face a ring of corner indices counter-clockwise from
/// outside.
pub fn polyhedron(corners: &[[f64; 3]], rings: &[Vec<usize>]) -> R<Brep> {
    let pts: Vec<Point3> = corners.iter().map(|c| p3(*c)).collect();
    Ok(kept(with_cx(|cx| scx_make::polyhedron(&pts, rings, cx))?))
}

// ---- picking ----

fn pick(body: &Brep, pts: &[[f64; 3]], kind: scx_brep::EntityKind) -> R<Vec<scx_brep::Entity>> {
    let q: Vec<Point3> = pts.iter().map(|p| p3(*p)).collect();
    let picked = scx_bodyq::pick_at(body, &q, kind, mm(1e-6), &mut Budget::unlimited(), &Stop::new())?;
    picked
        .iter()
        .map(|v| v.first().map(|p| p.entity).ok_or_else(|| Refusal("nothing there to pick".into())))
        .collect()
}

/// The edge through each of `pts`.
pub fn edges_at(body: &Brep, pts: &[[f64; 3]]) -> R<Vec<EdgeId>> {
    pick(body, pts, scx_brep::EntityKind::Edge)?
        .into_iter()
        .map(|e| match e {
            scx_brep::Entity::Edge(id) => Ok(id),
            _ => refuse("not an edge"),
        })
        .collect()
}

/// The vertex at `p`.
pub fn vertex_at(body: &Brep, p: [f64; 3]) -> R<scx_brep::VertexId> {
    match pick(body, &[p], scx_brep::EntityKind::Vertex)?.first() {
        Some(scx_brep::Entity::Vertex(v)) => Ok(*v),
        _ => refuse("no vertex there"),
    }
}

/// Five points along an edge: at 0, 1/4, 1/2, 3/4 and 1 of its interval.
pub fn samples(e: scx_brep::Edge<'_>) -> Option<[[f64; 3]; 5]> {
    match &e.geometry().shape {
        scx_brep::EdgeShape::Curve { curve, interval } => {
            let mut s = [[0.0; 3]; 5];
            for (k, slot) in s.iter_mut().enumerate() {
                let t = interval.min() + (interval.max() - interval.min()) * (k as f64) / 4.0;
                *slot = pt(curve.point(t));
            }
            Some(s)
        }
        _ => None,
    }
}

/// The edges of `body` all of whose five samples `keep` accepts.
pub fn edges_all(body: &Brep, keep: impl Fn([f64; 3]) -> bool) -> Vec<EdgeId> {
    body.edges()
        .filter(|e| samples(*e).is_some_and(|s| s.iter().all(|p| keep(*p))))
        .map(|e| e.id())
        .collect()
}

/// The edges lying on the circle about `c` of radius `r` in the plane z = c.z.
pub fn on_circle(body: &Brep, c: [f64; 3], r: f64) -> Vec<EdgeId> {
    edges_all(body, |p| near(p[2], c[2]) && ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs() < 1e-6)
}

/// The edges lying in the plane z = `z`.
pub fn at_height(body: &Brep, z: f64) -> Vec<EdgeId> {
    edges_all(body, |p| (p[2] - z).abs() < 1e-7)
}

// ---- sizes ----

/// A round on `edges` whose radius runs linearly from `r0` at the vertex `from` to `r1` at the
/// edge's other end, its sections circles square to the edge.
pub fn law_round(body: &Brep, edges: Vec<EdgeId>, from: [f64; 3], r0: f64, r1: f64) -> R<BlendAsk> {
    let v = vertex_at(body, from)?;
    let law = EdgeLaw::new(Measure::Radius, LawRound::CrossSection, &[mm(r0), mm(r1)], v)?;
    Ok(BlendAsk { edges, size: Size::Law(std::sync::Arc::new(law)), section: Section::Circle })
}

/// A conic blend of `rho` on `edges` between faces square to each other, its feet `feet` from
/// the edge along each: the chord between the feet is `feet √2`.
pub fn conic(edges: Vec<EdgeId>, rho: f64, feet: f64) -> R<BlendAsk> {
    Ok(BlendAsk {
        edges,
        size: Size::ChordWidth(mm(feet * 2.0_f64.sqrt())),
        section: Section::Conic(Rho::new(rho)?),
    })
}

// ---- sheets and stitching ----

/// The frame of the upright plane through `o` whose x axis runs along `along` and whose y axis
/// is the world's z: a sketch there in (s, z) stands up from the line through `o`.
pub fn upright(o: [f64; 3], along: [f64; 3]) -> R<Frame> {
    // z = x cross y, with y the world's z
    frame(o, [along[1], -along[0], 0.0], along)
}

/// The flat sheet of the region bounded by `outer`, in the frame's xy plane.
pub fn flat(outer: Vec<Segment>, f: &Frame) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::sheet(&[region(outer, vec![])?], f, cx)?))?))
}

/// The sheets sewn into one closed solid by scx's stitch.
pub fn stitch(sheets: &[&Brep]) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_stitch::stitch(sheets, scx_stitch::Want::Solid, cx))?.done))
}

/// The polynomial B\u{e9}zier curve on `points`, as a NURBS.
pub fn bezier(points: &[[f64; 3]]) -> R<scx_curve::Curve> {
    let d = points.len() - 1;
    let knots: Vec<f64> = (0..2 * (d + 1)).map(|i| if i <= d { 0.0 } else { 1.0 }).collect();
    let c = scx_nurbs::NurbsCurve::new(scx_nurbs::KnotVector::new(d, knots)?, points.to_vec(), None)?;
    Ok(scx_curve::Curve::Nurbs(std::sync::Arc::new(c)))
}

/// A patch side: the whole of a B\u{e9}zier curve on `points`.
pub fn side(points: &[[f64; 3]]) -> R<scx_make::PatchSide> {
    Ok(scx_make::PatchSide::new(bezier(points)?, scx_num::extent1d::Extent1d::new(0.0, 1.0).expect("[0, 1]")))
}

/// The bilinearly blended Coons patch of four sides meeting end to end, as a sheet.
pub fn coons(sides: [scx_make::PatchSide; 4]) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::coons(&sides, cx))?))
}

/// The NURBS surface of degrees `du` (rows) and `dv` (columns) on knots `ku`, `kv`, its
/// control net row-major, rational with `weights` when given.
pub fn nurbs_surface(
    (du, ku): (usize, Vec<f64>),
    (dv, kv): (usize, Vec<f64>),
    rows: usize,
    points: Vec<[f64; 3]>,
    weights: Option<Vec<f64>>,
) -> R<scx_nurbs_surface::NurbsSurface<3>> {
    use scx_nurbs::KnotVector;
    use scx_nurbs_surface::{Net, NurbsSurface};
    let cols = points.len() / rows;
    let w = match weights {
        Some(w) => Some(Net::new(rows, cols, w)?),
        None => None,
    };
    Ok(NurbsSurface::new(KnotVector::new(du, ku)?, KnotVector::new(dv, kv)?, Net::new(rows, cols, points)?, w)?)
}

/// The face of `s` over the box `[u0, u1] x [v0, v1]` of its parameters, as a sheet.
pub fn nurbs_face(s: &scx_nurbs_surface::NurbsSurface<3>, u: [f64; 2], v: [f64; 2]) -> R<Brep> {
    let b = scx_num::extent2d::Extent2d::from_bounds(u[0], v[0], u[1], v[1]).ok_or_else(|| Refusal("no box".into()))?;
    Ok(kept(with_cx(|cx| scx_make::nurbs_sheet(s.clone(), Some(&scx_make::Bound::Box(b)), cx))?))
}
