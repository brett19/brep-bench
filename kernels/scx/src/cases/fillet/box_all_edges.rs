use crate::kit::*;

pub fn build() -> R<Brep> {
    let b = boxed([0.0; 3], [10.0; 3])?;
    fillet(&b, all_edges(&b), 1.0)
}
