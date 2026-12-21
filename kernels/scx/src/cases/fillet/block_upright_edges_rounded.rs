use crate::kit::*;
use crate::kit_fillet::*;
use crate::params::{count, param};

/// The first `count` of the upright edges at (length, width), (0, width), (0, 0), (length, 0)
/// rounded in one blend.
pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let n = count("count", 1);
    let b = boxed([0.0; 3], [l, w, h])?;
    let m = h / 2.0;
    let uprights = [[l, w, m], [0.0, w, m], [0.0, 0.0, m], [l, 0.0, m]];
    fillet(&b, edges_at(&b, &uprights[..n.min(4)])?, param("round", 2.0))
}
