use crate::kit::*;
use crate::kit_edit::*;

/// The rounded cylinder is its rounded section turned about z.
pub fn build() -> R<Brep> {
    let c = [([0.0, 0.0], 0.0), ([6.0, 0.0], 2.0), ([6.0, 10.0], 2.0), ([0.0, 10.0], 0.0)];
    let body = turned(rounded(&c))?;
    let (a, b) = (round_mid(&c, 1), round_mid(&c, 2));
    delete_at(&body, &[rz(a[0], a[1]), rz(b[0], b[1])])
}
