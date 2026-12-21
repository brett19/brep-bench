use crate::kit::*;
use crate::kit_edit::*;

/// The block drilled through at (30, 15), its end face x = 40 moved 12 back along -x, across
/// the hole.
pub fn build() -> R<Brep> {
    let block = cut(&boxed([0.0; 3], [40.0, 30.0, 10.0])?, &zcyl(30.0, 15.0, 5.0, -1.0, 11.0)?)?;
    move_at(&block, &[[40.0, 5.0, 5.0]], translate([-12.0, 0.0, 0.0]))
}
