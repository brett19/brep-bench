use crate::kit::*;

pub fn build() -> R<Brep> {
    common(&ball([0.0; 3], 5.0)?, &boxed([-6.0, -6.0, 4.9999], [6.0, 6.0, 6.0])?)
}
