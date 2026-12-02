use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned_poly(&[[0.0, 0.0], [7.0, 0.0], [1.0, 8.0], [0.0, 8.0]])?;
    shell(&b, &[rz(0.5, 8.0)], -2.0, Join::Extend)
}
