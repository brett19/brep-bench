use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    shell(&torus([0.0; 3], [0.0, 0.0, 1.0], 6.0, 2.0)?, &[], -0.5, Join::Extend)
}
