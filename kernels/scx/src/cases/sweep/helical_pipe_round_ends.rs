use crate::kit::*;

/// The helical pipe with a ball of radius 1 at each end of the helix.
pub fn build() -> R<Brep> {
    let pipe = super::helical_pipe::helical_pipe(3.0)?;
    boolean_all(&pipe, &[ball([10.0, 0.0, 0.0], 1.0)?, ball([10.0, 0.0, 15.0], 1.0)?], BooleanOp::Union)
}
