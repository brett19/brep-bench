use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let o = [[0.0, 0.0], [20.0, 0.0], [20.0, 4.0], [13.0, 4.0], [13.0, 16.0], [7.0, 16.0], [7.0, 4.0], [0.0, 4.0]];
    let b = prism(&o, 0.0, 8.0)?;
    draft(&b, &side_points(&o, 4.0), 0.0, 45.0, false)
}
