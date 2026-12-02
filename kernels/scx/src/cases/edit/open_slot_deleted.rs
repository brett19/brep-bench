use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let slot = prism(vec![
        ln([8.0, -1.0], [12.0, -1.0]),
        ln([12.0, -1.0], [12.0, 5.0]),
        arc([10.0, 5.0], [12.0, 5.0], [8.0, 5.0], true),
        ln([8.0, 5.0], [8.0, -1.0]),
    ], -1.0, 12.0)?;
    let block = cut(&boxed([0.0; 3], [20.0, 10.0, 10.0])?, &slot)?;
    delete_at(&block, &[[8.0, 2.0, 5.0], [12.0, 2.0, 5.0], [10.0, 7.0, 5.0]])
}
