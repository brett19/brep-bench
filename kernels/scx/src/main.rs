//! The brep-bench runner for scx (https://github.com/brett19/scx), a layered B-rep kernel in Rust.
//!
//!     brep-bench-scx CASE OUT.stl [OUT.step]
//!     brep-bench-scx --version
//!
//! Builds the case `CASE` (`boolean/napkin-ring`) with its implementation,
//! `src/cases/boolean/napkin_ring.rs`, a `build()` that calls scx's crates (`scx-make`,
//! `scx-boolean`, `scx-blend`, ...) and returns the finished `Brep`.
//!
//! Given `OUT.step`, the runner writes the body there with scx's own STEP writer
//! (`scx_step::write::write_bodies`, AP242) and answers `{"status": "ok"}`: the file is the whole
//! answer, and nothing is measured or meshed. Where the writer declines, no file is written, the
//! reply says why in `step_error`, and the runner answers as it does without `OUT.step`.
//!
//! Without `OUT.step` it measures the body on its exact geometry (`scx_mass::mass`: volume, area,
//! centroid and inertia), counts its faces by surface kind, runs scx's validity check
//! (`scx_check::check`), and writes scx's own mesh of it (`scx_tess::tessellate`) to `OUT.stl`.
//!
//! A kernel error is a refusal, in the kernel's words (each scx error names its cause). A case may
//! refuse in its own words, where scx has no operation for what it describes. A panic is a crash,
//! never a refusal.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::process::ExitCode;

mod kit;
mod kit_boolean;
mod kit_chamfer;
mod kit_edit;
mod kit_misc;
mod kit_fillet;
mod kit_offset;
mod kit_shell;
mod kit_sweep;
mod kit_swept;
mod params;

use kit::{Brep, Budget, NoTrace, R, Refusal, Scratch, Settings, Stop};

/// A case's implementation: the body it builds, or why it was not built.
type Build = fn() -> R<Brep>;

/// One module per case file, and `CASES`, written by `build.rs`.
mod cases {
    use super::Build;
    include!(concat!(env!("OUT_DIR"), "/cases.rs"));
}

/// A face's surface as the reply counts it.
fn kind(s: &scx_surface::Surface) -> &'static str {
    use scx_surface::SurfaceKind as K;
    match K::of(s) {
        K::Plane => "plane",
        K::Cylinder => "cylinder",
        K::Cone => "cone",
        K::Sphere => "sphere",
        K::Torus => "torus",
        K::Nurbs => "bspline",
        // revolutions and extrusions of curves
        _ => "other",
    }
}

/// The mesh's triangles as binary STL. Each corner is written from the mesh's one position for
/// it, so triangles that share a point share it exactly, as the harness joins them.
fn stl(mesh: Option<&scx_tess::Mesh>) -> Vec<u8> {
    let n = mesh.map_or(0, |m| m.triangles.len());
    let mut out = Vec::with_capacity(84 + 50 * n);
    out.extend_from_slice(b"scx");
    out.resize(80, 0);
    out.extend((n as u32).to_le_bytes());
    for t in mesh.iter().flat_map(|m| m.triangles.iter().map(move |t| t.map(|i| m.positions[i as usize]))) {
        let [a, b, c] = t;
        let (u, v) = ([b.x - a.x, b.y - a.y, b.z - a.z], [c.x - a.x, c.y - a.y, c.z - a.z]);
        let nrm = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let l = (nrm[0] * nrm[0] + nrm[1] * nrm[1] + nrm[2] * nrm[2]).sqrt();
        let nrm = if l > 0.0 { nrm.map(|x| x / l) } else { nrm };
        for x in [nrm[0], nrm[1], nrm[2], a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z] {
            out.extend((x as f32).to_le_bytes());
        }
        out.extend([0u8; 2]);
    }
    out
}

/// The relative accuracies the body is integrated at, finest first: each measure is taken at the
/// finest the kernel reaches.
const ACCURACIES: [f64; 4] = [1e-10, 1e-9, 1e-8, 1e-7];

/// The body's mass properties at the finest of [`ACCURACIES`] it converges at.
fn mass(body: &Brep) -> R<scx_mass::Mass> {
    let mut last = Err(Refusal("not measured".into()));
    for a in ACCURACIES {
        let spec = scx_mass::MassSpec::new(scx_mass::RelAccuracy::new(a)?);
        last = scx_mass::mass(body, &spec, &mut Scratch::new(), &mut Budget::unlimited(), &Stop::new())
            .map_err(|e| Refusal(format!("not measured: {e}")));
        if last.is_ok() {
            break;
        }
    }
    last
}

/// The reply for a body measured: its volume, area, centroid and inertia on its exact geometry,
/// its faces by surface kind, scx's validity check, and its triangles written to `out`. The mesh
/// keeps within 5e-5 of the body's size, or 1/2000 of its thickness (volume over area) where that
/// is less, so that the harness's checks of the triangles see a thin wall as well as a block.
fn report(body: &Brep, out: &str) -> R<Value> {
    let doc = kit::doc();
    let mut faces: BTreeMap<&str, usize> = BTreeMap::new();
    for f in body.faces() {
        *faces.entry(kind(f.surface())).or_default() += 1;
    }
    let m = mass(body)?;
    let (settings, stop, mut scratch) = (Settings::new(), Stop::new(), Scratch::new());
    let mut cx = kit::Cx::new(&doc, &settings, &mut scratch, &stop, &NoTrace);
    let findings = scx_check::check(body, &mut cx, scx_check::Scope::default());
    let valid = findings.as_ref().is_ok_and(|f| f.is_clean());

    let size = body.bounding_box().map_or(1.0, |b| {
        let s = b.size();
        (s.x * s.x + s.y * s.y + s.z * s.z).sqrt()
    });
    let mut chord = size * 5e-5;
    if m.area > 0.0 && m.volume > 0.0 {
        chord = chord.min(5e-4 * m.volume / m.area);
    }
    let floor = 4.0 * doc.resolution().zone().mm();
    let spec = scx_tess::TessSpec::new(kit::mm(chord.max(floor)), doc.resolution())?;
    let mesh = scx_tess::tessellate(body, &spec, &mut Budget::unlimited(), &Stop::new())
        .map_err(|e| Refusal(format!("not meshed: {e}")))?;
    std::fs::write(out, stl(Some(&mesh))).expect("the STL file writes");

    let mut reply = json!({"status": "ok", "volume": m.volume, "area": m.area, "faces": faces,
                           "valid": valid});
    if let (Some(c), Some(i)) = (m.centroid(), m.inertia()) {
        reply["centroid"] = json!([c.x, c.y, c.z]);
        reply["inertia"] = json!([[i.xx, i.xy, i.zx], [i.xy, i.yy, i.yz], [i.zx, i.yz, i.zz]]);
    }
    match findings {
        Ok(f) if !f.is_clean() => reply["problems"] = json!(format!("{f:?}")),
        Err(e) => reply["problems"] = json!(format!("not checked: {e}")),
        _ => {}
    }
    Ok(reply)
}

/// The body written as STEP to `path` by scx's writer, or, where it declines, why (and no file).
fn step(body: &Brep, path: &str) -> Option<String> {
    let mut opts = scx_step::write::WriteOptions::default();
    opts.validation = None;
    let bodies = [scx_step::write::Body::new("scx", body)];
    match kit::with_cx(|cx| scx_step::write::write_bodies("scx", &bodies, &opts, cx)) {
        Ok(written) => {
            std::fs::write(path, written.into_parts().0.text).expect("the STEP file writes");
            None
        }
        Err(e) => Some(e.to_string()),
    }
}

/// Under the harness (`BREP_BENCH_WARM` set; SPEC.md, "A runner"), stops the runner until the
/// harness continues it: once it has loaded and found its case, and once it has answered.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn pause() {
    if std::env::var_os("BREP_BENCH_WARM").is_some() {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        unsafe extern "C" {
            fn raise(signal: std::ffi::c_int) -> std::ffi::c_int;
        }
        #[cfg(target_os = "linux")]
        const SIGSTOP: std::ffi::c_int = 19;
        #[cfg(target_os = "macos")]
        const SIGSTOP: std::ffi::c_int = 17;
        // SAFETY: raise only sends a signal to this process
        unsafe { raise(SIGSTOP) };
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn pause() {}

/// The reply with the kernel's own time, `seconds`, added.
fn timed(reply: &Value, seconds: f64) -> String {
    let reply = reply.to_string();
    match reply.strip_suffix('}') {
        Some(open) => format!("{open},\"seconds\":{seconds:e}}}"),
        None => reply,
    }
}

/// The case built and answered: its STEP file, or its measures and triangles.
fn answer(build: Build, out: &str, out_step: Option<&str>) -> R<Value> {
    let body = build()?;
    if body.faces().len() == 0 {
        // an empty answer the kernel warned of (a feature thinner than the resolution removed):
        // it declined to give a solid, and says why
        let removals = kit::removals();
        if !removals.is_empty() {
            return Err(Refusal(format!("removed, warned: {}", removals.join("; "))));
        }
        // the kernel's answer is empty: no triangles, and the measures of nothing
        std::fs::write(out, stl(None)).expect("the STL file writes");
        let mut reply = json!({"status": "ok", "volume": 0.0, "area": 0.0, "faces": {},
                               "valid": false, "problems": "the body is empty"});
        if out_step.is_some() {
            reply["step_error"] = json!("no solid to write: the kernel's answer is empty");
        }
        return Ok(reply);
    }
    // given OUT.step, the solid written there is the whole answer: nothing measured or meshed
    let declined = match out_step {
        Some(path) => match step(&body, path) {
            None => return Ok(json!({"status": "ok"})),
            why => why,
        },
        None => None,
    };
    let mut reply = report(&body, out)?;
    if let Some(why) = declined {
        reply["step_error"] = json!(why);
    }
    Ok(reply)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("scx {} (runner {})", env!("SCX_VERSION"), env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.first().map(String::as_str) == Some("--list") {
        for (id, _) in cases::CASES {
            println!("{id}");
        }
        return ExitCode::SUCCESS;
    }
    let (case, out, out_step) = match &args[..] {
        [case, out] => (case, out, None),
        [case, out, step] => (case, out, Some(step.as_str())),
        _ => {
            eprintln!("usage: brep-bench-scx CASE OUT.stl [OUT.step] | --version | --list");
            return ExitCode::from(2);
        }
    };
    let Some(&(_, build)) = cases::CASES.iter().find(|(id, _)| id == case) else {
        eprintln!("no implementation of `{case}`");
        return ExitCode::from(2);
    };
    pause();
    let since = std::time::Instant::now();
    let reply = answer(build, out, out_step);
    let seconds = since.elapsed().as_secs_f64();
    let reply = match reply {
        Ok(reply) => reply,
        Err(Refusal(why)) => json!({"status": "refused", "reason": why}),
    };
    println!("{}", timed(&reply, seconds));
    pause();
    ExitCode::SUCCESS
}
