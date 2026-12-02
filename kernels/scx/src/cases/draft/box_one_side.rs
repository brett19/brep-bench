use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [20.0, 12.0, 10.0])?;
    draft(&b, &[[20.0, 6.0, 5.0]], 0.0, 10.0, false)
}
