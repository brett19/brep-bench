use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [20.0, 16.0, 12.0])?;
    let block = fillet(&block, all_edges(&block), 2.0)?;
    delete_curved(&block)
}
