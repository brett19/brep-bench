use crate::kit::*;
use crate::kit_edit::*;

/// The rounded half torus is its rounded section turned about z.
pub fn build() -> R<Brep> {
    let s2 = 2.0f64.sqrt();
    let (o, i) = ([6.0 + s2, 0.5], [6.0 - s2, 0.5]);
    let to = [6.0 + s2 * 4.0 / 3.0, 2.0 / 3.0];
    let ti = [6.0 - s2 * 4.0 / 3.0, 2.0 / 3.0];
    let towards = |c: [f64; 2], corner: [f64; 2]| {
        let (dx, dz) = (corner[0] - c[0], corner[1] - c[1]);
        let l = dx.hypot(dz);
        [c[0] + 0.5 * dx / l, c[1] + 0.5 * dz / l]
    };
    let (p, q) = (towards(o, [8.0, 0.0]), towards(i, [4.0, 0.0]));
    let _ = (ti, q);
    let body = turned(vec![
        ln([6.0 - s2, 0.0], [6.0 + s2, 0.0]),
        arc(o, [6.0 + s2, 0.0], to, true),
        arc([6.0, 0.0], to, ti, true),
        arc(i, ti, [6.0 - s2, 0.0], true),
    ])?;
    delete_at(&body, &[rz(p[0], p[1]), rz(q[0], q[1])])
}
