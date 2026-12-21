use crate::kit::*;
use crate::kit_fillet::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let b = boxed([0.0; 3], [l, w, h])?;
    fillet(&b, edges_at(&b, &[[l, w, h / 2.0]])?, param("round", 2.0))
}
