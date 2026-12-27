// the approved arm shape as polygon rings for the Loon covers in full/arm/cover. args: piece(low|lip|elbow|wrist) inset points out.loon NAME. All files: bash full/arm/cover/skins.sh
#[allow(dead_code)] #[path = "../shape.rs"] mod shape;
fn hy(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }
fn sm(a: f64, b: f64, k: f64) -> f64 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
const E: f64 = 291.0;
/// distance to the outside, no seams, no slots. minus = inside
fn f(w: &str, x: f64, u: f64, d: f64) -> f64 { match w { "lip" => shape::upper_at(x, u, d), "low" => sm(sm(shape::upper_at(x, u, d), 52.0 - hy(x, d - E), 7.0), d - E + 20.0 - 0.18 * x, 7.0), "wrist" => shape::wrist_at(x, u, d), _ => shape::fore_at(x, u, d) } }
fn dist(w: &str, x: f64, u: f64, d: f64) -> f64 { let e = 0.05; let v = f(w, x, u, d); let g = hy(hy(f(w, x + e, u, d) - f(w, x - e, u, d), f(w, x, u + e, d) - f(w, x, u - e, d)), f(w, x, u, d + e) - f(w, x, u, d - e)) / (2.0 * e); v / g.max(0.3) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (w, inset, n) = (a[1].as_str(), a[2].parse::<f64>().unwrap(), a[3].parse::<usize>().unwrap()); 
    let (d0, d1) = match w { "low" => (115.8, 285.0), "lip" => (212.0, 275.0), "elbow" => (238.0, 387.2), "wrist" => (388.8, 540.2), _ => panic!("piece?") };
    // middle of the section: scan the grid
    let sect = |d: f64| -> Option<Vec<(f64, f64)>> { let mut c = (0.0, 0.0, 1e9); for i in -50..=50 { for j in -2..=2 { let (x, u) = (i as f64, j as f64 * 4.0); let v = dist(w, x, u, d) + inset; if v < c.2 - 1e-6 || (v < c.2 + 1e-6 && u.abs() < f64::abs(c.1)) { c = (x, u, v); } } }
        if c.2 > -0.15 { return None; } let mut lo = c.0; let mut hi = c.0; while dist(w, lo, 0.0, d) + inset < 0.0 { lo -= 0.25; } while dist(w, hi, 0.0, d) + inset < 0.0 { hi += 0.25; } let cx = (lo + hi) / 2.0;
        let hit = |t: f64| { let (sn, cs) = t.sin_cos(); let g = |r: f64| dist(w, cx + r * cs, r * sn, d) + inset; let mut r = 0.0; while g(r) < 0.0 { r += 1.0; } let (mut p, mut q) = ((r - 1.0f64).max(0.0), r); for _ in 0..16 { let m = (p + q) / 2.0; if g(m) < 0.0 { p = m } else { q = m } } (cx + p * cs, p * sn) };
        let m = 1440; let v: Vec<(f64, f64)> = (0..=m).map(|k| hit(std::f64::consts::PI + k as f64 * std::f64::consts::TAU / m as f64)).collect(); let mut l = vec![0.0]; for k in 1..=m { let s = hy(v[k].0 - v[k - 1].0, v[k].1 - v[k - 1].1); l.push(l[k - 1] + s); }
        let tot = l[m]; let mut o = vec![]; let mut k = 0; for i in 0..n { let t = tot * i as f64 / n as f64; while l[k + 1] < t { k += 1; } let z = (t - l[k]) / (l[k + 1] - l[k]).max(1e-9); o.push((v[k].0 + z * (v[k + 1].0 - v[k].0), v[k].1 + z * (v[k + 1].1 - v[k].1))); } Some(o) };
    // rings close together where the shape turns fast: keep a ring when straight lines between its neighbours would miss by more than 0.03
    let (mut s, mut e) = (d0, d1); let edge = |a: f64, b: f64| { if sect(a).is_some() { return a; } let (mut p, mut q) = (a, b); for _ in 0..14 { let m = (p + q) / 2.0; if sect(m).is_some() { q = m } else { p = m } } q }; let mid = (d0 + d1) / 2.0; s = edge(s, mid); e = edge(e, mid);
    let mut r: Vec<(f64, Vec<(f64, f64)>)> = vec![(s, sect(s).unwrap())]; let mut d = s; while d < e - 1e-6 { let mut st: f64 = 6.0; loop { let nx = (d + st).min(e); let nx = if e - nx < 0.1 { e } else { nx }; let (p, q) = (&r.last().unwrap().1, sect(nx)); let q = q.unwrap(); let bad = (0..n).map(|i| dist(w, (p[i].0 + q[i].0) / 2.0, (p[i].1 + q[i].1) / 2.0, (d + nx) / 2.0) + inset).map(f64::abs).fold(0.0, f64::max); if bad < 0.05 || st < 0.12 { r.push((nx, q)); d = nx; break; } st *= 0.7; } }
    let mut o = format!("; {} of the full arm's {} as rings, written by full/look/src/bin/arm_rings.rs from the approved shape. #[d  x u x u ...]\n[pub let {} #[\n", if inset > 0.0 { "inside" } else { "outside" }, w, a[5]); for (d, v) in &r { o += &format!("#[{:.3} #[{}]]\n", d, v.iter().map(|p| format!("{:.2} {:.2}", p.0, p.1)).collect::<Vec<_>>().join(" ")); } o += "]]\n"; std::fs::write(&a[4], o).unwrap(); println!("{w} inset {inset}: {} rings, d {:.2} to {:.2}", r.len(), r[0].0, r.last().unwrap().0);
}
