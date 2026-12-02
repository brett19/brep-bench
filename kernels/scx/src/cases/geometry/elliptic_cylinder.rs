use crate::kit::*;
use crate::kit_misc::*;

pub fn build() -> R<Brep> {
    let e = solid_region(vec![
        ell([0.0, 0.0], 5.0, 3.0, [5.0, 0.0], [-5.0, 0.0], true),
        ell([0.0, 0.0], 5.0, 3.0, [-5.0, 0.0], [5.0, 0.0], true),
    ])?;
    extrude(&e, &at([0.0; 3]), 0.0, 10.0)
}
