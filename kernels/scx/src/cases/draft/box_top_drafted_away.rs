use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [30.0, 10.0, 10.0])?;
    draft(&b, &[[0.0, 5.0, 5.0], [30.0, 5.0, 5.0], [15.0, 0.0, 5.0], [15.0, 10.0, 5.0]], 0.0, 30.0, false)
}
