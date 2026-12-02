use crate::kit::*;
use crate::kit_misc::*;

/// The block less an elliptic cylinder run past both faces.
pub fn build() -> R<Brep> {
    let e = solid_region(vec![
        ell([0.0, 0.0], 6.0, 3.0, [6.0, 0.0], [-6.0, 0.0], true),
        ell([0.0, 0.0], 6.0, 3.0, [-6.0, 0.0], [6.0, 0.0], true),
    ])?;
    cut(&boxed([-12.0, -8.0, 0.0], [12.0, 8.0, 8.0])?, &extrude(&e, &at([0.0; 3]), -1.0, 9.0)?)
}
