use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [20.0, 10.0, 10.0])?;
    let block = fillet(&block, edges_at(&block, &[[10.0, 0.0, 10.0], [10.0, 10.0, 10.0]]), 2.0)?;
    delete_curved(&block)
}
