use crate::kit::*;

pub fn build() -> R<Brep> {
    let outer = cut(&ball([0.0; 3], 10.0)?, &ball([1.0, 0.0, 0.0], 8.0)?)?;
    let middle = cut(&ball([1.0, 1.0, 0.0], 6.0)?, &ball([1.0, 1.0, 1.0], 4.0)?)?;
    let two = union(&outer, &middle)?;
    union(&two, &ball([1.0, 1.5, 1.5], 2.0)?)
}
