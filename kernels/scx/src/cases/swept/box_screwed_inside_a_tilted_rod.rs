use crate::kit::*;
use crate::kit_swept::*;

/// The rod and box of `box-screwed-inside-a-rod` carried to the frame (u, v, w), the box
/// screwed about w.
pub fn build() -> R<Brep> {
    let b = tilted(&boxed([2.5, -0.5, 2.0], [3.5, 0.5, 3.0])?)?;
    cut_big(&tilted(&rod()?)?, &swept(&b, screw([0.0; 3], TW, 720.0, 4.0))?)
}
