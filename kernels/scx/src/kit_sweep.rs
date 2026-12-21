//! Helpers the sweep, loft, spline and NURBS cases share: paths and sweeps, lofts, NURBS curves
//! and surfaces, sheets and their stitch into solids. Each is a call (or a few) into scx.
#![allow(dead_code)]

use crate::kit::*;
pub use scx_make::loft::{Loft, Section};
pub use scx_make::{Orientation, PathFrame, Piece, RailFit, Shape};
pub use scx_nurbs::{Approach, KnotVector, NurbsCurve};
pub use scx_nurbs_surface::{Net, NurbsSurface, ParamAxis};
pub use scx_num::units::Accuracy;
pub use scx_num::vector3d::UnitVec3;

pub fn unit(v: [f64; 3]) -> R<UnitVec3> {
    v3(v).normalized().ok_or_else(|| Refusal("a zero direction".into()))
}

// ---- paths and sweeps ----

pub fn line(a: [f64; 3], b: [f64; 3]) -> Piece {
    Piece::Line { from: p3(a), to: p3(b) }
}

/// The arc from `start`, `angle` radians right-handed about the line through `centre` along
/// `axis`.
pub fn arc(centre: [f64; 3], axis: [f64; 3], start: [f64; 3], angle: f64) -> R<Piece> {
    Ok(Piece::Arc { centre: p3(centre), axis: unit(axis)?, start: p3(start), angle })
}

pub fn path(pieces: &[Piece]) -> R<scx_make::Path> {
    Ok(scx_make::Path::new(pieces, doc().resolution())?)
}

/// `region`, drawn in `plane`'s xy plane (its origin the path's start, its z the start's
/// tangent), swept along `pieces` by `frame`.
pub fn sweep_by(region: &Region, plane: &Frame, pieces: &[Piece], frame: PathFrame) -> R<Brep> {
    Ok(made(|cx| Ok(scx_make::sweep(region, plane, &path(pieces)?, &frame, cx)?))?.body)
}

/// The plain sweep: square to the path, no twist, no scale.
pub fn sweep(region: &Region, plane: &Frame, pieces: &[Piece]) -> R<Brep> {
    sweep_by(region, plane, pieces, PathFrame::Shaped(Shape::PLAIN))
}

// ---- lofts ----

pub fn section(f: Frame, segs: Vec<Segment>) -> Section {
    Section::new(f, segs)
}

pub fn loft(sections: &[Section]) -> R<Brep> {
    Ok(with_cx(|cx| scx_make::loft::loft(sections, &Loft::new(), cx))?
        .body)
}

pub fn tol(mm_: f64) -> R<Accuracy> {
    Accuracy::new(mm(mm_)).ok_or_else(|| Refusal("no such tolerance".into()))
}

// ---- NURBS ----

/// The clamped knots of a Bézier of degree `p`.
pub fn bezier_knots(p: usize) -> R<KnotVector> {
    Ok(KnotVector::new(p, [vec![0.0; p + 1], vec![1.0; p + 1]].concat())?)
}

pub fn knots(p: usize, k: &[f64]) -> R<KnotVector> {
    Ok(KnotVector::new(p, k.to_vec())?)
}

pub fn curve(k: KnotVector, pts: Vec<[f64; 3]>, w: Option<Vec<f64>>) -> R<NurbsCurve<3>> {
    Ok(NurbsCurve::new(k, pts, w)?)
}

/// The surface on `ku` x `kv` with `net[i][j]` the control point i along u and j along v.
pub fn surface(
    ku: KnotVector,
    kv: KnotVector,
    net: &[Vec<[f64; 3]>],
    w: Option<&[Vec<f64>]>,
) -> R<NurbsSurface<3>> {
    let (n, m) = (net.len(), net[0].len());
    let pts = Net::new(n, m, net.concat())?;
    let w = match w {
        Some(w) => Some(Net::new(n, m, w.concat())?),
        None => None,
    };
    Ok(NurbsSurface::new(ku, kv, pts, w)?)
}

/// The Bézier pieces of a non-rational curve, each raised to degree 3 (by the kernel's own
/// knot insertion, split and degree elevation).
pub fn cubics(c: &NurbsCurve<3>) -> R<Vec<[[f64; 3]; 4]>> {
    let p = c.degree();
    let mut c = c.clone();
    let inner: Vec<f64> = c
        .knot_vector()
        .breakpoints()
        .map(|(k, _)| k)
        .filter(|k| *k > c.domain().min() && *k < c.domain().max())
        .collect();
    for k in inner {
        let have = c.knot_vector().multiplicity(k);
        if have < p {
            c = c.insert_knot(k, p - have)?;
        }
    }
    let mut out = Vec::new();
    for piece in c.split_at_c0()? {
        let piece = if p < 3 { piece.elevate(3 - p)? } else { piece };
        let q = piece.points();
        if q.len() != 4 {
            return refuse("a Bézier piece of degree above 3");
        }
        out.push([q[0], q[1], q[2], q[3]]);
    }
    Ok(out)
}

// ---- sheets and stitching ----

/// The flat sheet of the loop `segs` in `f`'s xy plane.
pub fn flat(f: &Frame, segs: Vec<Segment>) -> R<Brep> {
    Ok(made(|cx| Ok(scx_make::sheet(&[region(segs, vec![])?], f, cx)?))?.body)
}

/// The flat polygon through the points `pts` (in one plane), in order.
pub fn flat_polygon(pts: &[[f64; 3]]) -> R<Brep> {
    let (a, b, c) = (v3(pts[0]), v3(pts[1]), v3(pts[2]));
    let n = (b - a).cross(c - a);
    let f = Frame::new(p3(pts[0]), n, b - a).ok_or_else(|| Refusal("a degenerate polygon".into()))?;
    let local: Vec<[f64; 2]> = pts
        .iter()
        .map(|p| {
            let d = v3(*p) - a;
            [d.dot(f.x().as_vec()), d.dot(f.y().as_vec())]
        })
        .collect();
    flat(&f, polygon(&local))
}

/// The face of `s` over its whole domain, as a sheet.
pub fn nurbs_face(s: NurbsSurface<3>) -> R<Brep> {
    Ok(with_cx(|cx| scx_make::nurbs_sheet(s, None, cx))?.body)
}

/// The sheets stitched into one closed solid.
pub fn stitched(sheets: &[Brep]) -> R<Brep> {
    let refs: Vec<&Brep> = sheets.iter().collect();
    Ok(with_cx(|cx| scx_stitch::stitch(&refs, scx_stitch::Want::Solid, cx))?.done.body)
}

/// The upright flat side between the curve `c` (in a vertical plane) and the plane z = `base`. A non-rational curve of degree 3 or less bounds a
/// planar sheet with its Bézier piece; any other (rational, of higher degree, or of several
/// pieces, whose joints the stitch would have to cut the patch's edge at) is the ruled NURBS
/// sheet between the curve and its shadow on the floor (flat, in the same plane).
pub fn side_under(c: &NurbsCurve<3>, base: f64) -> R<Brep> {
    let pts = c.points();
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let pieces = c.knot_vector().span_count();
    if c.is_rational() || c.degree() > 3 || pieces > 1 {
        let net: Vec<Vec<[f64; 3]>> = pts.iter().map(|p| vec![[p[0], p[1], base], *p]).collect();
        let w = c.weights().map(|w| w.iter().map(|w| vec![*w, *w]).collect::<Vec<_>>());
        let s = surface(c.knot_vector().clone(), bezier_knots(1)?, &net, w.as_deref())?;
        return nurbs_face(s);
    }
    let along = v3([b[0] - a[0], b[1] - a[1], 0.0]);
    let f = Frame::new(p3([a[0], a[1], base]), along.cross(Vec3::Z), along)
        .ok_or_else(|| Refusal("a side with no width".into()))?;
    let loc = |p: [f64; 3]| {
        let d = v3([p[0] - a[0], p[1] - a[1], 0.0]);
        p2(d.dot(f.x().as_vec()), p[2] - base)
    };
    let len = along.length();
    let mut segs = Vec::new();
    for q in cubics(c)? {
        segs.push(Segment::cubic(loc(q[0]), loc(q[1]), loc(q[2]), loc(q[3])));
    }
    segs.push(Segment::line(loc(b), p2(len, 0.0)));
    segs.push(Segment::line(p2(len, 0.0), p2(0.0, 0.0)));
    segs.push(Segment::line(p2(0.0, 0.0), loc(a)));
    flat(&f, segs)
}

/// The block on the floor z = 0 under `top`, a patch whose x runs with u alone and y with v
/// alone (so it is the graph of a height over the rectangle of its corners): the patch as a
/// sheet, the floor, and the four upright sides under its four edges, stitched into a solid.
pub fn block_under(top: NurbsSurface<3>) -> R<Brep> {
    block_to(top, 0.0)
}

/// The block between the patch `top` (as [`block_under`]) and the plane z = `base`, above or
/// below it.
pub fn block_to(top: NurbsSurface<3>, base: f64) -> R<Brep> {
    let d = top.domain();
    let (u0, u1, v0, v1) = (d.x_min(), d.x_max(), d.y_min(), d.y_max());
    // the patch first: where the stitch joins two edges it keeps the first sheet's curve, and a
    // flat face takes a pcurve of a NURBS edge exactly, where a NURBS face would need a fit
    let mut sheets = vec![nurbs_face(top.clone())?];
    for (axis, t) in [(ParamAxis::U, u0), (ParamAxis::U, u1), (ParamAxis::V, v0), (ParamAxis::V, v1)] {
        sheets.push(side_under(&top.iso(axis, t)?, base)?);
    }
    let corner = |u: f64, v: f64| -> R<[f64; 3]> {
        let p = top.point([u, v], [Approach::Above, Approach::Above])?;
        Ok([p[0], p[1], base])
    };
    sheets.push(flat_polygon(&[corner(u0, v0)?, corner(u1, v0)?, corner(u1, v1)?, corner(u0, v1)?])?);
    stitched(&sheets)
}

/// `body` moved by the affine map `a`.
pub fn moved(body: &Brep, a: &scx_num::math::Affine) -> R<Brep> {
    let mut d = body.edit();
    d.transform(a, &doc())?;
    d.finish(&doc()).map(|(b, _)| b).map_err(|u| Refusal(format!("{:?}", u.cause)))
}

pub fn translated(body: &Brep, by: [f64; 3]) -> R<Brep> {
    moved(body, &scx_num::math::Affine::translation(v3(by)))
}

/// `body` turned `angle` radians right-handed about the line through `o` along `axis`.
pub fn turned(body: &Brep, o: [f64; 3], axis: [f64; 3], angle: f64) -> R<Brep> {
    moved(body, &scx_num::math::Affine::rotation(p3(o), v3(axis), angle)?)
}

/// The block on the floor z = 0 under `top` (as [`block_under`]), made another way: the box over
/// the rectangle of the patch's corners, up to the patch's height at its middle, its top face
/// then put on the patch by scx's face replacement, which closes the sides up to it.
pub fn block_replaced(top: NurbsSurface<3>) -> R<Brep> {
    let d = top.domain();
    let (u0, u1, v0, v1) = (d.x_min(), d.x_max(), d.y_min(), d.y_max());
    let at_ = |u: f64, v: f64| top.point([u, v], [Approach::Above, Approach::Above]);
    let (lo, hi, mid) = (at_(u0, v0)?, at_(u1, v1)?, at_(0.5 * (u0 + u1), 0.5 * (v0 + v1))?);
    let block = boxed([lo[0], lo[1], 0.0], [hi[0], hi[1], mid[2]])?;
    let face = face_at(&block, [mid[0], mid[1], mid[2]])?;
    let s = scx_surface::Surface::Nurbs(std::sync::Arc::new(top));
    Ok(with_cx(|cx| scx_local::replace_faces(&block, &[(face, s)], cx))?.body)
}
