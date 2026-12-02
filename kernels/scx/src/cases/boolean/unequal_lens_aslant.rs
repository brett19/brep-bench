use crate::kit::*;

pub fn build() -> R<Brep> {
    common(&ball([0.0; 3], 5.511)?, &ball([4.231, 3.467, 2.653], 3.317)?)
}
