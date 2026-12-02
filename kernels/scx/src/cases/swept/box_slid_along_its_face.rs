use crate::kit::*;
use crate::kit_swept::*;

pub fn build() -> R<Brep> {
    swept(&boxed([0.0; 3], [10.0, 6.0, 4.0])?, slide([8.0, 5.0, 0.0]))
}
