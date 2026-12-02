use crate::kit::*;

pub fn build() -> R<Brep> {
    let two = union(&ball([0.0; 3], 5.0)?, &ball([7.0, 0.0, 0.0], 4.0)?)?;
    let chain = union(&two, &ball([10.0, 4.0, 0.0], 3.0)?)?;
    cut(&chain, &boxed([-6.0, -6.0, -6.0], [14.0, 8.0, 0.0])?)
}
