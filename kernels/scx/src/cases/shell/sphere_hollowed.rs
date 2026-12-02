use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    shell(&ball([0.0; 3], 5.0)?, &[], -1.0, Join::Extend)
}
