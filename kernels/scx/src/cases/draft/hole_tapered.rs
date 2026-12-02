use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let block = boxed([-15.0, -15.0, 0.0], [15.0, 15.0, 20.0])?;
    let b = cut(&block, &zcyl(0.0, 0.0, 6.0, -1.0, 21.0)?)?;
    draft(&b, &[rz(6.0, 10.0)], 0.0, 3.0, false)
}
