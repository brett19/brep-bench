use crate::kit::*;
use crate::kit_edit::*;

/// The L block with its rounded inside corner is its rounded outline extruded.
pub fn build() -> R<Brep> {
    let c = [([0.0, 0.0], 0.0), ([20.0, 0.0], 0.0), ([20.0, 5.0], 0.0), ([5.0, 5.0], 2.0), ([5.0, 15.0], 0.0), ([0.0, 15.0], 0.0)];
    let m = round_mid(&c, 3);
    delete_at(&prism(rounded(&c), 0.0, 8.0)?, &[[m[0], m[1], 4.0]])
}
