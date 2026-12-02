use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = prism(&[[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [15.0, 20.0], [15.0, 5.0], [0.0, 5.0]], 0.0, 20.0)?;
    shell(&b, &[[7.0, 5.0, 10.0]], -1.0, Join::Extend)
}
