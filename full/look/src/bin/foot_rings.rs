// the approved shoe and the soft sleeve as polygon rings for the Loon covers in full/leg/cover. All files: bash full/leg/cover/skins.sh
// The shoe's outside is the mini's formula (mini/body/foot_cover.loon), 1.66362 times as large, middle at y 1.425. Everything from the ankle's crossing point: x forward, y left, z up
// args: out|in|open|sleeve out.loon
#[allow(dead_code)] #[path = "../shape.rs"] mod shape;
const S: f64 = 1820.0 / 1094.0; const Y0: f64 = 1.425; const Z0: f64 = -0.11; const WALL: f64 = 2.4;
fn hy(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }
fn ease(v: f64) -> f64 { let u = v.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) }
fn smax(a: f64, b: f64, k: f64) -> f64 { let q = (k - (a - b).abs()).max(0.0) / k; a.max(b) + q * q * q * k / 6.0 }
fn lin(t: &[[f64; 2]], v: f64) -> f64 { let mut o = t[0][1]; for w in t.windows(2) { if v > w[0][0] { o = w[0][1] + (w[1][1] - w[0][1]) * ((v - w[0][0]) / (w[1][0] - w[0][0])).min(1.0); } } o }
const TOP: [[f64; 2]; 14] = [[-46.0, -1.5], [-36.0, -1.5], [-15.0, -3.4], [2.0, -1.0], [16.0, 3.4], [28.0, 4.8], [38.0, 3.4], [48.0, -2.0], [60.0, -5.2], [74.0, -7.8], [88.0, -10.2], [100.0, -12.5], [110.0, -15.0], [119.0, -20.0]];
fn slope(i: usize) -> f64 { (TOP[i + 1][1] - TOP[i][1]) / (TOP[i + 1][0] - TOP[i][0]) }
fn tan(i: usize) -> f64 { if i < 1 { 0.0 } else if i > 12 { slope(12) } else { let (a, b) = (slope(i - 1), slope(i)); if a * b > 0.0 { 2.0 * a * b / (a + b) } else { 0.0 } } }
/// height of the shoe's top line, mini size
fn top(x: f64) -> f64 { let x = x.clamp(-46.0, 119.0); let i = (0..13).rev().find(|&k| x > TOP[k][0]).unwrap_or(0); let (p, q) = (TOP[i], TOP[i + 1]); let d = q[0] - p[0]; let t = (x - p[0]) / d; let u = 1.0 - t;
    p[1] * u * u * (1.0 + 2.0 * t) + q[1] * t * t * (3.0 - 2.0 * t) + d * (tan(i) * t * u * u - tan(i + 1) * t * t * u) }
fn sole_line(x: f64) -> f64 { -27.2 + 3.6 * ease((x - 52.0) / 34.0) }
fn sup(a: f64, b: f64, n: f64) -> f64 { ((a + 1e-9).powf(n) + (b + 1e-9).powf(n)).powf(1.0 / n) }
fn side(x: f64, y: f64, z: f64) -> f64 { let w = lin(&[[-38.0, 34.6], [-29.0, 35.0], [-20.0, 34.9], [-8.0, 33.9], [0.0, 33.4], [8.0, 33.0]], z); let r = lin(&[[-38.0, 42.0], [-29.0, 44.6], [-20.0, 45.0], [-9.0, 43.2], [0.0, 41.4], [8.0, 40.6]], z) - 8.0;
    if x < -8.0 { (sup((-8.0 - x) / r, y / w, 4.2) - 1.0) * r.min(w) } else if x > 58.0 { (sup((x - 58.0) / 60.5, y / w, 2.45) - 1.0) * w } else { y - w } }
fn topped(q: f64, x: f64, z: f64) -> f64 { smax(q, z - top(x), 2.6 + 17.4 * ease((x - 32.0) / 36.0)) }
fn skin(x: f64, y: f64, z: f64) -> f64 { topped(side(x, y.abs(), z) - 1.1 * (1.0 - ease((z - sole_line(x) + 2.8) / 3.0)), x, z) }
fn outside(x: f64, y: f64, z: f64) -> f64 { let up = z - sole_line(x); let e = ease((x - 92.0) / 26.0);
    smax(topped(side(x, y.abs(), z) - 1.1 * (1.0 - ease((up + 0.5) / 0.8)) + 0.5 * (1.0 - ((up - 0.6) / 0.9).abs()).max(0.0), x, z), -36.0 + 5.0 * e * e.sqrt() + 1.5 * ease((-34.0 - x) / 12.0) - z, 2.5) }
/// how deep under the skin, mini size
fn deep(x: f64, y: f64, z: f64) -> f64 { let (f, e) = (skin(x, y, z), 0.05); let g = hy(skin(x + e, y, z) - f, hy(skin(x, y + e, z) - f, skin(x, y, z + e) - f)) / e; -f / g.max(0.35) }
/// the collar's hole, mini size: `more` outside the ankle's outline of 38 / 37.1 / 31
fn collar(c: f64, s: f64, more: f64) -> f64 { let (k, n) = if c > 0.0 { (38.0, 6.0) } else { (37.1, 6.5) }; 1.0 / sup(c.abs() / (k + more), s.abs() / (31.0 + more), n) }
type Ring = (f64, Vec<(f64, f64)>);
fn write(f: &str, n: &str, v: &[Ring], o: &mut String) { *o += &format!("[pub let {n} #[\n"); for (d, v) in v { *o += &format!("#[{d:.3} #[{}]]\n", v.iter().map(|p| format!("{:.2} {:.2}", p.0, p.1)).collect::<Vec<_>>().join(" ")); } *o += "]]\n"; std::fs::write(f, o).unwrap(); println!("{n}: {} rings", v.len()); }
fn root(g: &dyn Fn(f64) -> f64, far: f64) -> f64 { let mut q = 0.5; while g(q) < 0.0 && q < far { q += 0.5; } let mut p = q - 0.5; for _ in 0..18 { let m = (p + q) / 2.0; if g(m) < 0.0 { p = m } else { q = m } } (p + q) / 2.0 }
const XC: f64 = 30.0;
/// directions that split the shoe's outline into equal steps, the same for every ring
fn dirs(n: usize) -> Vec<f64> { let m = 7200; let v: Vec<(f64, f64)> = (0..=m).map(|k| { let a = k as f64 * std::f64::consts::TAU / m as f64; let r = root(&|r| side(XC + r * a.cos(), (r * a.sin()).abs(), -20.0), 200.0); (r * a.cos(), r * a.sin()) }).collect();
    let mut l = vec![0.0]; for k in 1..=m { l.push(l[k - 1] + hy(v[k].0 - v[k - 1].0, v[k].1 - v[k - 1].1)); } let mut k = 0; (0..n).map(|i| { let t = l[m] * i as f64 / n as f64; while l[k + 1] < t { k += 1; } (k as f64 + (t - l[k]) / (l[k + 1] - l[k])) * std::f64::consts::TAU / m as f64 }).collect() }
fn shoe(zs: &[f64], n: usize, f: &(dyn Fn(f64, f64, f64) -> f64 + Sync)) -> Vec<Ring> { let d = dirs(n); std::thread::scope(|s| { let h: Vec<_> = zs.iter().map(|&z| { let d = &d; s.spawn(move || (z * S + Z0, d.iter().map(|a| { let r = root(&|r| f(XC + r * a.cos(), r * a.sin(), z), 200.0); ((XC + r * a.cos()) * S, r * a.sin() * S + Y0) }).collect())) }).collect(); h.into_iter().map(|x| x.join().unwrap()).collect() }) }
/// heights: from, step, to
fn steps(v: &[[f64; 3]]) -> Vec<f64> { let mut o = vec![]; for [a, d, b] in v { let n = ((b - a) / d).round() as usize; for i in 0..n { o.push(a + (b - a) * i as f64 / n as f64); } } o.push(v.last().unwrap()[2]); o }
/// the sleeve: `t` under its outside. Under the shin's edge it lies against the wall, in the shoe 1.6 inside the collar, the air leaves there, a bow between them
fn sleeve(t: f64, z: f64, a: f64) -> (f64, f64) {
    let (s, c) = a.sin_cos();
    let shin = root(&|r| shape::shin_side([r * c, 130.0 + r * s, (z + 60.0).max(96.0)]) + 2.0, 120.0); // wall 1.8, air 0.2
    let low = root(&|r| { let (x, y) = (r * c / S, (r * s - Y0) / S); hy(x, y) - collar(x / hy(x, y).max(1e-6), y / hy(x, y).max(1e-6), 0.2) }, 120.0) - 1.6;
    let zc = top(low * c / S) * S + 1.0; let ze = 48.0 + 0.3 * shin * c - 2.0; let u = (z - zc) / (ze - zc); let u = if u < -0.1 { 0.0 } else if u < 0.1 { (u + 0.1).powi(2) / 0.4 } else { u.min(1.0) };
    let w = (1.0 - u).powi(2) * (1.0 + 0.8 * u);
    // bead in the shin's groove, 0.6 high, 4 to 8 over the edge
    let b = z - (48.0 + 0.3 * shin * c) - 6.0; let bead = if t == 0.0 { 0.6 * ease(1.6 * (1.0 - b.abs() / 2.0)) } else { 0.0 };
    let r = shin + (low - shin) * w + bead - t; (r * c, r * s)
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut o = String::from("; written by full/look/src/bin/foot_rings.rs. #[height  points ...]\n");
    match a[1].as_str() {
        "out" => { let z = steps(&[[-35.95, 0.35, -34.9], [-34.9, 1.1, -29.4], [-29.4, 0.12, -21.9], [-21.9, 1.0, -5.0], [-5.0, 0.5, 2.0], [2.0, 0.3, 4.4], [4.4, 0.05, 4.5]]); write(&a[2], "FOOT-OUT", &shoe(&z, 360, &|x, y, z| outside(x, y, z)), &mut o) }
        "in" => { let z = steps(&[[-40.0, 6.0, -34.0], [-34.0, 1.0, -30.0], [-30.0, 0.5, -20.0], [-20.0, 1.2, -8.0], [-8.0, 0.8, 2.4]]); write(&a[2], "FOOT-IN", &shoe(&z, 240, &|x, y, z| WALL / S - deep(x, y, z)), &mut o) }
        // the collar's hole, its edge rounded 1.4 x S toward the sleeve
        "open" => { let z = steps(&[[-8.0, 0.1, 6.4]]); let v: Vec<Ring> = z.iter().map(|&z| (z * S + Z0, (0..180).map(|k| { let (s, c) = (k as f64 * 2.0).to_radians().sin_cos(); let u = (1.4 + z - top(collar(c, s, 0.2) * c)).clamp(0.0, 1.4); let r = collar(c, s, 0.2 + 1.4 - (1.96 - u * u).sqrt()); (r * c * S, r * s * S + Y0) }).collect())).collect(); write(&a[2], "FOOT-OPEN", &v, &mut o) }
        _ => { let ring = |t: f64, z: &[f64]| -> Vec<Ring> { z.iter().map(|&z| (z, (0..180).map(|k| sleeve(t, z, (k as f64 * 2.0).to_radians())).collect())).collect() };
            let mut p = String::new(); write(&a[2], "SLEEVE-IN", &ring(1.5, &steps(&[[-22.0, 2.0, 80.0]])), &mut p); o += &p; write(&a[2], "SLEEVE-OUT", &ring(0.0, &steps(&[[-20.0, 2.0, 34.0], [34.0, 0.5, 78.0]])), &mut o) }
    }
}
