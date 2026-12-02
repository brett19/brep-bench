use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned_poly(&[[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]])?;
    shell(&b, &[rz(2.0, 10.0)], -1.0, Join::Extend)
}
