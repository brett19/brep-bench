use crate::kit::*;
use crate::kit_edit::*;

/// The rounded frustum is its rounded section turned about z.
pub fn build() -> R<Brep> {
    let c = [([0.0, 0.0], 0.0), ([6.0, 0.0], 1.5), ([3.0, 6.0], 1.5), ([0.0, 6.0], 0.0)];
    let (t, b) = (round_mid(&c, 2), round_mid(&c, 1));
    let _ = b;
    delete_at(&turned(rounded(&c))?, &[rz(t[0], t[1]), rz(b[0], b[1])])
}
