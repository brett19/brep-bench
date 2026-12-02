use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [10.0, 8.0, 6.0])?;
    shell(&b, &[[5.0, 4.0, 6.0], [5.0, 0.0, 3.0], [5.0, 8.0, 3.0], [0.0, 4.0, 3.0], [10.0, 4.0, 3.0]], -1.0, Join::Extend)
}
