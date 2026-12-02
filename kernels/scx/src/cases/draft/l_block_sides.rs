use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let o = [[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [10.0, 10.0], [10.0, 25.0], [0.0, 25.0]];
    let b = prism(&o, 0.0, 12.0)?;
    draft(&b, &side_points(&o, 6.0), 0.0, 6.0, false)
}
