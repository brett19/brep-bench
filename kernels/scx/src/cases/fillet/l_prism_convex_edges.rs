use crate::kit::*;
use crate::kit_fillet::*;

/// Every edge but the one concave edge rounded 1.
pub fn build() -> R<Brep> {
    let b = prism(polygon(&[[0.0, 0.0], [9.0, 0.0], [9.0, 3.0], [3.0, 3.0], [3.0, 7.0], [0.0, 7.0]]), 0.0, 5.0)?;
    let inside = edges_at(&b, &[[3.0, 3.0, 2.5]])?;
    let convex = all_edges(&b).into_iter().filter(|e| !inside.contains(e)).collect();
    fillet(&b, convex, 1.0)
}
