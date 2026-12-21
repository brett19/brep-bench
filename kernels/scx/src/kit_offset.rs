//! Helpers the offset and thicken cases share: profiles drawn in (x, y) or (rho, z), the
//! offset of every face of a solid, sheets made of faces on surfaces and stitched, and the
//! thicken of a sheet. Each is one or a few calls into scx.
#![allow(dead_code)]

use crate::kit::*;
pub use scx_offset::{Join, Thicken};
use scx_num::frame::Sense;

pub type P2 = [f64; 2];

// ---- profiles ----

pub fn ln(a: P2, b: P2) -> Segment {
    Segment::line(p2(a[0], a[1]), p2(b[0], b[1]))
}

/// The arc about `c` from `s` to `e`, counter-clockwise when `ccw`.
pub fn arc(c: P2, s: P2, e: P2, ccw: bool) -> Segment {
    let sense = if ccw { Sense::Forward } else { Sense::Reversed };
    Segment::arc(p2(c[0], c[1]), p2(s[0], s[1]), p2(e[0], e[1]), sense)
}

/// The counter-clockwise quarter of the axis-aligned ellipse about `c` with semi-axes `a`
/// (along x) and `b` (along y), from `s` to `e`.
pub fn quarter(c: P2, a: f64, b: f64, s: P2, e: P2) -> Segment {
    let (major, ratio) = if a >= b {
        (scx_num::vector2d::Vec2::new(a, 0.0), b / a)
    } else {
        (scx_num::vector2d::Vec2::new(0.0, b), a / b)
    };
    Segment::ellipse(p2(c[0], c[1]), major, ratio, [p2(s[0], s[1]), p2(e[0], e[1])], Sense::Forward)
}

/// The whole ellipse about `c`, as four quarters.
pub fn ellipse(c: P2, a: f64, b: f64) -> Vec<Segment> {
    let at = |x: f64, y: f64| [c[0] + x, c[1] + y];
    vec![
        quarter(c, a, b, at(a, 0.0), at(0.0, b)),
        quarter(c, a, b, at(0.0, b), at(-a, 0.0)),
        quarter(c, a, b, at(-a, 0.0), at(0.0, -b)),
        quarter(c, a, b, at(0.0, -b), at(a, 0.0)),
    ]
}

/// The polygon through `corners`, each corner rounded by an arc of its radius (0: sharp),
/// tangent to the two sides.
pub fn rounded(corners: &[(P2, f64)]) -> Vec<Segment> {
    let n = corners.len();
    let unit = |a: P2, b: P2| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        [dx / l, dy / l]
    };
    let mut cut: Vec<(P2, P2, Option<Segment>)> = Vec::new();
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
            out.push(a.clone());
        }
        let next = cut[(i + 1) % n].0;
        if (t2[0] - next[0]).hypot(t2[1] - next[1]) > 1e-12 {
            out.push(ln(*t2, next));
        }
    }
    out
}

/// The closed section in (rho, z) turned a whole turn about the z axis.
pub fn rev(section: Vec<Segment>) -> R<Brep> {
    revolve_z(&region(section, vec![])?, 360.0)
}

/// The outline in the xy plane extruded from z = 0 up `h`.
pub fn prism(outline: Vec<Segment>, h: f64) -> R<Brep> {
    extrude(&region(outline, vec![])?, &at([0.0; 3]), 0.0, h)
}

// ---- offset ----

/// The operation context with a large budget: offsets are long computations.
pub fn with_big_cx<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let doc = doc();
    let mut scratch = Scratch::new();
    let settings = Settings::new().with_budget(1_000_000_000);
    let stop = Stop::new();
    let mut cx = Cx::new(&doc, &settings, &mut scratch, &stop, &NoTrace);
    f(&mut cx)
}

/// Every face of `body` moved `d` away from the material (negative: into it), joined by `join`.
pub fn offset_all(body: &Brep, d: f64, join: Join) -> R<Brep> {
    let asks: Vec<_> = body.faces().map(|f| (f.id(), mm(d))).collect();
    Ok(kept(with_big_cx(|cx| scx_offset::offset_faces(body, &asks, join, cx))?))
}

/// The grown solid with rounded edges (every point within `d`), or the shrunk one (`d` < 0).
pub fn grow_round(body: &Brep, d: f64) -> R<Brep> {
    offset_all(body, d, Join::Round)
}

/// Every face moved `d`, the moved faces extended until they meet.
pub fn grow_sharp(body: &Brep, d: f64) -> R<Brep> {
    offset_all(body, d, Join::Extend)
}

// ---- sheets and thicken ----

/// The frame at `o` with z axis `z` and x axis `x`.
pub fn fr(o: [f64; 3], z: [f64; 3], x: [f64; 3]) -> R<Frame> {
    frame(o, z, x)
}

/// The flat sheet of the region drawn in the frame's xy plane.
pub fn plane_sheet(f: &Frame, outer: Vec<Segment>, holes: Vec<Vec<Segment>>) -> R<Brep> {
    Ok(kept(made(|cx| Ok(scx_make::sheet(&[region(outer, holes)?], f, cx)?))?))
}

/// The rectangle `[0, w] x [0, h]` in the frame's xy plane, as a sheet.
pub fn rect_sheet(f: &Frame, w: f64, h: f64) -> R<Brep> {
    plane_sheet(f, polygon(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]), vec![])
}

/// The face of `s` over the box `[u0, u1] x [v0, v1]` of its parameters, as a sheet.
pub fn face_sheet(s: scx_surface::Surface, u0: f64, v0: f64, u1: f64, v1: f64) -> R<Brep> {
    let b = scx_num::extent2d::Extent2d::from_bounds(u0, v0, u1, v1)
        .ok_or_else(|| Refusal("empty parameter box".into()))?;
    Ok(kept(with_cx(|cx| scx_make::face(&s, &scx_make::Bound::Box(b), cx))?))
}

/// The sheets stitched into one along their shared edges.
pub fn stitched(parts: &[Brep]) -> R<Brep> {
    let refs: Vec<&Brep> = parts.iter().collect();
    Ok(kept(with_big_cx(|cx| scx_stitch::stitch(&refs, scx_stitch::Want::Sheets, cx))?.done))
}

/// The sheet thickened `how`, sharp edges joined by `join`.
pub fn thick(sheet: &Brep, how: Thicken, join: Join) -> R<Brep> {
    Ok(kept(with_big_cx(|cx| scx_offset::thicken(sheet, how, join, cx))?))
}

/// `t` thick on the side of the sheet where `p` is.
pub fn toward(p: [f64; 3], t: f64) -> Thicken {
    Thicken::Toward { point: p3(p), thickness: mm(t) }
}

pub fn cylinder_surface(f: Frame, r: f64) -> R<scx_surface::Surface> {
    Ok(scx_surface::Surface::Cylinder(scx_surface::Cylinder::new(f, mm(r), Sense::Forward)?))
}

pub fn sphere_surface(r: f64) -> R<scx_surface::Surface> {
    Ok(scx_surface::Surface::Sphere(scx_surface::Sphere::new(at([0.0; 3]), mm(r), Sense::Forward)?))
}

pub fn torus_surface(f: Frame, major: f64, minor: f64) -> R<scx_surface::Surface> {
    Ok(scx_surface::Surface::Torus(scx_surface::Torus::new(f, mm(major), mm(minor), Sense::Forward)?))
}

// ---- bases several offset cases share ----

/// The cylinder of radius 3 about z from z = -10 up to the plane z = x tan(`deg`): the
/// cylinder's common part with a prism whose top is that plane.
pub fn slant_cylinder(deg: f64) -> R<Brep> {
    let t = deg.to_radians().tan();
    // a section in (x, z) drawn in the plane y = -4 (its frame's y is the world's -z), 8 deep
    let cutter = region(
        polygon(&[[-4.0, 11.0], [4.0, 11.0], [4.0, -4.0 * t], [-4.0, 4.0 * t]]),
        vec![],
    )?;
    let wedge = extrude(&cutter, &fr([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?, 0.0, 8.0)?;
    common(&zcyl(0.0, 0.0, 3.0, -10.0, 10.0)?, &wedge)
}

/// The plate from (-half, -half, 0) to (half, half, h) drilled through along z by radius `r`.
pub fn drilled(r: f64, half: f64, h: f64) -> R<Brep> {
    cut(&boxed([-half, -half, 0.0], [half, half, h])?, &zcyl(0.0, 0.0, r, -1.0, h + 1.0)?)
}

/// The cone (base radius 6 at z = 0, apex at z = 12) with its tip a ball of radius 1 tangent
/// to the side, as one section turned about z.
pub fn ball_tipped_cone() -> R<Brep> {
    let s5 = 5.0_f64.sqrt();
    let tangent = [2.0 / s5, 12.0 - 4.0 / s5];
    let top = [0.0, 13.0 - s5];
    rev(vec![
        ln([0.0, 0.0], [6.0, 0.0]),
        ln([6.0, 0.0], tangent),
        arc([0.0, 12.0 - s5], tangent, top, true),
        ln(top, [0.0, 0.0]),
    ])
}

/// The cylinder r 5 (z 0..6) joined with the frustum to r 2 at z 10, the convex edge
/// between them (the circle of radius 5 at z = 6) rounded to 1.
pub fn turned_post() -> R<Brep> {
    let post = union(&zcyl(0.0, 0.0, 5.0, 0.0, 6.0)?, &cone([0.0, 0.0, 6.0], [0.0, 0.0, 1.0], 5.0, 2.0, 4.0)?)?;
    let edge = edges_mid(&post, |p| near(p[2], 6.0) && near(p[0].hypot(p[1]), 5.0));
    fillet(&post, edge, 1.0)
}

/// The cylinder r 6 (z 0..10), both circular edges rounded to 2.
pub fn puck() -> R<Brep> {
    let c = zcyl(0.0, 0.0, 6.0, 0.0, 10.0)?;
    fillet(&c, all_edges_curved(&c), 2.0)
}

/// The frustum r 6 at z 0 to r 3 at z 6, its top rim rounded to 1.5 and, when `both`, its
/// bottom rim too.
pub fn rounded_frustum(both: bool) -> R<Brep> {
    let f = cone([0.0; 3], [0.0, 0.0, 1.0], 6.0, 3.0, 6.0)?;
    let edges = edges_mid(&f, |p| near(p[2], 6.0) || (both && near(p[2], 0.0)));
    fillet(&f, edges, 1.5)
}

/// Every edge of `body` that is not a seam line (a cylinder's or cone's circles).
pub fn all_edges_curved(body: &Brep) -> Vec<EdgeId> {
    edges_where(body, |a, b| near(a[0], b[0]) && near(a[1], b[1]) && near(a[2], b[2]))
}

pub fn l_outline() -> Vec<Segment> {
    polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 15.0], [0.0, 15.0]])
}

pub fn plus_outline() -> Vec<Segment> {
    polygon(&[
        [3.0, 0.0], [6.0, 0.0], [6.0, 3.0], [9.0, 3.0], [9.0, 6.0], [6.0, 6.0],
        [6.0, 9.0], [3.0, 9.0], [3.0, 6.0], [0.0, 6.0], [0.0, 3.0], [3.0, 3.0],
    ])
}

/// The rectangle from (-hx, -hy) to (hx, hy), its corners rounded to `r`.
pub fn rounded_rect(hx: f64, hy: f64, r: f64) -> Vec<Segment> {
    rounded(&[([-hx, -hy], r), ([hx, -hy], r), ([hx, hy], r), ([-hx, hy], r)])
}

/// The right half of the oblate spheroid's section in (rho, z): two quarter ellipses and the axis.
pub fn spheroid_section(a: f64, c: f64) -> Vec<Segment> {
    vec![
        quarter([0.0, 0.0], a, c, [0.0, -c], [a, 0.0]),
        quarter([0.0, 0.0], a, c, [a, 0.0], [0.0, c]),
        ln([0.0, c], [0.0, -c]),
    ]
}

/// The cube from (-10, -10, -10) to (10, 10, 10) with the oblate spheroid (6, 6, 3) taken out
/// of its middle as a closed cavity.
pub fn cube_with_cavity() -> R<Brep> {
    let cavity = region(spheroid_section(6.0, 3.0), vec![])?;
    Ok(kept(with_cx(|cx| scx_make::block_with_cavity(&at([-10.0; 3]), [mm(20.0); 3], &cavity, &xz(), cx))?))
}

/// The plate (radius 8, z -2..0) joined with `boss`, the concave circle where the boss meets
/// the plate's top (the edge in z = 0 at radius `rim`) filleted to `f`.
pub fn filleted_on_plate(boss: &Brep, rim: f64, f: f64) -> R<Brep> {
    let joined = union(&zcyl(0.0, 0.0, 8.0, -2.0, 0.0)?, boss)?;
    let edge = edges_mid(&joined, |p| near(p[2], 0.0) && near(p[0].hypot(p[1]), rim));
    fillet(&joined, edge, f)
}

/// The plate with the ball of radius 3 about (0, 0, 1), its concave edge filleted to `f`.
pub fn ball_on_plate(f: f64) -> R<Brep> {
    filleted_on_plate(&ball([0.0, 0.0, 1.0], 3.0)?, 8.0_f64.sqrt(), f)
}

/// The plate with the frustum boss (radius 4 at z = 0 to 1 at z = 6), its concave edge
/// filleted to `f`.
pub fn cone_boss(f: f64) -> R<Brep> {
    filleted_on_plate(&cone([0.0; 3], [0.0, 0.0, 1.0], 4.0, 1.0, 6.0)?, 4.0, f)
}

/// The standard biquadratic NURBS ball of radius `r` about the origin (9 x 5 net, poles at
/// the meridian's ends), made a solid by scx_make::nurbs_solid.
pub fn nurbs_ball(r: f64) -> R<Brep> {
    use scx_nurbs::KnotVector;
    use scx_nurbs_surface::{Net, NurbsSurface};
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let circle = [
        ([1.0, 0.0], 1.0), ([1.0, 1.0], h), ([0.0, 1.0], 1.0), ([-1.0, 1.0], h), ([-1.0, 0.0], 1.0),
        ([-1.0, -1.0], h), ([0.0, -1.0], 1.0), ([1.0, -1.0], h), ([1.0, 0.0], 1.0),
    ];
    let meridian = [([0.0, -1.0], 1.0), ([1.0, -1.0], h), ([1.0, 0.0], 1.0), ([1.0, 1.0], h), ([0.0, 1.0], 1.0)];
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (c, w) in circle {
        for (m, v) in meridian {
            points.push([r * m[0] * c[0], r * m[0] * c[1], r * m[1]]);
            weights.push(w * v);
        }
    }
    let u = KnotVector::new(2, vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0])?;
    let v = KnotVector::new(2, vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0])?;
    let s = NurbsSurface::new(u, v, Net::new(9, 5, points)?, Some(Net::new(9, 5, weights)?))?;
    Ok(kept(with_cx(|cx| scx_make::nurbs_solid(s, cx))?))
}

// ---- sheets several thicken cases share ----

/// The floor (0..10 by 0..8 in z = 0) and the wall (y 0..8, z 0..10 in x = 0), stitched
/// along the crease on the y axis.
pub fn angle_sheet() -> R<Brep> {
    let floor = rect_sheet(&at([0.0; 3]), 10.0, 8.0)?;
    let wall = rect_sheet(&fr([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?, 8.0, 10.0)?;
    stitched(&[floor, wall])
}

/// The cup sheet: the floor disc of radius `a`, the quarter torus of tube `r` about the circle
/// of radius `a` at z = `r`, and the wall of radius `a + r` up to z = `top`, stitched.
pub fn cup_sheet(a: f64, r: f64, top: f64) -> R<Brep> {
    let floor = plane_sheet(&at([0.0; 3]), circle(0.0, 0.0, a), vec![])?;
    // the torus's v runs as a fraction of the tube's turn from the outer equator; the lower
    // inner quarter is the last
    let bend = face_sheet(torus_surface(at([0.0, 0.0, r]), a, r)?, 0.0, 0.75, 1.0, 1.0)?;
    // the cylinder's u is arc length round it
    let wall = face_sheet(cylinder_surface(at([0.0, 0.0, r]), a + r)?, 0.0, 0.0, TAU * (a + r), top - r)?;
    stitched(&[floor, bend, wall])
}

/// The upper half of the sphere of radius 5 about the origin (its v from 1/2 to 1, a fraction
/// of the meridian from the south pole), as a sheet.
pub fn hemisphere_sheet() -> R<Brep> {
    face_sheet(sphere_surface(5.0)?, 0.0, 0.5, 1.0, 1.0)
}

/// The open tray: the floor and four walls of the cube from the origin to (10, 10, 10).
pub fn open_box_sheet() -> R<Brep> {
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    stitched(&[
        rect_sheet(&fr([0.0; 3], z, x)?, 10.0, 10.0)?,
        rect_sheet(&fr([0.0; 3], x, y)?, 10.0, 10.0)?,
        rect_sheet(&fr([10.0, 0.0, 0.0], x, y)?, 10.0, 10.0)?,
        rect_sheet(&fr([0.0; 3], y, z)?, 10.0, 10.0)?,
        rect_sheet(&fr([0.0, 10.0, 0.0], y, z)?, 10.0, 10.0)?,
    ])
}

/// The half cylinder of radius 5 about z where y >= 0, z 0..10 (u is arc length from +x).
pub fn half_pipe_sheet() -> R<Brep> {
    face_sheet(cylinder_surface(at([0.0; 3]), 5.0)?, 0.0, 0.0, 5.0 * PI, 10.0)
}

/// The bent flange: the floor x -10..0 in z = 0, the quarter cylinder of radius 2 about the
/// line (0, ., 2) to (2, ., 2), and the wall x = 2 up to z = 12, all y 0..8, stitched.
pub fn bent_sheet() -> R<Brep> {
    let floor = rect_sheet(&at([-10.0, 0.0, 0.0]), 10.0, 8.0)?;
    // the frame's y is the world's -z, so u = 0 is at (2, ., 2) and the quarter (pi along the
    // arc) ends at (0, ., 0)
    let bend = face_sheet(
        cylinder_surface(fr([0.0, 0.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?, 2.0)?,
        0.0, 0.0, PI, 8.0,
    )?;
    let wall = rect_sheet(&fr([2.0, 0.0, 2.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?, 8.0, 10.0)?;
    stitched(&[floor, bend, wall])
}

/// A point at distance `rho` from the z axis at 135 degrees round it (off every seam), at `z`.
pub fn rz(rho: f64, z: f64) -> [f64; 3] {
    let a = 135.0_f64.to_radians();
    [rho * a.cos(), rho * a.sin(), z]
}
