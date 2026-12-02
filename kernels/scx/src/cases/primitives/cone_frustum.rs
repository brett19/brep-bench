use crate::kit::*;

pub fn build() -> R<Brep> {
    cone([0.0; 3], [0.0, 0.0, 1.0], 5.0, 2.0, 6.0)
}
