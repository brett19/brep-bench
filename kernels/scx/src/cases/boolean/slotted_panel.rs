use crate::kit::*;
use crate::kit_misc::*;

/// The slot about (x, y): 12 long in x, 4 wide, from z = -1 to 4, through the panel.
fn slot(x: f64, y: f64) -> R<Brep> {
    let outline = vec![
        ln([x - 4.0, y - 2.0], [x + 4.0, y - 2.0]),
        arc([x + 4.0, y], [x + 4.0, y - 2.0], [x + 4.0, y + 2.0], true),
        ln([x + 4.0, y + 2.0], [x - 4.0, y + 2.0]),
        arc([x - 4.0, y], [x - 4.0, y + 2.0], [x - 4.0, y - 2.0], true),
    ];
    extrude(&region(outline, vec![])?, &at([0.0; 3]), -1.0, 4.0)
}

/// Each of the 108 slots its own cut, in a panel holding every slot before it.
pub fn build() -> R<Brep> {
    let mut panel = boxed([0.0; 3], [200.0, 120.0, 3.0])?;
    for i in 0..12 {
        for j in 0..9 {
            panel = cut(&panel, &slot(12.0 + 16.0 * f64::from(i), 12.0 + 12.0 * f64::from(j))?)?;
        }
    }
    Ok(panel)
}
