use crate::kit::*;
use crate::kit_edit::*;

/// The cone with its rounded foot is its rounded section turned about z.
pub fn build() -> R<Brep> {
    let c = [([0.0, 0.0], 0.0), ([6.5, 0.0], 0.15), ([0.0, 3.5], 0.0)];
    let m = round_mid(&c, 1);
    delete_at(&turned(rounded(&c))?, &[rz(m[0], m[1])])
}
