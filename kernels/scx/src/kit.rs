//! What the case files share: the document every body is finished under, the operation context,
//! and short forms of scx's constructors and operations, each a single call into the kernel with
//! its error kept as the refusal (in the kernel's own words).
//!
//! Nothing here computes a case's answer: each helper builds a body with scx, or finds one of its
//! entities by where it lies.
#![allow(dead_code)]

pub use scx_boolean::BooleanOp;
pub use scx_brep::op::{Cx, NoTrace, Scratch, Settings};
pub use scx_brep::{Brep, Document, EdgeId, FaceId};
pub use scx_num::budget::{Budget, Stop};
pub use scx_num::frame::Frame;
pub use scx_num::units::Length;
pub use scx_num::vector2d::Point2;
pub use scx_num::vector3d::{Point3, Vec3};
pub use scx_planar::{Region, Segment};
#[allow(unused_imports)]
pub use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Why a case was not built: a kernel error, in the kernel's own words, or a case that refuses
/// in its own because the kernel has no operation for what it describes.
#[derive(Debug)]
pub struct Refusal(pub String);

impl<E: std::fmt::Display> From<E> for Refusal {
    fn from(e: E) -> Self {
        Refusal(e.to_string())
    }
}

/// A case's result.
pub type R<T> = Result<T, Refusal>;

/// A refusal in the case's own words.
pub fn refuse<T>(why: &str) -> R<T> {
    Err(Refusal(why.to_owned()))
}

thread_local! {
    /// What the build's operations removed under the resolution and warned of
    /// (`WarningKind::FeatureRemoved`), each with the bounds its result records: read when the
    /// answer is empty, so that an empty answer the kernel warned of says so.
    static REMOVALS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A finished operation's result: its body, any removal warnings it gave kept for the reply.
pub trait Finished {
    fn body(self) -> Brep;
}

/// `body`, `warnings`' `FeatureRemoved` ones kept with the bounds it records (`Brep::removed`).
fn keep(warnings: &[scx_brep::op::Warning], body: Brep) -> Brep {
    let warned: Vec<String> = warnings
        .iter()
        .filter_map(|w| match w.kind {
            scx_brep::op::WarningKind::FeatureRemoved { how } => {
                Some(format!("FeatureRemoved {how:?} on {:?}", w.entity))
            }
            _ => None,
        })
        .collect();
    if !warned.is_empty() {
        let bounds: Vec<String> = body
            .removed()
            .iter()
            .map(|r| format!("{:?} area {:.3e} mm2, volume bound {:.3e} mm3", r.how, r.area, r.bound))
            .collect();
        let bounds =
            if bounds.is_empty() { "no record on the result".to_owned() } else { bounds.join(", ") };
        REMOVALS.with(|r| r.borrow_mut().push(format!("{}; removed: {bounds}", warned.join(", "))));
    }
    body
}

/// An operation's result: its report's warnings are kept.
impl<C> Finished for scx_brep::op::Done<C> {
    fn body(self) -> Brep {
        keep(&self.report.warnings, self.body)
    }
}

/// A swept solid's result: the warnings of the union of its pieces are kept.
impl Finished for scx_make::Swept {
    fn body(self) -> Brep {
        keep(&self.warnings, self.body)
    }
}

/// A maker's result: it has no report.
impl<F> Finished for scx_make::Made<F> {
    fn body(self) -> Brep {
        self.body
    }
}

/// The body of a finished operation, its removal warnings kept for the reply.
pub fn kept(done: impl Finished) -> Brep {
    done.body()
}

/// The removal warnings the build's operations gave, in order (`kept`).
pub fn removals() -> Vec<String> {
    REMOVALS.with(|r| r.borrow().clone())
}

/// The document every body is finished under: scx's standard one.
pub fn doc() -> Document {
    Document::default()
}

pub fn mm(v: f64) -> Length {
    Length::from_mm(v)
}

pub fn p3(p: [f64; 3]) -> Point3 {
    Point3::new(p[0], p[1], p[2])
}

pub fn v3(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}

pub fn p2(x: f64, y: f64) -> Point2 {
    Point2::new(x, y)
}

/// The frame at `o` whose z axis is `z`, its x axis `x` made square to it.
pub fn frame(o: [f64; 3], z: [f64; 3], x: [f64; 3]) -> R<Frame> {
    Frame::new(p3(o), v3(z), v3(x)).ok_or_else(|| Refusal("no frame of those axes".into()))
}

/// The frame at `o` whose z axis is `z`, its x axis any square to it.
pub fn axis(o: [f64; 3], z: [f64; 3]) -> R<Frame> {
    let x = if z[0].abs() < 0.9 * (z[0] * z[0] + z[1] * z[1] + z[2] * z[2]).sqrt() {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    frame(o, z, x)
}

/// The world's axes, moved to `o`.
pub fn at(o: [f64; 3]) -> Frame {
    Frame::new(p3(o), Vec3::Z, Vec3::X).expect("the world's axes")
}

/// Runs `f` with a fresh operation context on the standard document.
pub fn with_cx<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let doc = doc();
    let mut scratch = Scratch::new();
    let settings = Settings::new();
    let stop = Stop::new();
    let mut cx = Cx::new(&doc, &settings, &mut scratch, &stop, &NoTrace);
    f(&mut cx)
}

/// As `with_cx`, for a call whose arguments may themselves be refused.
pub fn made<T>(f: impl FnOnce(&mut Cx<'_>) -> R<T>) -> R<T> {
    with_cx(f)
}

// ---- primitives ----

/// The box from corner `lo` to corner `hi`, axis-aligned.
pub fn boxed(lo: [f64; 3], hi: [f64; 3]) -> R<Brep> {
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    Ok(kept(with_cx(|cx| scx_make::block(&at(lo), size.map(mm), cx))?))
}

/// The block of `size` in the frame's coordinates, `[0, sx] x [0, sy] x [0, sz]`.
pub fn block_in(f: &Frame, size: [f64; 3]) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::block(f, size.map(mm), cx))?))
}

/// The cylinder of radius `r` from `base` along `dir` for `h`.
pub fn cyl(base: [f64; 3], dir: [f64; 3], r: f64, h: f64) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::cylinder(&axis(base, dir)?, mm(r), mm(h), cx)?))?))
}

/// The cylinder of radius `r` about the line parallel to z through `(x, y)`, from `z0` to `z1`.
pub fn zcyl(x: f64, y: f64, r: f64, z0: f64, z1: f64) -> R<Brep> {
    cyl([x, y, z0], [0.0, 0.0, 1.0], r, z1 - z0)
}

/// The cylinder of radius `r` between the points `a` and `b` on its axis.
pub fn cyl_between(a: [f64; 3], b: [f64; 3], r: f64) -> R<Brep> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let h = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    cyl(a, d, r, h)
}

/// The ball of radius `r` about `c`.
pub fn ball(c: [f64; 3], r: f64) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::sphere(&at(c), mm(r), cx))?))
}

/// The cone (or frustum) from radius `r0` at `base` to `r1` at `h` along `dir`.
pub fn cone(base: [f64; 3], dir: [f64; 3], r0: f64, r1: f64, h: f64) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::cone(&axis(base, dir)?, [mm(r0), mm(r1)], mm(h), cx)?))?))
}

/// The torus about `c` with axis `dir`, radii `major` and `minor`.
pub fn torus(c: [f64; 3], dir: [f64; 3], major: f64, minor: f64) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::torus(&axis(c, dir)?, mm(major), mm(minor), cx)?))?))
}

// ---- profiles ----

/// The closed polygon through `pts`, as line segments.
pub fn polygon(pts: &[[f64; 2]]) -> Vec<Segment> {
    (0..pts.len())
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
        })
        .collect()
}

/// The circle about `(x, y)` of radius `r`, as one segment.
pub fn circle(x: f64, y: f64, r: f64) -> Vec<Segment> {
    vec![Segment::circle(p2(x, y), r, scx_planar::Sense::Forward)]
}

/// The region bounded by `outer`, less `holes`.
pub fn region(outer: Vec<Segment>, holes: Vec<Vec<Segment>>) -> R<Region> {
    Ok(Region::new(outer, holes, doc().resolution())?)
}

/// The region extruded along the frame's z from `z0` to `z1`.
pub fn extrude(region: &Region, f: &Frame, z0: f64, z1: f64) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_make::extrude(region, f, scx_make::Span::new(mm(z0), mm(z1)), cx))?))
}

/// The region (in the frame's xy plane) turned about the frame's z axis: whole, or from `from`
/// to `to` radians.
pub fn revolve(region: &Region, f: &Frame, turn: Option<(f64, f64)>) -> R<Brep> {
    let turn = match turn {
        None => scx_make::Turn::Full,
        Some((from, to)) => scx_make::Turn::Partial { from, to },
    };
    Ok(kept(with_cx(|cx| scx_make::revolve(region, f, turn, cx))?))
}

// ---- Booleans ----

pub fn boolean(a: &Brep, b: &Brep, op: BooleanOp) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_boolean::boolean(a, b, op, cx))?))
}

pub fn union(a: &Brep, b: &Brep) -> R<Brep> {
    boolean(a, b, BooleanOp::Union)
}

pub fn cut(a: &Brep, b: &Brep) -> R<Brep> {
    boolean(a, b, BooleanOp::Subtract)
}

pub fn common(a: &Brep, b: &Brep) -> R<Brep> {
    boolean(a, b, BooleanOp::Intersect)
}

/// `first` combined with each of `rest` by `op`, in one call.
pub fn boolean_all(first: &Brep, rest: &[Brep], op: BooleanOp) -> R<Brep> {
    let rest: Vec<&Brep> = rest.iter().collect();
    Ok(kept(with_cx(|cx| scx_boolean::boolean_all(first, &rest, op, cx))?))
}

// ---- blends ----

/// `body` with `edges` rounded at radius `r`.
pub fn fillet(body: &Brep, edges: Vec<EdgeId>, r: f64) -> R<Brep> {
    blend(body, &[round(edges, r)])
}

/// `body` with `edges` chamfered `d` back along both faces.
pub fn chamfer(body: &Brep, edges: Vec<EdgeId>, d: f64) -> R<Brep> {
    blend(
        body,
        &[scx_blend::BlendAsk {
            edges,
            size: scx_blend::Size::Chamfer(scx_blend::Chamfer::Equal(mm(d))),
            section: scx_surface::blend::Section::Chord,
        }],
    )
}

/// A round of radius `r` on `edges`.
pub fn round(edges: Vec<EdgeId>, r: f64) -> scx_blend::BlendAsk {
    scx_blend::BlendAsk {
        edges,
        size: scx_blend::Size::Radius(mm(r)),
        section: scx_surface::blend::Section::Circle,
    }
}

/// One `scx_blend::blend` call over every ask.
pub fn blend(body: &Brep, asks: &[scx_blend::BlendAsk]) -> R<Brep> {
    Ok(kept(with_cx(|cx| scx_blend::blend(body, asks, cx))?.done))
}

// ---- finding entities by where they lie ----

pub fn pt(p: Point3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

pub fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Every edge of `body`.
pub fn all_edges(body: &Brep) -> Vec<EdgeId> {
    body.edges().map(|e| e.id()).collect()
}

/// The edges of `body` whose ends satisfy `keep` (a closed edge's ends are the same point).
pub fn edges_where(body: &Brep, keep: impl Fn([f64; 3], [f64; 3]) -> bool) -> Vec<EdgeId> {
    body.edges()
        .filter(|e| keep(pt(e.start().point()), pt(e.end().point())))
        .map(|e| e.id())
        .collect()
}

/// The edges of `body` whose midpoints satisfy `keep`.
pub fn edges_mid(body: &Brep, keep: impl Fn([f64; 3]) -> bool) -> Vec<EdgeId> {
    body.edges().filter(|e| midpoint(*e).is_some_and(&keep)).map(|e| e.id()).collect()
}

/// The point halfway along an edge's curve interval; `None` for a collapsed edge.
pub fn midpoint(e: scx_brep::Edge<'_>) -> Option<[f64; 3]> {
    match &e.geometry().shape {
        scx_brep::EdgeShape::Curve { curve, interval } => {
            Some(pt(curve.point(0.5 * (interval.min() + interval.max()))))
        }
        _ => None,
    }
}

/// The face of `body` nearest `p`, within a micron.
pub fn face_at(body: &Brep, p: [f64; 3]) -> R<FaceId> {
    let picked = scx_bodyq::pick_at(
        body,
        &[p3(p)],
        scx_brep::EntityKind::Face,
        mm(1e-6),
        &mut Budget::unlimited(),
        &Stop::new(),
    )?;
    match picked.first().and_then(|v| v.first()).map(|p| p.entity) {
        Some(scx_brep::Entity::Face(f)) => Ok(f),
        _ => refuse("no face there"),
    }
}

/// The frame whose xy plane is the world's xz plane, its y axis the world's z: a section drawn
/// in (radius, height) there turns about the world's z axis (`scx_make::revolve` turns about the
/// frame's y axis).
pub fn xz() -> Frame {
    Frame::new(Point3::ORIGIN, -Vec3::Y, Vec3::X).expect("the xz frame")
}

/// A section in (x, z) turned about the world's z axis, through `degrees` (360 for a whole turn).
pub fn revolve_z(region: &Region, degrees: f64) -> R<Brep> {
    if degrees >= 360.0 {
        revolve(region, &xz(), None)
    } else {
        revolve(region, &xz(), Some((0.0, degrees.to_radians())))
    }
}

/// The rectangle from (x0, y0) to (x1, y1), as a region.
pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> R<Region> {
    region(polygon(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]), vec![])
}
