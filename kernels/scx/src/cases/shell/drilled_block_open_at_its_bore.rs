use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [20.0, 20.0, 10.0])?;
    let b = cut(&block, &zcyl(10.0, 10.0, 3.0, -1.0, 11.0)?)?;
    let a = 135.0_f64.to_radians();
    let on_bore = [10.0 + 3.0 * a.cos(), 10.0 + 3.0 * a.sin(), 5.0];
    shell(&b, &[on_bore], -1.0, Join::Extend)
}
