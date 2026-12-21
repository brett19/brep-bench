use crate::kit::*;
use crate::kit_misc::*;

type P = [f64; 3];

/// A bicubic Bezier patch from its 4 x 4 control points (row i, column j), as a sheet.
fn patch(p: &[[P; 4]; 4]) -> R<Brep> {
    let k = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let pts = p.iter().flat_map(|row| row.iter().copied()).collect();
    Ok(made(|cx| Ok(scx_make::nurbs_sheet(nurbs_surface([3, 3], k.clone(), k, 4, pts, None)?, None, cx)?))?.body)
}

/// The four patches of a ring on the profile (r_i, z_i): the first from +x to -y, the others
/// it turned 90, 180 and 270 degrees about z; `row1` replaces the first patch's row 1.
fn ring(profile: [[f64; 2]; 4], row1: Option<[P; 4]>) -> R<Vec<Brep>> {
    let mut first = profile.map(|[r, z]| [[r, 0.0, z], [r, -0.56 * r, z], [0.56 * r, -r, z], [0.0, -r, z]]);
    if let Some(row) = row1 {
        first[1] = row;
    }
    let turn = |p: P, k: usize| (0..k).fold(p, |p, _| [-p[1], p[0], p[2]]);
    (0..4).map(|k| patch(&first.map(|row| row.map(|p| turn(p, k))))).collect()
}

/// The patch mirrored in the plane y = 0.
fn mirrored(p: &[[P; 4]; 4]) -> [[P; 4]; 4] {
    p.map(|row| row.map(|q| [q[0], -q[1], q[2]]))
}

/// The flat sheet inside the closed loop of the cubic Beziers `curves` (each four control
/// points), all in the plane through `o` spanned by the unit vectors `x` and `y`.
fn flat_loop(curves: &[[P; 4]], o: P, x: P, y: P) -> R<Brep> {
    let uv = |p: P| {
        let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
        p2(d[0] * x[0] + d[1] * x[1] + d[2] * x[2], d[0] * y[0] + d[1] * y[1] + d[2] * y[2])
    };
    // each curve halved (scx's Bezier split), so that no piece turns a half turn
    let mut segs = Vec::new();
    for c in curves {
        let (a, b) = scx_nurbs::bezier::split(&c.map(|p| { let q = uv(p); [q.x, q.y] }), 0.5)?;
        for h in [a, b] {
            segs.push(Segment::cubic(p2(h[0][0], h[0][1]), p2(h[1][0], h[1][1]), p2(h[2][0], h[2][1]), p2(h[3][0], h[3][1])));
        }
    }
    // counter-clockwise in the plane's own coordinates (shoelace over the control polygons)
    let area: f64 = curves.iter().flat_map(|c| (0..3).map(move |i| (uv(c[i]), uv(c[i + 1])))).map(|(a, b)| a.x * b.y - b.x * a.y).sum();
    if area < 0.0 {
        segs = segs.iter().rev().map(|s| s.reversed()).collect();
    }
    let z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    flat(&region(segs, vec![])?, &frame(o, z, x)?)
}

/// A row of a patch, and the same row of its mirror image, as a closed loop.
fn row_loop(p: &[[P; 4]; 4], i: usize) -> [[P; 4]; 2] {
    let r = p[i];
    let m = mirrored(p)[i];
    [r, [m[3], m[2], m[1], m[0]]]
}

fn unit(a: P, b: P) -> P {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    d.map(|c| c / l)
}

/// The four solids, each its patches and flat faces stitched (scx's stitch), united.
pub fn build() -> R<Brep> {
    // the body: rim, upper and lower body, bottom, closed by the disk inside the rim's row 0
    let mut body = ring([[1.4, 2.4], [1.3375, 2.53125], [1.4375, 2.53125], [1.5, 2.4]], None)?;
    body.extend(ring([[1.5, 2.4], [1.75, 1.875], [2.0, 1.35], [2.0, 0.9]], None)?);
    body.extend(ring([[2.0, 0.9], [2.0, 0.45], [1.5, 0.225], [1.5, 0.15]], None)?);
    body.extend(ring([[1.5, 0.15], [1.5, 0.075], [1.425, 0.0], [0.0, 0.0]], None)?);
    let disk = |r: f64, z: f64| -> [[P; 4]; 4] {
        let turn = |p: P, k: usize| (0..k).fold(p, |p, _| [-p[1], p[0], p[2]]);
        let q = [[r, 0.0, z], [r, -0.56 * r, z], [0.56 * r, -r, z], [0.0, -r, z]];
        [0, 3, 2, 1].map(|k| q.map(|p| turn(p, k)))
    };
    body.push(flat_loop(&disk(1.4, 2.4), [0.0, 0.0, 2.4], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?);
    // the lid: knob and lid, closed by the disk inside the lid's row 3
    let mut lid = ring([[0.0, 3.15], [0.8, 3.15], [0.0, 2.85], [0.2, 2.7]], Some([[0.8, 0.0, 3.15], [0.8, -0.45, 3.15], [0.45, -0.8, 3.15], [0.0, -0.8, 3.15]]))?;
    lid.extend(ring([[0.2, 2.7], [0.4, 2.55], [1.3, 2.55], [1.3, 2.4]], None)?);
    lid.push(flat_loop(&disk(1.3, 2.4), [0.0, 0.0, 2.4], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?);
    // the spout and the handle: two patches each and their mirror images, closed at each end
    let spout_lower = [
        [[1.7, 0.0, 1.425], [1.7, -0.66, 1.425], [1.7, -0.66, 0.6], [1.7, 0.0, 0.6]],
        [[2.6, 0.0, 1.425], [2.6, -0.66, 1.425], [3.1, -0.66, 0.825], [3.1, 0.0, 0.825]],
        [[2.3, 0.0, 2.1], [2.3, -0.25, 2.1], [2.4, -0.25, 2.025], [2.4, 0.0, 2.025]],
        [[2.7, 0.0, 2.4], [2.7, -0.25, 2.4], [3.3, -0.25, 2.4], [3.3, 0.0, 2.4]],
    ];
    let spout_lip = [
        [[2.7, 0.0, 2.4], [2.7, -0.25, 2.4], [3.3, -0.25, 2.4], [3.3, 0.0, 2.4]],
        [[2.8, 0.0, 2.475], [2.8, -0.25, 2.475], [3.525, -0.25, 2.49375], [3.525, 0.0, 2.49375]],
        [[2.9, 0.0, 2.475], [2.9, -0.15, 2.475], [3.45, -0.15, 2.5125], [3.45, 0.0, 2.5125]],
        [[2.8, 0.0, 2.4], [2.8, -0.15, 2.4], [3.2, -0.15, 2.4], [3.2, 0.0, 2.4]],
    ];
    let handle_upper = [
        [[-1.6, 0.0, 2.025], [-1.6, -0.3, 2.025], [-1.5, -0.3, 2.25], [-1.5, 0.0, 2.25]],
        [[-2.3, 0.0, 2.025], [-2.3, -0.3, 2.025], [-2.5, -0.3, 2.25], [-2.5, 0.0, 2.25]],
        [[-2.7, 0.0, 2.025], [-2.7, -0.3, 2.025], [-3.0, -0.3, 2.25], [-3.0, 0.0, 2.25]],
        [[-2.7, 0.0, 1.8], [-2.7, -0.3, 1.8], [-3.0, -0.3, 1.8], [-3.0, 0.0, 1.8]],
    ];
    let handle_lower = [
        [[-2.7, 0.0, 1.8], [-2.7, -0.3, 1.8], [-3.0, -0.3, 1.8], [-3.0, 0.0, 1.8]],
        [[-2.7, 0.0, 1.575], [-2.7, -0.3, 1.575], [-3.0, -0.3, 1.35], [-3.0, 0.0, 1.35]],
        [[-2.5, 0.0, 1.125], [-2.5, -0.3, 1.125], [-2.65, -0.3, 0.9375], [-2.65, 0.0, 0.9375]],
        [[-2.0, 0.0, 0.9], [-2.0, -0.3, 0.9], [-1.9, -0.3, 0.6], [-1.9, 0.0, 0.6]],
    ];
    let pair = |a: &[[P; 4]; 4], b: &[[P; 4]; 4]| -> R<Vec<Brep>> { Ok(vec![patch(a)?, patch(&mirrored(a))?, patch(b)?, patch(&mirrored(b))?]) };
    let ey = [0.0, 1.0, 0.0];
    let mut spout = pair(&spout_lower, &spout_lip)?;
    spout.push(flat_loop(&row_loop(&spout_lower, 0), [1.7, 0.0, 0.0], ey, [0.0, 0.0, 1.0])?);
    spout.push(flat_loop(&row_loop(&spout_lip, 3), [0.0, 0.0, 2.4], [1.0, 0.0, 0.0], ey)?);
    let mut handle = pair(&handle_upper, &handle_lower)?;
    let (a, b) = ([-1.6, 0.0, 2.025], [-1.5, 0.0, 2.25]);
    handle.push(flat_loop(&row_loop(&handle_upper, 0), a, unit(a, b), ey)?);
    let (a, b) = ([-2.0, 0.0, 0.9], [-1.9, 0.0, 0.6]);
    handle.push(flat_loop(&row_loop(&handle_lower, 3), a, unit(a, b), ey)?);
    let solid = |sheets: &[Brep]| stitched(&sheets.iter().collect::<Vec<_>>());
    let (body, lid, spout, handle) = (solid(&body)?, solid(&lid)?, solid(&spout)?, solid(&handle)?);
    boolean_all(&body, &[lid, spout, handle], BooleanOp::Union)
}
