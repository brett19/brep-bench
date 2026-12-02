use crate::kit::*;
use crate::kit_swept::*;

/// The rod and wheel of `torus-screwed-through-rod` carried to the frame (u, v, w), the wheel
/// screwed about w.
pub fn build() -> R<Brep> {
    let h = (TAU * 5.5 / 30.0).atan();
    let wheel = tilted(&torus([11.5, 0.0, 0.0], [0.0, h.cos(), -h.sin()], 6.0, 2.0)?)?;
    cut_big(&tilted(&rod()?)?, &screw_swept(&wheel, [0.0; 3], TW, -108.0, 348.0, 30.0)?)
}
