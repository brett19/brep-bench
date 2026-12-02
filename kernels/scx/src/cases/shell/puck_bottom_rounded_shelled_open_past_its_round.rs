use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned(rounded(&[([0.0, 0.0], 0.0), ([6.0, 0.0], 2.0), ([6.0, 10.0], 0.0), ([0.0, 10.0], 0.0)]))?;
    shell(&b, &[rz(2.0, 10.0)], -3.0, Join::Extend)
}
