use crate::kit::*;
use crate::kit_fillet::*;

/// The block from (-30, -25, 0) to (30, 25, 20) less the pocket on the rectangle from (-15, -10)
/// to (15, 10) at z = 8, its corners rounded to 5, its walls drafted 5 degrees outward as they
/// rise (scx's tapered extrusion, run on past the top); the floor's rim rounded to 2.
pub fn build() -> R<Brep> {
    let block = boxed([-30.0, -25.0, 0.0], [30.0, 25.0, 20.0])?;
    let floor = region(rounded(&[([-15.0, -10.0], 5.0), ([15.0, -10.0], 5.0), ([15.0, 10.0], 5.0), ([-15.0, 10.0], 5.0)]), vec![])?;
    let taper = scx_taper::Taper::new(-(5f64.to_radians()), scx_taper::Corner::Extend);
    let span = scx_make::Span::new(mm(8.0), mm(21.0));
    let pocket = with_cx(|cx| scx_taper::extrude(&floor, &at([0.0; 3]), span, taper, cx))?.body;
    let b = cut(&block, &pocket)?;
    fillet(&b, at_height(&b, 8.0), 2.0)
}
