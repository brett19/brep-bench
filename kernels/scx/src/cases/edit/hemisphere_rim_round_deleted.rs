use crate::kit::*;
use crate::kit_edit::*;

/// The hemisphere with its rounded rim is its rounded section turned about z.
pub fn build() -> R<Brep> {
    let k = 15.0f64.sqrt();
    let (c, t) = ([k, 1.0], [k * 1.25, 1.25]);
    let (dx, dz) = (5.0 - k, -1.0f64);
    let l = dx.hypot(dz);
    let body = turned(vec![
        ln([0.0, 0.0], [k, 0.0]),
        arc(c, [k, 0.0], t, true),
        arc([0.0, 0.0], t, [0.0, 5.0], true),
        ln([0.0, 5.0], [0.0, 0.0]),
    ])?;
    delete_at(&body, &[rz(c[0] + dx / l, c[1] + dz / l)])
}
