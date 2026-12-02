use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [30.0, 20.0, 20.0])?;
    let b = cut(&block, &cyl([-1.0, 10.0, 10.0], [1.0, 0.0, 0.0], 4.0, 32.0)?)?;
    draft(&b, &[[0.0, 3.0, 3.0], [30.0, 3.0, 3.0]], 0.0, 8.0, false)
}
