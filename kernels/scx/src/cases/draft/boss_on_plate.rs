use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let plate = boxed([-20.0, -20.0, 0.0], [20.0, 20.0, 5.0])?;
    let b = union(&plate, &zcyl(0.0, 0.0, 8.0, 5.0, 17.0)?)?;
    draft(&b, &[rz(8.0, 11.0)], 5.0, 4.0, false)
}
