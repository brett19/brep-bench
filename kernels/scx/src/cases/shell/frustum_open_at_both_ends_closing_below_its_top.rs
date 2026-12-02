use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned_poly(&[[0.0*1.0, 0.0], [6.0*1.0, 0.0], [3.0*1.0, 4.0*1.0], [0.0*1.0, 4.0*1.0]])?;
    shell(&b, &[rz(3.0, 0.0), rz(1.5, 4.0)], -2.7, Join::Extend)
}
