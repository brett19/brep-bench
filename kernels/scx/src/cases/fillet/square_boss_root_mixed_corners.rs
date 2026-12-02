use crate::kit::*;
use crate::kit_fillet::*;

/// The boss's upright edges rounded 3 first, then its root round the plate rounded 2.
pub fn build() -> R<Brep> {
    let b = union(&boxed([0.0; 3], [40.0, 30.0, 5.0])?, &boxed([12.0, 7.0, 5.0], [28.0, 23.0, 15.0])?)?;
    let uprights = edges_at(&b, &[[12.0, 7.0, 10.0], [28.0, 7.0, 10.0], [12.0, 23.0, 10.0], [28.0, 23.0, 10.0]])?;
    let b = fillet(&b, uprights, 3.0)?;
    let root = edges_all(&b, |p| near(p[2], 5.0) && (11.99..=28.01).contains(&p[0]) && (6.99..=23.01).contains(&p[1]));
    fillet(&b, root, 2.0)
}
