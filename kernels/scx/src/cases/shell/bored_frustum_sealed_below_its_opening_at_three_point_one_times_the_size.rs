use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned_poly(&[[1.0*3.1, 0.0], [6.0*3.1, 0.0], [3.0*3.1, 4.0*3.1], [1.0*3.1, 4.0*3.1]])?;
    shell(&b, &[rz(6.2, 12.4)], -3.1, Join::Extend)
}
