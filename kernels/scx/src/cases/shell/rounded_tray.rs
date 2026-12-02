use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = prism_of(
        rounded(&[([0.0, 0.0], 2.0), ([20.0, 0.0], 2.0), ([20.0, 14.0], 2.0), ([0.0, 14.0], 2.0)]),
        0.0,
        10.0,
    )?;
    shell(&b, &[[10.0, 7.0, 10.0]], -1.0, Join::Extend)
}
