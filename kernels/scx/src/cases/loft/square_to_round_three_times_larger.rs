use crate::kit::*;

pub fn build() -> R<Brep> {
    super::square_to_round::square_to_round(60.0, 45.0, 90.0)
}
