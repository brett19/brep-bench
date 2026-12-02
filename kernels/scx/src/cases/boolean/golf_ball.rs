//! A ball of radius 10 less 62 balls of radius 1.2 centred 10.6 out along the icosahedron's
//! vertices, edge midpoints and face centres, each its own cut. scx's balls have their poles on
//! the vertical through their centres.
use crate::kit::*;

fn directions() -> Vec<[f64; 3]> {
    let phi = (1.0 + 5f64.sqrt()) / 2.0;
    let mut v = Vec::new();
    for a in [-1.0, 1.0] {
        for b in [-phi, phi] {
            v.extend([[0.0, a, b], [a, b, 0.0], [b, 0.0, a]]);
        }
    }
    let unit = |ps: &[[f64; 3]]| {
        let s = ps.iter().fold([0.0; 3], |s, p| [s[0] + p[0], s[1] + p[1], s[2] + p[2]]);
        let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
        s.map(|x| x / l)
    };
    // neighbouring vertices are an edge, 2, apart
    let edge = |i: usize, j: usize| {
        let (a, b): ([f64; 3], [f64; 3]) = (v[i], v[j]);
        let d2 = (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
        (d2 - 4.0).abs() < 1e-9
    };
    let mut out: Vec<_> = v.iter().map(|&p| unit(&[p])).collect();
    for i in 0..12 {
        for j in i + 1..12 {
            if edge(i, j) {
                out.push(unit(&[v[i], v[j]]));
            }
        }
    }
    for i in 0..12 {
        for j in i + 1..12 {
            for k in j + 1..12 {
                if edge(i, j) && edge(j, k) && edge(i, k) {
                    out.push(unit(&[v[i], v[j], v[k]]));
                }
            }
        }
    }
    out
}

pub fn build() -> R<Brep> {
    let mut body = ball([0.0; 3], 10.0)?;
    for d in directions() {
        body = cut(&body, &ball(d.map(|x| 10.6 * x), 1.2)?)?;
    }
    Ok(body)
}
