//! Helpers shared by the scale, singular, geometry, parts, integration, cnc and feature cases:
//! rigid motions of a body, a ball or cylinder placed with its poles or seam where a case asks,
//! a region turned about any axis, and scx's sweep of a solid. Each is a call into scx.
#![allow(dead_code)]

use crate::kit::*;
pub use scx_make::Motion;
pub use scx_num::math::Affine;

/// `body` moved by the map `a` (scx's `Draft::transform`).
pub fn moved(body: &Brep, a: &Affine) -> R<Brep> {
    let d = doc();
    let mut draft = body.edit();
    draft.transform(a, &d)?;
    Ok(draft.finish(&d)?.0)
}

/// `body` turned by `deg` degrees, right-handed about the line through `o` along `axis`.
pub fn turned(body: &Brep, o: [f64; 3], axis: [f64; 3], deg: f64) -> R<Brep> {
    moved(body, &Affine::rotation(p3(o), v3(axis), deg.to_radians())?)
}

/// `body` slid by `v`.
pub fn slid(body: &Brep, v: [f64; 3]) -> R<Brep> {
    moved(body, &Affine::translation(v3(v)))
}

/// The ball of radius `r` about `c`, its poles on the line through `c` along `z` and its seam
/// in the half plane of `x`.
pub fn ball_on(c: [f64; 3], z: [f64; 3], x: [f64; 3], r: f64) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::sphere(&frame(c, z, x)?, mm(r), cx)?))?))
}

/// The cylinder of radius `r` from `base` along `z` for `h`, its seam on the side of `x`.
pub fn cyl_on(base: [f64; 3], z: [f64; 3], x: [f64; 3], r: f64, h: f64) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::cylinder(&frame(base, z, x)?, mm(r), mm(h), cx)?))?))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The frame at `o` whose y axis is `axis` and whose x axis is `x` (square to it): a section
/// drawn in (radius along x, height along axis) there turns about the line through `o` along
/// `axis` under `scx_make::revolve` and `scx_make::screw`.
pub fn about(o: [f64; 3], axis: [f64; 3], x: [f64; 3]) -> R<Frame> {
    frame(o, cross(x, axis), x)
}

/// The region turned about the line through `o` along `axis`, `x` the direction of its first
/// coordinate: whole, or from `from` to `to` degrees.
pub fn revolve_about(region: &Region, o: [f64; 3], axis: [f64; 3], x: [f64; 3], turn: Option<(f64, f64)>) -> R<Brep> {
    revolve(region, &about(o, axis, x)?, turn.map(|(a, b)| (a.to_radians(), b.to_radians())))
}

/// The solid `body` fills as it moves by `motion` (scx's sweep of a solid).
pub fn sweep_body(body: &Brep, motion: &Motion) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::sweep_solid(body, motion, cx))?))
}

/// The solid `body` fills as it runs the pieces one after another.
pub fn sweep_pieces(body: &Brep, pieces: &[Motion]) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::sweep_solid_pieces(body, pieces, cx))?))
}

/// A screw about the line through `o` along `axis`, by `deg` degrees, rising `pitch` a turn.
pub fn screw_motion(o: [f64; 3], axis: [f64; 3], deg: f64, pitch: f64) -> Motion {
    Motion::Screw { origin: p3(o), axis: v3(axis), angle: deg.to_radians(), pitch }
}

/// A turn about the line through `o` along `axis` by `deg` degrees.
pub fn turn_motion(o: [f64; 3], axis: [f64; 3], deg: f64) -> Motion {
    Motion::Turn { origin: p3(o), axis: v3(axis), angle: deg.to_radians() }
}

/// A slide by `v`.
pub fn slide_motion(v: [f64; 3]) -> Motion {
    Motion::Translate(v3(v))
}

/// The straight segment from `a` to `b`.
pub fn ln(a: [f64; 2], b: [f64; 2]) -> Segment {
    Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
}

/// The arc about `c` from `a` to `b`, counter-clockwise when `ccw`.
pub fn arc(c: [f64; 2], a: [f64; 2], b: [f64; 2], ccw: bool) -> Segment {
    let sense = if ccw { scx_planar::Sense::Forward } else { scx_planar::Sense::Reversed };
    Segment::arc(p2(c[0], c[1]), p2(a[0], a[1]), p2(b[0], b[1]), sense)
}

/// The arc of the axis-aligned ellipse about `c` with semi-axes `a` (along x) and `b` (along
/// y), from `s` to `e`, counter-clockwise when `ccw`.
pub fn ell(c: [f64; 2], a: f64, b: f64, s: [f64; 2], e: [f64; 2], ccw: bool) -> Segment {
    let sense = if ccw { scx_planar::Sense::Forward } else { scx_planar::Sense::Reversed };
    Segment::ellipse(
        p2(c[0], c[1]),
        scx_num::vector2d::Vec2::new(a, 0.0),
        b / a,
        [p2(s[0], s[1]), p2(e[0], e[1])],
        sense,
    )
}

/// The region bounded by the segments alone.
pub fn solid_region(outer: Vec<Segment>) -> R<Region> {
    region(outer, vec![])
}

/// Every face of `body` grown (or, negative, shrunk) by `d`, the edges rounded where they open.
pub fn grown(body: &Brep, d: f64, round: bool) -> R<Brep> {
    let asks: Vec<_> = body.faces().map(|f| (f.id(), mm(d))).collect();
    let join = if round { scx_offset::Join::Round } else { scx_offset::Join::Extend };
    Ok(kept(with_budget(|cx| scx_offset::offset_faces(body, &asks, join, cx))?))
}

/// Runs `f` with an operation context whose work budget is a billion steps, for the long
/// operations (offsets, sweeps of many pieces).
pub fn with_budget<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let d = doc();
    let mut scratch = Scratch::new();
    let settings = Settings::new().with_budget(1_000_000_000);
    let stop = Stop::new();
    let mut cx = Cx::new(&d, &settings, &mut scratch, &stop, &NoTrace);
    f(&mut cx)
}

/// The closed, uniform, periodic B-spline of `degree` (2 or 3, non-rational) on the control
/// points `pts` in order round the loop, as scx's NURBS curve with the first `degree` points
/// repeated and evenly spaced knots, cut by knot insertion into its Bézier spans, each a cubic
/// segment (a quadratic one raised to degree 3).
pub fn periodic_spans(pts: &[[f64; 2]], degree: usize) -> R<Vec<Segment>> {
    let n = pts.len();
    let wrapped: Vec<[f64; 2]> = (0..n + degree).map(|i| pts[i % n]).collect();
    let knots: Vec<f64> = (0..n + 2 * degree + 1).map(|i| i as f64).collect();
    let mut c = scx_nurbs::NurbsCurve::new(scx_nurbs::KnotVector::new(degree, knots)?, wrapped, None)?;
    c = c.clamped()?;
    let (lo, hi) = (degree as f64, (n + degree) as f64);
    let mut k = lo + 1.0;
    while k < hi - 0.5 {
        let have = c.knot_vector().multiplicity(k);
        c = c.insert_knot(k, degree - have)?;
        k += 1.0;
    }
    let p = c.points();
    let mut out = Vec::new();
    for s in 0..n {
        let span = &p[s * degree..=s * degree + degree];
        let cubic = if degree == 3 { span.to_vec() } else { scx_nurbs::bezier::elevate(span, 3 - degree)? };
        let q = |i: usize| p2(cubic[i][0], cubic[i][1]);
        out.push(Segment::cubic(q(0), q(1), q(2), q(3)));
    }
    Ok(out)
}

/// A block standing on the plane through `p` square to `n` (on the side `n` points to),
/// reaching `size` from `p` along the plane both ways and `size` out: for cutting a body by a
/// plane. `x` is a direction in the plane.
pub fn beyond(p: [f64; 3], n: [f64; 3], x: [f64; 3], size: f64) -> R<Brep> {
    let ln = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let lx = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
    let (n, x) = (n.map(|c| c / ln), x.map(|c| c / lx));
    let y = cross(n, x);
    let o = [0, 1, 2].map(|i| p[i] - size * x[i] - size * y[i]);
    block_in(&frame(o, n, x)?, [2.0 * size, 2.0 * size, size])
}

/// The spherical sector of radius `r` and half-angle `deg` about the z axis, apex at the origin.
pub fn sector(r: f64, deg: f64) -> R<Brep> {
    let (s, c) = (deg.to_radians().sin(), deg.to_radians().cos());
    let section = solid_region(vec![
        ln([0.0, 0.0], [r * s, r * c]),
        arc([0.0, 0.0], [r * s, r * c], [0.0, r], true),
        ln([0.0, r], [0.0, 0.0]),
    ])?;
    revolve_z(&section, 360.0)
}

/// The B-spline surface of degrees `deg` on the knots `ku` (rows, u) and `kv` (columns, v),
/// its control points row by row (`pts[i * cols + j]`), rational with `w` (same order).
pub fn nurbs_surface(deg: [usize; 2], ku: Vec<f64>, kv: Vec<f64>, rows: usize, pts: Vec<[f64; 3]>, w: Option<Vec<f64>>) -> R<scx_nurbs_surface::NurbsSurface<3>> {
    use scx_nurbs_surface::{Net, NurbsSurface};
    let cols = pts.len() / rows;
    let w = match w {
        Some(w) => Some(Net::new(rows, cols, w)?),
        None => None,
    };
    Ok(NurbsSurface::new(
        scx_nurbs::KnotVector::new(deg[0], ku)?,
        scx_nurbs::KnotVector::new(deg[1], kv)?,
        Net::new(rows, cols, pts)?,
        w,
    )?)
}

/// The standard biquadratic rational ball's net (nine control points round the axis, u, times
/// five along the meridian from the south pole to the north, v) about the origin, each
/// coordinate scaled by `s`: the ball of radius 1 stretched along x, y and z.
pub fn nurbs_ball(s: [f64; 3]) -> R<scx_nurbs_surface::NurbsSurface<3>> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let c = [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [-1.0, 1.0], [-1.0, 0.0], [-1.0, -1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 0.0]];
    let m = [[0.0, -1.0], [1.0, -1.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let wt = |i: usize| if i % 2 == 1 { h } else { 1.0 };
    let (mut pts, mut w) = (Vec::new(), Vec::new());
    for i in 0..9 {
        for j in 0..5 {
            pts.push([s[0] * m[j][0] * c[i][0], s[1] * m[j][0] * c[i][1], s[2] * m[j][1]]);
            w.push(wt(i) * wt(j));
        }
    }
    let ku = vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0];
    let kv = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
    nurbs_surface([2, 2], ku, kv, 9, pts, Some(w))
}

/// The solid bounded by the one face of a NURBS surface closed in u with a pole at each end of v.
pub fn nurbs_solid(s: scx_nurbs_surface::NurbsSurface<3>) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::nurbs_solid(s, cx))?))
}

/// `body` with its face `f` given the surface `s`, the body closed around it (scx's
/// replace_faces).
pub fn replace(body: &Brep, f: FaceId, s: scx_surface::Surface) -> R<Brep> {
    Ok(kept(with_budget(|cx| scx_local::replace_faces(body, &[(f, s)], cx))?))
}

/// The NURBS surface as a scx surface.
pub fn nurbs(s: scx_nurbs_surface::NurbsSurface<3>) -> scx_surface::Surface {
    scx_surface::Surface::Nurbs(std::sync::Arc::new(s))
}

/// The quadratic Bezier on `a`, `b`, `c` raised to a cubic segment (scx's degree elevation).
pub fn quad(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> R<Segment> {
    let q = scx_nurbs::bezier::elevate(&[a, b, c], 1)?;
    Ok(Segment::cubic(p2(q[0][0], q[0][1]), p2(q[1][0], q[1][1]), p2(q[2][0], q[2][1]), p2(q[3][0], q[3][1])))
}

/// The bilinear saddle z = 10 + xy/8 over the square -10 <= x, y <= 10, the patch of degree 1
/// each way on its four corners.
pub fn saddle() -> R<scx_surface::Surface> {
    let pts = vec![[-10.0, -10.0, 22.5], [-10.0, 10.0, -2.5], [10.0, -10.0, -2.5], [10.0, 10.0, 22.5]];
    Ok(nurbs(nurbs_surface([1, 1], vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0], 2, pts, None)?))
}

/// The drum of radius 8 about z, its floor at z = 0 and its top the saddle: the cylinder's top
/// face given the saddle's surface.
pub fn saddle_drum() -> R<Brep> {
    let drum = zcyl(0.0, 0.0, 8.0, 0.0, 10.0)?;
    let top = face_at(&drum, [0.0, 0.0, 10.0])?;
    replace(&drum, top, saddle()?)
}

/// The sheets stitched into a solid (scx's stitch).
pub fn stitched(sheets: &[&Brep]) -> R<Brep> {
    Ok(kept(with_budget(|cx| scx_stitch::stitch(sheets, scx_stitch::Want::Solid, cx))?.done))
}

/// The flat sheet of `region` in the frame's plane, its front along the frame's z.
pub fn flat(region: &Region, f: &Frame) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::sheet(std::slice::from_ref(region), f, cx))?))
}

/// The rational quadratic circle's nine control points (unit radius) and weights, round from +x.
const CIRCLE: [([f64; 2], f64); 9] = [
    ([1.0, 0.0], 1.0),
    ([1.0, 1.0], std::f64::consts::FRAC_1_SQRT_2),
    ([0.0, 1.0], 1.0),
    ([-1.0, 1.0], std::f64::consts::FRAC_1_SQRT_2),
    ([-1.0, 0.0], 1.0),
    ([-1.0, -1.0], std::f64::consts::FRAC_1_SQRT_2),
    ([0.0, -1.0], 1.0),
    ([1.0, -1.0], std::f64::consts::FRAC_1_SQRT_2),
    ([1.0, 0.0], 1.0),
];
const CIRCLE_KNOTS: [f64; 12] = [0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0];

/// The solid turned about the z axis from a section given as a rational B-spline of degree 2
/// on the knots `kv`, its control points `(rho, z)` with their weights, running from a point on
/// the axis to another: the NURBS surface of revolution (the rational circle round, u, times the
/// section, v), whose two ends of v are poles, closed on its one face (scx's nurbs_solid).
pub fn nurbs_turned(section: &[([f64; 2], f64)], kv: Vec<f64>) -> R<Brep> {
    let (mut pts, mut w) = (Vec::new(), Vec::new());
    for (c, wc) in CIRCLE {
        for &([rho, z], ws) in section {
            pts.push([rho * c[0], rho * c[1], z]);
            w.push(wc * ws);
        }
    }
    nurbs_solid(nurbs_surface([2, 2], CIRCLE_KNOTS.to_vec(), kv, 9, pts, Some(w))?)
}

/// The solid bounded by the disks of radius `r` at z = -h and z = h about the z axis and the
/// surface ruled from the point at angle t on the lower rim to the one at t + 90 degrees on the
/// upper: one NURBS surface, rational round (u) and of degree 1 along v through the lower
/// disk's center, its rim, the upper rim a quarter turn on, and the upper disk's center, closed
/// between those two poles (scx's nurbs_solid). The ruling is the straight line of v between
/// the rims; the disks are its two ends, creased to it at the rims.
pub fn twisted_drum(r: f64, h: f64) -> R<Brep> {
    let (mut pts, mut w) = (Vec::new(), Vec::new());
    for (c, wc) in CIRCLE {
        pts.extend([[0.0, 0.0, -h], [r * c[0], r * c[1], -h], [-r * c[1], r * c[0], h], [0.0, 0.0, h]]);
        w.extend([wc; 4]);
    }
    nurbs_solid(nurbs_surface([2, 1], CIRCLE_KNOTS.to_vec(), vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 9, pts, Some(w))?)
}

/// The region (drawn in (radius, height) of a half plane through the z axis) screwed about z
/// by `turns` whole turns, rising `pitch` a turn, right-handed for a positive pitch (scx's
/// screw).
pub fn screwed(region: &Region, pitch: f64, turns: f64) -> R<Brep> {
    let motion = scx_make::Screw { pitch, turns, law: vec![] };
    Ok(kept(with_cx(|cx| scx_make::screw(region, &xz(), scx_make::ScrewAxis::of(&xz()), &motion, cx))?))
}

/// The thread ridge whose section in each half plane is the trapezoid between the radii `r0`
/// and `r1`, `w0` and `w1` wide along the axis there, centered on z = `z0` + `pitch` (k + phi/2pi):
/// that trapezoid at phi = 0 screwed `turns` turns.
pub fn ridge(r0: f64, w0: f64, r1: f64, w1: f64, z0: f64, pitch: f64, turns: f64) -> R<Brep> {
    let t = solid_region(polygon(&[[r0, z0 - w0 / 2.0], [r1, z0 - w1 / 2.0], [r1, z0 + w1 / 2.0], [r0, z0 + w0 / 2.0]]))?;
    screwed(&t, pitch, turns)
}

/// A move of an upright cutter's tip: straight to a point, or round an arc about the upright
/// line through `centre` by `deg` degrees (anticlockwise seen from above when positive).
#[derive(Debug, Clone, Copy)]
pub enum Move {
    To([f64; 3]),
    Arc { centre: [f64; 2], deg: f64 },
}

/// What the cutter `tool(tip)` (made with its tip at `tip`) takes from `stock` as its tip runs
/// from `start` through the moves: each move swept by scx's sweep of a solid from a cutter made
/// where the last move left the tip, and cut from the stock in turn. A straight move is a
/// slide; an arc is a turn about the arc's upright axis: the cutter is round about its own
/// upright axis, so turning it about a parallel axis sweeps what sliding it round the arc does.
pub fn machined(stock: &Brep, tool: &dyn Fn([f64; 3]) -> R<Brep>, start: [f64; 3], moves: &[Move]) -> R<Brep> {
    let mut stock = stock.clone();
    let mut tip = start;
    for (k, m) in moves.iter().enumerate() {
        let (motion, next) = match *m {
            Move::To(p) => (slide_motion([p[0] - tip[0], p[1] - tip[1], p[2] - tip[2]]), p),
            Move::Arc { centre, deg } => {
                let a = deg.to_radians();
                let (dx, dy) = (tip[0] - centre[0], tip[1] - centre[1]);
                let p = [centre[0] + dx * a.cos() - dy * a.sin(), centre[1] + dx * a.sin() + dy * a.cos(), tip[2]];
                (turn_motion([centre[0], centre[1], 0.0], [0.0, 0.0, 1.0], deg), p)
            }
        };
        let swept = kept(with_budget(|cx| scx_make::sweep_solid(&tool(tip)?, &motion, cx).map_err(|e| Refusal(format!("move {k} ({m:?}): {e}"))))?);
        stock = kept(with_budget(|cx| scx_boolean::boolean(&stock, &swept, BooleanOp::Subtract, cx)).map_err(|e| Refusal(format!("cut of move {k}: {e}")))?);
        tip = next;
    }
    Ok(stock)
}

/// The upright cutter turned from its section (radius, height above the tip) about the vertical
/// line through `tip`.
pub fn turned_tool(section: &Region, tip: [f64; 3]) -> R<Brep> {
    revolve(section, &frame(tip, [0.0, -1.0, 0.0], [1.0, 0.0, 0.0])?, None)
}

/// What the cutter `tool(tip, axis)` (made with its tip at `tip`, its axis along `axis`) takes
/// from `stock` as it is carried rigidly through `motions` from the pose (`tip`, `axis`): each
/// motion swept by scx's sweep of a solid from the cutter made at the pose the last one left it
/// in, and cut from the stock in turn.
pub fn machined_posed(stock: &Brep, tool: &dyn Fn([f64; 3], [f64; 3]) -> R<Brep>, tip: [f64; 3], axis: [f64; 3], motions: &[Motion]) -> R<Brep> {
    let (mut stock, mut tip, mut axis) = (stock.clone(), p3(tip), v3(axis));
    for (k, m) in motions.iter().enumerate() {
        let swept = kept(with_budget(|cx| scx_make::sweep_solid(&tool(pt(tip), [axis.x, axis.y, axis.z])?, m, cx).map_err(|e| Refusal(format!("motion {k} ({m:?}): {e}"))))?);
        stock = kept(with_budget(|cx| scx_boolean::boolean(&stock, &swept, BooleanOp::Subtract, cx)).map_err(|e| Refusal(format!("cut of motion {k}: {e}")))?);
        let a = end_of(m)?;
        (tip, axis) = (a.apply(tip), a.apply_vec(axis));
    }
    Ok(stock)
}

/// The cutter turned from its section (radius, height above the tip) about its axis, the line
/// through `tip` along `axis`.
pub fn tool_along(section: &Region, tip: [f64; 3], axis: [f64; 3]) -> R<Brep> {
    let x = if axis[0].abs() < 0.9 * (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt() { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let z = cross(x, axis);
    let x = cross(axis, z);
    revolve(section, &about(tip, axis, x)?, None)
}

/// The map that carries a body from a steady motion's start to its end.
pub fn end_of(m: &Motion) -> R<Affine> {
    Ok(match *m {
        Motion::Translate(v) => Affine::translation(v),
        Motion::Turn { origin, axis, angle } => Affine::rotation(origin, axis, angle)?,
        _ => return refuse("a motion with no end map here"),
    })
}
