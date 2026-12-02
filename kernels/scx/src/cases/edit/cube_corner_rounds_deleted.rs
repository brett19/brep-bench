use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let cube = boxed([0.0; 3], [10.0; 3])?;
    let at = [[5.0, 10.0, 10.0], [10.0, 5.0, 10.0], [10.0, 10.0, 5.0]];
    let cube = fillet(&cube, edges_at(&cube, &at), 2.0)?;
    delete_curved(&cube)
}
