use crate::kit::*;
use crate::kit_swept::*;

/// The square bar turned -1080 degrees about its own centre (-3t against the carrier) while
/// the carrier turns it 360 degrees about z.
pub fn build() -> R<Brep> {
    let bar = boxed([4.0, -1.0, 0.0], [6.0, 1.0, 2.0])?;
    swept(&bar, composed(s_turn([5.0, 0.0, 0.0], UP, -3.0 * 360.0), s_turn([0.0; 3], UP, 360.0)))
}
