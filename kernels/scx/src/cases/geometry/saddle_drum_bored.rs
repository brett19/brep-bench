use crate::kit::*;
use crate::kit_misc::*;

/// The saddle drum bored by a cylinder of radius 3 run past the floor and the saddle.
pub fn build() -> R<Brep> {
    cut(&saddle_drum()?, &zcyl(0.0, 0.0, 3.0, -1.0, 15.0)?)
}
