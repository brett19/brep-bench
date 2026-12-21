//! What the swept cases share: placing a tool by a rigid motion, and scx's whole-body sweep
//! (`scx_make::sweep_solid`) of it by a slide, a turn, a screw, a composed motion or a path of
//! pieces. Each helper is one call into the kernel, its error kept as the refusal.
#![allow(dead_code)]

use crate::kit::*;
pub use scx_make::{Motion, Steady};
pub use scx_num::math::Affine;
pub use scx_planar::Sense;

pub type Pt = [f64; 3];

pub const UP: Pt = [0.0, 0.0, 1.0];
pub const EX: Pt = [1.0, 0.0, 0.0];
pub const EY: Pt = [0.0, 1.0, 0.0];

pub fn sind(d: f64) -> f64 {
    d.to_radians().sin()
}

pub fn cosd(d: f64) -> f64 {
    d.to_radians().cos()
}

pub fn nrm(v: Pt) -> Pt {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

pub fn cross(a: Pt, b: Pt) -> Pt {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `o + k d`.
pub fn along(o: Pt, k: f64, d: Pt) -> Pt {
    [o[0] + k * d[0], o[1] + k * d[1], o[2] + k * d[2]]
}

/// `body` moved by the affine map (rigid, in these cases).
pub fn moved(body: &Brep, a: &Affine) -> R<Brep> {
    let doc = doc();
    let mut d = body.edit();
    d.transform(a, &doc)?;
    Ok(d.finish(&doc)?.0)
}

/// `body`, drawn about the world's axes, carried so its z axis is along `z`, its x axis along
/// `x` and its origin at `o`.
pub fn place(body: &Brep, o: Pt, z: Pt, x: Pt) -> R<Brep> {
    let (z, x) = (nrm(z), nrm(x));
    let y = cross(z, x);
    moved(body, &Affine::from_axes(v3(x), v3(y), v3(z), p3(o)))
}

/// `body` turned by `degrees` about the line through `origin` along `axis`.
pub fn turned(body: &Brep, origin: Pt, axis: Pt, degrees: f64) -> R<Brep> {
    moved(body, &Affine::rotation(p3(origin), v3(axis), degrees.to_radians())?)
}

/// A turn by `degrees` about the line through `origin` along `axis`.
pub fn turn(origin: Pt, axis: Pt, degrees: f64) -> Motion {
    Motion::Turn { origin: p3(origin), axis: v3(axis), angle: degrees.to_radians() }
}

/// A slide by `v`.
pub fn slide(v: Pt) -> Motion {
    Motion::Translate(v3(v))
}

/// A screw by `degrees` about the line through `origin` along `axis`, rising `pitch` per turn.
pub fn screw(origin: Pt, axis: Pt, degrees: f64, pitch: f64) -> Motion {
    Motion::Screw { origin: p3(origin), axis: v3(axis), angle: degrees.to_radians(), pitch }
}

pub fn s_turn(origin: Pt, axis: Pt, degrees: f64) -> Steady {
    Steady::Turn { origin: p3(origin), axis: v3(axis), angle: degrees.to_radians() }
}

pub fn s_slide(v: Pt) -> Steady {
    Steady::Slide(v3(v))
}

/// The two steady motions run together.
pub fn composed(first: Steady, then: Steady) -> Motion {
    Motion::Composed { first, then }
}

/// Runs `f` with an operation context on the standard document, its work budget large enough
/// for a sweep's union.
pub fn with_big_cx<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let doc = doc();
    let mut scratch = Scratch::new();
    let settings = Settings::new().with_budget(1_000_000_000);
    let stop = Stop::new();
    let mut cx = Cx::new(&doc, &settings, &mut scratch, &stop, &NoTrace);
    f(&mut cx)
}

/// The solid `body` fills as it moves by `motion` (`scx_make::sweep_solid`).
pub fn swept(body: &Brep, motion: Motion) -> R<Brep> {
    Ok(kept(with_big_cx(|cx| scx_make::sweep_solid(body, &motion, cx))?))
}

/// The solid `body` fills as it runs the pieces one after another (`scx_make::sweep_solid_pieces`).
pub fn swept_pieces(body: &Brep, pieces: &[Motion]) -> R<Brep> {
    Ok(kept(with_big_cx(|cx| scx_make::sweep_solid_pieces(body, pieces, cx))?))
}

/// `target` less `tool`, with the large budget.
pub fn cut_big(target: &Brep, tool: &Brep) -> R<Brep> {
    Ok(kept(with_big_cx(|cx| scx_boolean::boolean(target, tool, BooleanOp::Subtract, cx))?))
}

// ---- profiles in (radius, height), turned about the world's z axis ----

pub fn ln(a: [f64; 2], b: [f64; 2]) -> Segment {
    Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
}

/// The arc about `c` from `a` to `b`, counter-clockwise when `ccw`.
pub fn arc(c: [f64; 2], a: [f64; 2], b: [f64; 2], ccw: bool) -> Segment {
    let s = if ccw { Sense::Forward } else { Sense::Reversed };
    Segment::arc(p2(c[0], c[1]), p2(a[0], a[1]), p2(b[0], b[1]), s)
}

/// The closed profile (in radius `x`, height `z`) turned a whole turn about the world's z axis.
pub fn turned_profile(segs: Vec<Segment>) -> R<Brep> {
    revolve_z(&region(segs, vec![])?, 360.0)
}

/// The ring sector of the "ring sector" cases: radius 8 to 12, |z| <= `zh`, from 0 to `d`
/// degrees about z.
pub fn ring_sector(zh: f64, d: f64) -> R<Brep> {
    revolve_z(&rect(8.0, -zh, 12.0, zh)?, d)
}

/// The rod of the rod cases: radius 5 about z from 0 to 20.
pub fn rod() -> R<Brep> {
    zcyl(0.0, 0.0, 5.0, 0.0, 20.0)
}

/// `tool` swept by a turn about the z axis from `from` to `to` degrees: it is first turned to
/// `from`, then swept through `to - from`.
pub fn z_turn_swept(tool: &Brep, from: f64, to: f64) -> R<Brep> {
    let start = if from != 0.0 { turned(tool, [0.0; 3], UP, from)? } else { tool.clone() };
    swept(&start, turn([0.0; 3], UP, to - from))
}

/// `body` carried by the screw about the line through `origin` along `axis` (rising `pitch` per
/// turn) from a turn of `from` to one of `to` degrees: first moved to its place at `from`
/// (turned and raised), then swept through `to - from`.
pub fn screw_swept(body: &Brep, origin: Pt, axis: Pt, from: f64, to: f64, pitch: f64) -> R<Brep> {
    let start = if from != 0.0 {
        let turned = turned(body, origin, axis, from)?;
        let rise = pitch * from / 360.0;
        moved(&turned, &Affine::translation(v3(along([0.0; 3], rise, nrm(axis)))))?
    } else {
        body.clone()
    };
    swept(&start, screw(origin, axis, to - from, pitch))
}

/// The frame of the tilted cases: u = (2, -2, 1)/3, v = (2, 1, -2)/3, w = (1, 2, 2)/3; the
/// point a case puts at (x, y, z) is at x u + y v + z w.
pub const TU: Pt = [2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0];
pub const TV: Pt = [2.0 / 3.0, 1.0 / 3.0, -2.0 / 3.0];
pub const TW: Pt = [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];

/// `body`, drawn on the world's axes, carried to the tilted frame (u, v, w).
pub fn tilted(body: &Brep) -> R<Brep> {
    place(body, [0.0; 3], TW, TU)
}

/// A turn about a line fixed in the world, at `rate` degrees per degree of the roll.
#[derive(Clone, Copy)]
pub struct Spin {
    pub origin: Pt,
    pub axis: Pt,
    pub rate: f64,
}

/// The solid `body` fills as, at roll `t` from `t0` to `t1` degrees, it is turned by
/// `a.rate t` about `a`'s line and then by `b.rate t` about `b`'s (both fixed in the world),
/// as one `Motion::Composed`. The body is first carried to its place at `t0`; from there the
/// motion is the turn about `a`'s line as `b`'s start turn carries it, then the turn about `b`'s.
pub fn composed_turns(body: &Brep, a: Spin, b: Spin, t0: f64, t1: f64) -> R<Brep> {
    let start = turned(&turned(body, a.origin, a.axis, a.rate * t0)?, b.origin, b.axis, b.rate * t0)?;
    let carry = Affine::rotation(p3(b.origin), v3(b.axis), (b.rate * t0).to_radians())?;
    let (o, d) = (carry.apply(p3(a.origin)), carry.apply_vec(v3(a.axis)));
    let run = t1 - t0;
    let first = Steady::Turn { origin: o, axis: d, angle: (a.rate * run).to_radians() };
    swept(&start, composed(first, s_turn(b.origin, b.axis, b.rate * run)))
}

/// The ring torus about `c` with its axis along z, radii `major` and `minor`, tumbled about
/// the vertical line A through (2, 0, 0) at `rate_a` and the line B through
/// (0, h cos l, h sin l) along (cos al, sin al cos l, sin al sin l) at `rate_b`, the roll
/// from `t0` to `t1` degrees (the tumbling-torus cases).
#[allow(clippy::too_many_arguments)]
pub fn tumbling_torus(c: Pt, minor: f64, rate_a: f64, l: f64, al: f64, h: f64, rate_b: f64, t0: f64, t1: f64) -> R<Brep> {
    let ring = torus(c, UP, 1.0, minor)?;
    let a = Spin { origin: [2.0, 0.0, 0.0], axis: UP, rate: rate_a };
    let b = Spin {
        origin: [0.0, h * cosd(l), h * sind(l)],
        axis: [cosd(al), sind(al) * cosd(l), sind(al) * sind(l)],
        rate: rate_b,
    };
    composed_turns(&ring, a, b, t0, t1)
}
