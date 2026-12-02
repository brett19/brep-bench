use crate::kit::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [40.0, 30.0, 6.0])?;
    fillet(&b, all_edges(&b), 3.0)
}
