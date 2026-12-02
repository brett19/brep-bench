use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&ball([0.0; 3], 5.0)?, &boxed([-6.0, -6.0, -6.0], [0.0, 6.0, 6.0])?)
}
