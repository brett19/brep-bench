use crate::kit::*;
use crate::kit_misc::*;

/// The blank less what the four cutters, each turned from its section, sweep as they are
/// carried rigidly through the program (slides, turns about z and about level lines through
/// the origin), each motion swept and cut from the blank in turn (`machined_posed`). Each tool
/// (and each finishing pass round the pole) starts at its first pose; the moves clear of the
/// blank that join them cut nothing.
pub fn build() -> R<Brep> {
    let blank = zcyl(0.0, 0.0, 50.0, 0.0, 45.0)?;
    let z_axis = [0.0, 0.0, 1.0];
    let n = |lat: f64, lon: f64| {
        let (l, p) = (lat.to_radians(), lon.to_radians());
        [l.cos() * p.cos(), l.cos() * p.sin(), l.sin()]
    };
    let at = |r: f64, v: [f64; 3]| [r * v[0], r * v[1], r * v[2]];
    let to = |a: [f64; 3], b: [f64; 3]| slide_motion([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);

    // 1. roughing: the bull-nose mill, upright, in level rings
    let bull = solid_region(vec![
        ln([0.0, 0.0], [6.0, 0.0]),
        arc([6.0, 2.0], [6.0, 0.0], [8.0, 2.0], true),
        ln([8.0, 2.0], [8.0, 40.0]),
        ln([8.0, 40.0], [0.0, 40.0]),
        ln([0.0, 40.0], [0.0, 0.0]),
    ])?;
    let mut rings = Vec::new();
    for z in [41.0, 36.0, 31.0, 26.0, 21.0, 16.0, 11.0, 6.0] {
        let rho = (1600.0f64 - z * z).max(0.0).sqrt();
        let mut radii: Vec<f64> = (0..).map(|m| rho + 9.0 + 12.0 * m as f64).take_while(|&r| r < 58.0).collect();
        radii.reverse();
        rings.extend(radii.into_iter().map(|r| (r, z)));
    }
    let mut motions = Vec::new();
    let mut tip = [rings[0].0, 0.0, 50.0];
    for &(r, z) in &rings {
        if tip != [r, 0.0, 50.0] {
            motions.push(to(tip, [r, 0.0, 50.0]));
        }
        motions.push(to([r, 0.0, 50.0], [r, 0.0, z]));
        motions.push(turn_motion([0.0; 3], z_axis, 360.0));
        motions.push(to([r, 0.0, z], [r, 0.0, 50.0]));
        tip = [r, 0.0, 50.0];
    }
    let bull_tool = |t: [f64; 3], a: [f64; 3]| tool_along(&bull, t, a);
    let mut stock = machined_posed(&blank, &bull_tool, [rings[0].0, 0.0, 50.0], z_axis, &motions)?;

    // 2. finishing: the ball-end mill square to the dome
    let ball = solid_region(vec![
        arc([0.0, 4.0], [0.0, 0.0], [4.0, 4.0], true),
        ln([4.0, 4.0], [4.0, 40.0]),
        ln([4.0, 40.0], [0.0, 40.0]),
        ln([0.0, 40.0], [0.0, 0.0]),
    ])?;
    let ball_tool = |t: [f64; 3], a: [f64; 3]| tool_along(&ball, t, a);
    let mut motions = Vec::new();
    for k in 0..180 {
        let phi = 2.0 * k as f64;
        let level = [phi.to_radians().sin(), -phi.to_radians().cos(), 0.0];
        motions.push(to(at(90.0, n(3.0, phi)), at(40.0, n(3.0, phi))));
        motions.push(turn_motion([0.0; 3], level, 72.0));
        motions.push(to(at(40.0, n(75.0, phi)), at(90.0, n(75.0, phi))));
        motions.push(turn_motion([0.0; 3], level, -72.0));
        motions.push(turn_motion([0.0; 3], z_axis, 2.0));
    }
    stock = machined_posed(&stock, &ball_tool, at(90.0, n(3.0, 0.0)), n(3.0, 0.0), &motions)?;
    for lat in 75..=89 {
        let v = n(lat as f64, 0.0);
        let pass = [to(at(90.0, v), at(40.0, v)), turn_motion([0.0; 3], z_axis, 360.0), to(at(40.0, v), at(90.0, v))];
        stock = machined_posed(&stock, &ball_tool, at(90.0, v), v, &pass)?;
    }
    let pole = [to([0.0, 0.0, 90.0], [0.0, 0.0, 40.0]), to([0.0, 0.0, 40.0], [0.0, 0.0, 90.0])];
    stock = machined_posed(&stock, &ball_tool, [0.0, 0.0, 90.0], z_axis, &pole)?;

    // 3. spot faces and 4. holes, at latitude 40 and longitudes 15, 45, ... 345
    let flat = solid_region(polygon(&[[0.0, 0.0], [5.0, 0.0], [5.0, 40.0], [0.0, 40.0]]))?;
    let drill = solid_region(polygon(&[[0.0, 0.0], [2.5, 2.5], [2.5, 40.0], [0.0, 40.0]]))?;
    for (section, depth) in [(&flat, 38.5), (&drill, 30.0)] {
        let tool = |t: [f64; 3], a: [f64; 3]| tool_along(section, t, a);
        for k in 0..12 {
            let v = n(40.0, 15.0 + 30.0 * k as f64);
            let peck = [to(at(70.0, v), at(depth, v)), to(at(depth, v), at(70.0, v))];
            stock = machined_posed(&stock, &tool, at(70.0, v), v, &peck)?;
        }
    }
    Ok(stock)
}
