// motor and battery envelopes for the fit check, left side. Positions: ../size_motors.loon, except the ones marked "moved".
// The arm hangs with its upper-arm-turn joint at 90 degrees, so the elbow bends forward.
use crate::shape::*;
pub enum K { Cyl(f64, f64), Rs04, Box(V) } // radius and length; the RS04, output along ax: 39 long body and thinner back cover; half sizes
pub struct M { pub n: &'static str, pub c: V, pub ax: V, pub k: K, pub col: [f64; 3] }
/// room each motor needs to the outside: 2.5 cover + 2.5 air, in the arm 2.5 + 0.5
pub fn need(m: &M) -> f64 { if ["shoulder 2", "upper", "elbow", "forearm", "wrist", "ankle rod", "waist lean rod"].iter().any(|a| m.n.starts_with(a)) { 3.0 } else { 5.0 } }
const O: [f64; 3] = [0.91, 0.42, 0.10]; const Y: [f64; 3] = [0.80, 0.62, 0.12]; const G: [f64; 3] = [0.20, 0.56, 0.40]; const B: [f64; 3] = [0.28, 0.48, 0.76]; const D: [f64; 3] = [0.38, 0.38, 0.44];
pub fn list() -> Vec<M> {
    let (co, so) = (OUT.to_radians().cos(), OUT.to_radians().sin()); let (ct, st) = (TILT.to_radians().cos(), TILT.to_radians().sin());
    let (cb, sb) = (BEND.to_radians().cos(), BEND.to_radians().sin()); let (ou, x, y, z) = ([0.0, co, so], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]);
    let (dn, fdn, fx) = ([0.0, so, -co], [sb, so * cb, -co * cb], [cb, -so * sb, co * sb]); // down the upper arm, down the forearm, forearm's front
    let arm = |d: f64| { let (a, b) = (d.min(291.0), (d - 291.0).max(0.0)); [0, 1, 2].map(|k| SH[k] + a * dn[k] + b * fdn[k]) };
    let rod = |a: V, b: V, r: f64| { let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); M { n: "ankle rod", c: [(a[0] + b[0]) / 2.0, 130.0 + (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0], ax: d.map(|v| v / l), k: K::Cyl(r, l), col: [0.62, 0.22, 0.55] } };
    let c = |n, c, ax, r, l, col| M { n, c, ax, k: K::Cyl(r, l), col };
    let (j1, face) = (28.3, 77.3 + 28.3); // half an RS03; its middle to the shoulder's middle
    let big = |n, c, ax| M { n, c, ax, k: K::Rs04, col: O };
    vec![
        big("hip forward/back RS04 (moved)", [0., 27.1, PITCH_Z], y), big("hip sideways RS04", [-6., 130., HIP[2]], x), big("hip turn RS04 (moved)", [0., 130., 886.1], [0., 0., -1.]),
        big("knee RS04 outer", [0., 156.1, KNEE_Z], y), big("knee RS04 inner", [0., 103.9, KNEE_Z], [0., -1., 0.]),
        c("ankle RS06 upper (moved)", [-3., 130., 320.], y, 44., 50.5, G), c("ankle RS06 lower (moved)", [-3., 130., 230.], y, 44., 50.5, G),
        c("waist turn RS03", [0., 0., 1021.], z, 53.6, 56.6, Y), big("waist lean RS04 (moved)", [-27.5, 28.1, 1194.9], y),
        c("shoulder 1 RS03", [0., SH[1] - face * ct, SH[2] + face * st], [0., ct, -st], 53.6, 2.0 * j1, Y), c("shoulder 2 RS03", SH, x, 53.6, 56.6, Y),
        c("upper arm turn RS06 (moved)", arm(85.), dn, 44., 50.5, G), c("elbow RS06", arm(291.), ou, 44., 50.5, G),
        c("forearm turn RS00", arm(367.), fdn, 28.5, 52., B), c("wrist 1 RS00", arm(426.5), ou, 28.5, 52., B), c("wrist 2 RS00", arm(484.5), fx, 28.5, 52., B),
        // two pieces each, bent outward so they pass outside the shin's sheets. Down to z 113, below that they are in the ankle's sleeve. Lower joints: x -33, 19 and 20 to the side, z 62
        rod([-22., 38.5, 320.], [-27.5, 35.55, 190.], 3.75), rod([-27.5, 35.55, 190.], [-30.8, 25.6, 113.], 3.75),
        rod([-22., -38., 230.], [-24.9, -36.4, 185.], 3.5), rod([-24.9, -36.4, 185.], [-29.6, -26.8, 113.], 3.5),
        // crank 62.1 long, standing 15.1 degrees below straight ahead. Lower joint fixed to the waist turn motor's output
        M { n: "waist lean rod", ..rod([32.5, -65.6, 1178.7], [30.2, -101.9, 1073.2], 4.) },
        // 3 layers of 32 cells, 21 x 70, with 5 mm case
        M { n: "battery (moved)", c: [-10., 0., 1374.], ax: z, k: K::Box([70., 62., 113.5]), col: D },
    ]
}
/// distance from a point to the motor's surface, negative inside
pub fn dist(m: &M, p: V) -> f64 {
    let d = [p[0] - m.c[0], p[1] - m.c[1], p[2] - m.c[2]];
    let o = |v: &[f64]| { let g = v.iter().cloned().fold(-1e9, f64::max).min(0.0); g + v.iter().map(|a| a.max(0.0).powi(2)).sum::<f64>().sqrt() };
    let h = d[0] * m.ax[0] + d[1] * m.ax[1] + d[2] * m.ax[2]; let q = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2] - h * h).max(0.0).sqrt();
    match m.k { K::Cyl(r, l) => o(&[q - r, h.abs() - l / 2.0]),
        K::Rs04 => o(&[q - 60.0, (h - 6.6).abs() - 19.5]).min(o(&[q - 47.0, h.abs() - 26.1])),
        K::Box(h) => o(&[d[0].abs() - h[0], d[1].abs() - h[1], d[2].abs() - h[2]]) }
}
pub fn bounds(m: &M) -> (V, V) { let r = match m.k { K::Cyl(r, l) => (r * r + l * l / 4.0).sqrt(), K::Rs04 => 65.5, K::Box(h) => h[0].max(h[1]).max(h[2]) } + 4.0; ([m.c[0] - r, m.c[1] - r, m.c[2] - r], [m.c[0] + r, m.c[1] + r, m.c[2] + r]) }
