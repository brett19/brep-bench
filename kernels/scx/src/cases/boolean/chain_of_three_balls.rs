use crate::kit::*;

pub fn build() -> R<Brep> {
    let two = union(&ball([0.0; 3], 5.0)?, &ball([7.0, 0.0, 0.0], 4.0)?)?;
    union(&two, &ball([10.0, 4.0, 0.0], 3.0)?)
}
