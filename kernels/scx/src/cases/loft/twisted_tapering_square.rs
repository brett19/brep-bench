use crate::kit::*;

/// The square through its sections at every quarter of the height (side 30 at the foot to 10 at
/// the top, each turned 45° more), its corners held to the four conical spirals (scx's loft on
/// spiral guides). From the two end squares alone scx refuses: the first guess between a square
/// and its half-turned copy puts all four corners on the axis.
pub fn build() -> R<Brep> {
    super::twisted_thin_blade::twisted(&[[-15.0, -15.0], [15.0, -15.0], [15.0, 15.0], [-15.0, 15.0]], 40.0, PI, 1.0 / 3.0, 4)
}
