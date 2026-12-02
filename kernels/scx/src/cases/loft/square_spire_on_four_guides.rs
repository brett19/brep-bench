use crate::kit::*;

/// As the pinched slab: the loft held to the four ridges, from the square at the foot to the
/// apex.
pub fn build() -> R<Brep> {
    super::slab_pinched_on_four_guides::on_guides([[9.0, 9.0, 0.0], [15.0, 15.0, 8.0], [12.0, 12.0, 19.0], [0.0, 0.0, 24.0]])
}
