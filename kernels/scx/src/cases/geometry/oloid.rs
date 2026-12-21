use crate::kit::*;

pub fn build() -> R<Brep> {
    refuse("scx has no convex hull of two curves in planes that are not parallel (scx_make::loft_hull takes two sections on parallel planes), and its ruled surface joins points of equal parameter, which is not the oloid's developable surface")
}
