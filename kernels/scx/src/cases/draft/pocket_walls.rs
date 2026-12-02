use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [40.0, 30.0, 15.0])?;
    let b = cut(&block, &boxed([8.0, 8.0, 5.0], [32.0, 22.0, 16.0])?)?;
    draft(&b, &[[8.0, 15.0, 10.0], [32.0, 15.0, 10.0], [20.0, 8.0, 10.0], [20.0, 22.0, 10.0]], 5.0, 5.0, false)
}
