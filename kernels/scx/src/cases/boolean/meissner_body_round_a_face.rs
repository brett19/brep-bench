use crate::kit::*;
use crate::kit_misc::*;

type P = [f64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    a.map(|c| c / l)
}

/// What rounding the edge XY takes from the Reuleaux tetrahedron (Z and W the other corners):
/// the wedge about the line XY opposite ZW, less the lemon about XY. The lemon is the arc of
/// radius 10 through X and Y (its centre 5√3 across the line, so the rational quadratic on its
/// ends and (5/√3, 0), weighted cos 30°) turned about XY, a NURBS surface of revolution; the
/// wedge is the prism on the cone opposite Z and W seen down XY, long past X and Y.
fn taken(x: P, y: P, z: P, w: P) -> R<Brep> {
    let d = unit(sub(y, x));
    let off = |p: P| {
        let v = sub(p, x);
        let a = dot(v, d);
        sub(v, d.map(|c| c * a))
    };
    let ex = unit(off(z));
    let ey = cross(d, ex);
    let flat = |p: P| [dot(off(p), ex), dot(off(p), ey)];
    let (zf, wf) = (flat(z), flat(w));
    let n = |q: [f64; 2]| {
        let l = (q[0] * q[0] + q[1] * q[1]).sqrt();
        [-30.0 * q[0] / l, -30.0 * q[1] / l]
    };
    let (a, b) = (n(zf), n(wf));
    let wedge_region = region(polygon(&[[0.0, 0.0], a, [a[0] + b[0], a[1] + b[1]], b]), vec![])?;
    let wedge_region = if (a[0] * b[1] - a[1] * b[0]) > 0.0 {
        wedge_region
    } else {
        region(polygon(&[[0.0, 0.0], b, [a[0] + b[0], a[1] + b[1]], a]), vec![])?
    };
    let wedge = extrude(&wedge_region, &frame(x, d, ex)?, -30.0, 40.0)?;
    let s = 3f64.sqrt();
    let lemon = nurbs_turned(&[([0.0, -5.0], 1.0), ([5.0 / s, 0.0], s / 2.0), ([0.0, 5.0], 1.0)], vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0])?;
    let mid = [(x[0] + y[0]) / 2.0, (x[1] + y[1]) / 2.0, (x[2] + y[2]) / 2.0];
    let lemon = moved(&lemon, &Affine::from_axes(v3(ex), v3(ey), v3(d), p3(mid)))?;
    cut(&wedge, &lemon)
}

/// Meissner's body: the four balls' common part, the three edges of the face ABC rounded, each by what its rounding
/// takes cut away.
pub fn build() -> R<Brep> {
    let h = 5.0 * 3f64.sqrt();
    let c: [P; 4] = [[0.0; 3], [10.0, 0.0, 0.0], [5.0, h, 0.0], [5.0, h / 3.0, 10.0 * (2.0f64 / 3.0).sqrt()]];
    let mut body = ball(c[0], 10.0)?;
    for &k in &c[1..] {
        body = common(&body, &ball(k, 10.0)?)?;
    }
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        let rest: Vec<usize> = (0..4).filter(|&k| k != i && k != j).collect();
        body = cut(&body, &taken(c[i], c[j], c[rest[0]], c[rest[1]])?)?;
    }
    Ok(body)
}
