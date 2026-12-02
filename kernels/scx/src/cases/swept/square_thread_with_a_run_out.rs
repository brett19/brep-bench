use crate::kit::*;
use crate::kit_swept::*;

/// The bar, brought to its start (turned -90 degrees and lowered 1.5), run along two pieces:
/// a screw of 990 degrees about z at pitch 6, then a slide of 3 along -x.
pub fn build() -> R<Brep> {
    let bar = boxed([4.0, -8.0, -1.0], [12.0, 8.0, 1.0])?;
    let start = place(&bar, [0.0, 0.0, -1.5], UP, [0.0, -1.0, 0.0])?;
    let cutter = swept_pieces(&start, &[screw([0.0; 3], UP, 990.0, 6.0), slide([-3.0, 0.0, 0.0])])?;
    cut_big(&rod()?, &cutter)
}
