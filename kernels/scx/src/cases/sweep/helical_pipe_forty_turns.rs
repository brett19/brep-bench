use crate::kit::*;

pub fn build() -> R<Brep> {
    super::helical_pipe::helical_pipe(40.0)
}
