use crate::kit::*;
use crate::kit_swept::*;

/// The bull-nose mill run along three pieces: a slide, a quarter turn about the vertical line
/// through (20, 10), a slide.
pub fn build() -> R<Brep> {
    let mill = turned_profile(vec![
        ln([0.0, -1.5], [1.5, -1.5]),
        arc([1.5, -1.0], [1.5, -1.5], [2.0, -1.0], true),
        ln([2.0, -1.0], [2.0, 5.0]),
        ln([2.0, 5.0], [0.0, 5.0]),
        ln([0.0, 5.0], [0.0, -1.5]),
    ])?;
    let groove = swept_pieces(
        &mill,
        &[slide([20.0, 0.0, 0.0]), turn([20.0, 10.0, 0.0], UP, 90.0), slide([0.0, 20.0, 0.0])],
    )?;
    cut_big(&boxed([-10.0, -10.0, -10.0], [40.0, 40.0, 0.0])?, &groove)
}
