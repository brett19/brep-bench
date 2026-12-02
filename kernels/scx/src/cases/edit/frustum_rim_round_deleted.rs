use crate::kit::*;
use crate::kit_edit::*;

/// The rounded frustum is its rounded section turned about z.
pub fn build() -> R<Brep> {
    let c = [([0.0, 0.0], 0.0), ([6.0, 0.0], 0.0), ([3.0, 6.0], 1.0), ([0.0, 6.0], 0.0)];
    let m = round_mid(&c, 2);
    delete_at(&turned(rounded(&c))?, &[rz(m[0], m[1])])
}
