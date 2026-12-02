use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let ring = cut(&ball([0.0; 3], 5.0)?, &zcyl(0.0, 0.0, 3.0, -6.0, 6.0)?)?;
    grow_round(&ring, 1.0)
}
