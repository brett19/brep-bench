use crate::kit::*;

pub fn build() -> R<Brep> {
    let a = [7.5, 15.0, 22.5];
    let mut cube = boxed([0.0; 3], [30.0; 3])?;
    for v in a {
        cube = cut(&cube, &cyl([-1.0, v, 15.0], [1.0, 0.0, 0.0], 2.5, 32.0)?)?;
    }
    for v in a {
        cube = cut(&cube, &cyl([v, -1.0, 15.0], [0.0, 1.0, 0.0], 2.5, 32.0)?)?;
    }
    for x in a {
        for y in a {
            cube = cut(&cube, &zcyl(x, y, 2.5, -1.0, 31.0)?)?;
        }
    }
    Ok(cube)
}
