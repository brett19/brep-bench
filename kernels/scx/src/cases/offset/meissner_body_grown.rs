use crate::kit::*;
use crate::kit_fillet::polyhedron;
use crate::kit_misc::revolve_about;
use crate::kit_offset::grow_round;

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn scaled(a: [f64; 3], k: f64) -> [f64; 3] {
    a.map(|c| c * k)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The unit direction from the line through `x` along the unit `e` toward `p`, square to it.
fn away(x: [f64; 3], e: [f64; 3], p: [f64; 3]) -> [f64; 3] {
    let d = sub(p, x);
    let q = sub(d, scaled(e, dot(d, e)));
    scaled(q, 1.0 / dot(q, q).sqrt())
}

/// The edge `x y` of the Reuleaux tetrahedron rounded by its lemon: within the wedge about the
/// line `x y` opposite the edge `z w`, only what lies in the lemon is kept.
fn rounded_edge(body: &Brep, x: [f64; 3], y: [f64; 3], z: [f64; 3], w: [f64; 3]) -> R<Brep> {
    let s = 10.0;
    let h = 5.0 * 3f64.sqrt();
    let e = scaled(sub(y, x), 1.0 / s);
    let (dz, dw) = (away(x, e, z), away(x, e, w));
    // the lemon: the segment XY and the arc of radius 10 through X and Y about the point h
    // across the line from it, turned about XY; drawn in (radius along -dz-dw, height along e)
    let out = away(x, e, sub(x, add(dz, dw)));
    let section = vec![
        Segment::arc(p2(-h, s / 2.0), p2(0.0, 0.0), p2(0.0, s), scx_planar::Sense::Forward),
        Segment::line(p2(0.0, s), p2(0.0, 0.0)),
    ];
    let lemon = revolve_about(&region(section, vec![])?, x, e, out, None)?;
    // the wedge: between the half planes from XY away from Z and away from W, a prism along XY
    let (mut d1, mut d2) = (scaled(dz, -30.0), scaled(dw, -30.0));
    if dot(e, cross(d1, d2)) < 0.0 {
        std::mem::swap(&mut d1, &mut d2);
    }
    let (a0, a1) = (sub(x, scaled(e, 20.0)), add(y, scaled(e, 20.0)));
    let corners = [a0, add(a0, d1), add(a0, d2), a1, add(a1, d1), add(a1, d2)];
    let rings = [vec![0, 2, 1], vec![3, 4, 5], vec![0, 1, 4, 3], vec![1, 2, 5, 4], vec![2, 0, 3, 5]];
    let wedge = polyhedron(&corners, &rings)?;
    cut(body, &cut(&wedge, &lemon)?)
}

/// The Meissner body: the Reuleaux tetrahedron of side 10 with the three edges at A rounded by
/// lemons, grown by 1.
pub fn build() -> R<Brep> {
    let h = 5.0 * 3f64.sqrt();
    let (a, b, c, d) = ([0.0; 3], [10.0, 0.0, 0.0], [5.0, h, 0.0], [5.0, h / 3.0, 10.0 * (2.0f64 / 3.0).sqrt()]);
    let rt = common(&common(&common(&ball(a, 10.0)?, &ball(b, 10.0)?)?, &ball(c, 10.0)?)?, &ball(d, 10.0)?)?;
    let m = rounded_edge(&rt, a, b, c, d)?;
    let m = rounded_edge(&m, a, c, b, d)?;
    let m = rounded_edge(&m, a, d, b, c)?;
    grow_round(&m, 1.0)
}
