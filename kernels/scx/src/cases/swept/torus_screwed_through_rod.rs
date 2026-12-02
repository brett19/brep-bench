use crate::kit::*;
use crate::kit_swept::*;

/// The torus (6, 2) about (11.5, 0, 0), its axis (0, cos h, -sin h) at the helix angle h,
/// screwed about z at 30 a turn from -108 to 348 degrees.
pub fn build() -> R<Brep> {
    let h = (TAU * 5.5 / 30.0).atan();
    let wheel = torus([11.5, 0.0, 0.0], [0.0, h.cos(), -h.sin()], 6.0, 2.0)?;
    cut_big(&rod()?, &screw_swept(&wheel, [0.0; 3], UP, -108.0, 348.0, 30.0)?)
}
