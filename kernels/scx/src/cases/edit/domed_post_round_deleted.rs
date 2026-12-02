use crate::kit::*;
use crate::kit_edit::*;

/// The rounded domed post is its section (line, round, dome) turned about z.
pub fn build() -> R<Brep> {
    let k7 = 7.0f64.sqrt();
    let (cz, t) = (3.0 + k7, [3.75, 3.0 + 1.25 * k7]);
    let (dx, dz) = (1.75f64, 0.25 * k7);
    let l = dx.hypot(dz);
    let body = turned(vec![
        ln([0.0, 0.0], [4.0, 0.0]),
        ln([4.0, 0.0], [4.0, cz]),
        arc([3.0, cz], [4.0, cz], t, true),
        arc([0.0, 3.0], t, [0.0, 8.0], true),
        ln([0.0, 8.0], [0.0, 0.0]),
    ])?;
    delete_at(&body, &[rz(3.0 + dx / l, cz + dz / l)])
}
