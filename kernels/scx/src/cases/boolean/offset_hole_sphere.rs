use crate::kit::*;

pub fn build() -> R<Brep> {
    cut(&ball([0.0; 3], 20.0)?, &cyl([5.0, -25.0, 0.0], [0.0, 1.0, 0.0], 6.0, 50.0)?)
}
