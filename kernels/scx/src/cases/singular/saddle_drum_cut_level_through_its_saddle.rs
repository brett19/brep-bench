use crate::kit::*;
use crate::kit_misc::*;

/// The saddle drum less a block above z = 10.
pub fn build() -> R<Brep> {
    cut(&saddle_drum()?, &boxed([-10.0, -10.0, 10.0], [10.0, 10.0, 20.0])?)
}
