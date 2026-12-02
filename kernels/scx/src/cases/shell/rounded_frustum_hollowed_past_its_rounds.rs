use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned(rounded(&[([0.0, 0.0], 0.0), ([6.0, 0.0], 1.5), ([3.0, 6.0], 1.5), ([0.0, 6.0], 0.0)]))?;
    shell(&b, &[], -2.0, Join::Extend)
}
