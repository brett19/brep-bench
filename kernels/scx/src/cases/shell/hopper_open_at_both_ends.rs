use crate::kit::*;
use crate::kit_shell::{Join, shell};
use crate::kit_sweep::{loft, section};

/// The loft from the square 40 by 40 at z = 0 to the rectangle 30 by 10 at z = 30, corner to
/// corner, shelled 2 inward open at both ends.
pub fn build() -> R<Brep> {
    let rect = |z: f64, hx: f64, hy: f64| section(at([0.0, 0.0, z]), polygon(&[[-hx, -hy], [hx, -hy], [hx, hy], [-hx, hy]]));
    let hopper = loft(&[rect(0.0, 20.0, 20.0), rect(30.0, 15.0, 5.0)])?;
    shell(&hopper, &[[0.0, 0.0, 0.0], [0.0, 0.0, 30.0]], -2.0, Join::Extend)
}
