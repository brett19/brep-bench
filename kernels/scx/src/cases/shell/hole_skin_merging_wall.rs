use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [20.0, 20.0, 10.0])?;
    let b = cut(&block, &zcyl(15.5, 10.0, 3.0, -1.0, 11.0)?)?;
    shell(&b, &[[2.0, 2.0, 10.0]], -1.0, Join::Extend)
}
