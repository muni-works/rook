// the approved leg as polygon rings for the Loon covers in full/leg/cover. All files: bash full/leg/cover/skins.sh
// args: skin thigh|shin mm-under-the-skin points out.loon NAME   or   cuts out.loon
// y is measured from the leg's middle, z from the floor
#[allow(dead_code)] #[path = "../shape.rs"] mod shape;
type P = [f64; 3]; use shape::{KNEE_GAP, KNEE_IN, KNEE_R, KNEE_Z};
fn hy(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }
fn sm(a: f64, b: f64, k: f64) -> f64 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
fn skin(w: &str, p: P) -> f64 { let t = [p[0], p[1] + 130.0, p[2]]; if w == "shin" { shape::shin_side(t) } else if p[2] > 600.0 { shape::thigh0(&shape::q(t)) } else { shape::leg0(&shape::q(t)) } }
fn dist(w: &str, p: P) -> f64 {
    let e = 0.05; let v = skin(w, p); let mut g = 0.0;
    for i in 0..3 { if w == "thigh" && i == 2 && (p[2] - 600.0).abs() < 0.2 { continue; } let (mut a, mut b) = (p, p); a[i] += e; b[i] -= e; g += ((skin(w, a) - skin(w, b)) / (2.0 * e)).powi(2); }
    v / g.sqrt().max(0.3)
}
/// thigh's lower edge between the side discs (minus = thigh), as in shape.rs thigh1
fn above(p: P) -> f64 { let e = KNEE_Z + (62.0 - 0.53 * p[0] + 0.004 * p[1].abs().min(KNEE_IN).powi(2)).min(52.0) - p[2]; if e > 6.0 { e } else { sm(e * 0.88, KNEE_GAP - shape::near_shin([p[0], p[1] + 130.0, p[2]]), 3.0) } }
/// the same with the round side disc. The body counts 0.1 less here, so the two shapes never share a surface.
fn keep(p: P) -> f64 { let r = hy(p[0], p[2] - KNEE_Z); -sm(-above(p) - 0.1, -sm(r - KNEE_R, KNEE_IN - p[1].abs(), 1.0), 4.0) }
type Ring = (f64, Vec<(f64, f64)>);
fn rings(o: &mut String, n: &str, v: &[Ring]) { *o += &format!("[pub let {n} #[\n"); for (d, v) in v { *o += &format!("#[{:.3} #[{}]]\n", d, v.iter().map(|p| format!("{:.2} {:.2}", p.0, p.1)).collect::<Vec<_>>().join(" ")); } *o += "]]\n"; }
/// g < 0 at p, > 0 at q
fn root(g: &dyn Fn(f64) -> f64, mut p: f64, mut q: f64) -> f64 { for _ in 0..18 { let m = (p + q) / 2.0; if g(m) < 0.0 { p = m } else { q = m } } (p + q) / 2.0 }
/// one set of cut shapes, t under the edge
fn cut(i: usize, t: f64) -> String {
    let mut o = String::new(); let mut v = vec![];
    // body: everything above the lower edge, layers across the leg
    for y in [-70.0f64, -63.3, -61.0, -58.5, -57.2, -56.4, -52.0, -46.0, -38.0, -28.0, -15.0, 0.0, 15.0, 28.0, 38.0, 46.0, 52.0, 56.4, 57.2, 58.5, 61.0, 63.3, 70.0] {
        let mut l = vec![(-78.0, 860.0)];
        for k in 0..=78 { let x = -78.0 + 2.0 * k as f64; let g = |z: f64| -(above([x, y.clamp(-63.3, 63.3), z]) + t); let mut z = 540.0; while g(z) < 0.0 { z += 5.0; } while g(z) > 0.0 && z > 380.0 { z -= 1.0; } l.push((x, root(&g, z, z + 1.0))); }
        l.push((78.0, 860.0)); v.push((y, l));
    }
    rings(&mut o, &format!("BODY{i}"), &v); v.clear();
    // disc with the round corners toward the body, thin layers where the bending shin passes beside it. Outer side, the inner one is its mirror image.
    // Rays from a point 76 over the knee: from there both seams' ends can be seen along their whole length, finer steps there.
    // The thin slit between disc and body in the innermost layers is bridged where no shin passes, the hollow takes that away again
    let mut w = vec![]; let mut d = 0.0f64; while d < 360.0 { w.push(d); d += if (140.0..168.0).contains(&d) || (12.0..42.0).contains(&d) { 0.5 } else { 2.0 }; }
    let y0 = KNEE_IN + t; for y in [y0 + 0.02, y0 + 0.25, y0 + 0.9].into_iter().chain((0..12).map(|k| 57.7 + 0.4 * k as f64).filter(|y| *y > y0 + 1.1)).chain([63.3, 70.0]) {
        v.push((y, w.iter().map(|d| { let (s, c) = (-d).to_radians().sin_cos(); let g = |r: f64| { let (x, z) = (r * c, KNEE_Z + 76.0 + r * s); let bridge = (-27.0 - x).max(x - 42.0).max((z - KNEE_Z - 60.0).abs() - 32.0); (keep([x, y.min(63.3), z]).max(x.abs() - 80.0).max(z - KNEE_Z - 104.0) + t).min(bridge) }; let mut r = 0.5; while g(r) < 0.0 { r += 0.5; } let r = root(&g, r - 0.5, r); (r * c, KNEE_Z + 76.0 + r * s) }).collect()));
    }
    rings(&mut o, &format!("DISC{i}"), &v); o
}
/// the shin's round top, seen from the side, t under the skin. A hair outside its front and rear, they meet almost flat
fn top(i: usize, t: f64) -> String { let mut l = vec![(-90.0, 60.0), (90.0, 60.0), (90.0, KNEE_Z - 6.0)]; for k in 0..=90 { let (s, c) = (k as f64 * 2.0).to_radians().sin_cos(); let g = |r: f64| sm((r * c).abs() - 66.9, r - 68.0, 2.0) + t; let r = root(&g, 40.0, 80.0); l.push((r * c, KNEE_Z + r * s)); } l.push((-90.0, KNEE_Z - 6.0)); let mut o = String::new(); rings(&mut o, &format!("TOP{i}"), &[(0.0, l)]); o }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut o = String::from("; written by full/look/src/bin/leg_rings.rs from the approved shape. #[place  points ...]\n");
    if a[1] == "cuts" {
        const T: [f64; 8] = [0.0, 0.2, 0.38, 0.6, 0.88, 1.2, 2.1, 1.8]; // seven for the soft edge, one for the inside
        let out: Vec<String> = std::thread::scope(|s| { let h: Vec<_> = T.iter().enumerate().map(|(i, &t)| s.spawn(move || cut(i, t) + &top(i, t))).collect(); h.into_iter().map(|x| x.join().unwrap()).collect() });
        o += &out.concat(); std::fs::write(&a[2], o).unwrap(); return;
    }
    let (w, inset, n) = (a[2].as_str(), a[3].parse::<f64>().unwrap(), a[4].parse::<usize>().unwrap()); let (z0, z1) = if w == "thigh" { (374.0, 846.0) } else { (88.6, 516.0) };
    let sect = |z: f64| -> Option<Vec<(f64, f64)>> {
        let f = |x: f64, y: f64| dist(w, [x, y, z]) + inset; let mut c = (0.0, 1e9); for i in -40..=40 { let v = f(i as f64, 0.0); if v < c.1 { c = (i as f64, v); } } if c.1 > -0.15 { return None; }
        let (mut lo, mut hi) = (c.0, c.0); while f(lo, 0.0) < 0.0 { lo -= 0.25; } while f(hi, 0.0) < 0.0 { hi += 0.25; } let cx = (lo + hi) / 2.0;
        let hit = |t: f64| { let (s, c) = t.sin_cos(); let g = |r: f64| f(cx + r * c, r * s); let mut r = if g(24.0) < 0.0 { 24.0 } else { 0.0 }; while g(r) < 0.0 { r += 4.0; } let r = root(&g, (r - 4.0f64).max(0.0), r); (cx + r * c, r * s) };
        let m = 1440; let v: Vec<(f64, f64)> = (0..=m).map(|k| hit(std::f64::consts::PI + k as f64 * std::f64::consts::TAU / m as f64)).collect(); let mut l = vec![0.0]; for k in 1..=m { let s = hy(v[k].0 - v[k - 1].0, v[k].1 - v[k - 1].1); l.push(l[k - 1] + s); }
        let mut o = vec![]; let mut k = 0; for i in 0..n { let t = l[m] * i as f64 / n as f64; while l[k + 1] < t { k += 1; } let u = (t - l[k]) / (l[k + 1] - l[k]).max(1e-9); o.push((v[k].0 + u * (v[k + 1].0 - v[k].0), v[k].1 + u * (v[k + 1].1 - v[k].1))); } Some(o)
    };
    let edge = |a: f64, b: f64| { if sect(a).is_some() { return a; } let (mut p, mut q) = (a, b); for _ in 0..14 { let m = (p + q) / 2.0; if sect(m).is_some() { q = m } else { p = m } } q }; let mid = (z0 + z1) / 2.0; let (s, e) = (edge(z0, mid), edge(z1, mid));
    // a ring wherever straight lines between its neighbours would miss by more than 0.05
    let mut r = vec![(s, sect(s).unwrap())]; let mut z = s;
    while z < e - 1e-6 { let mut st = 8.0; loop { let nx = (z + st).min(e); let nx = if e - nx < 0.1 { e } else { nx }; let p = &r.last().unwrap().1; let q = sect(nx).unwrap();
        let bad = (0..n).map(|i| (dist(w, [(p[i].0 + q[i].0) / 2.0, (p[i].1 + q[i].1) / 2.0, (z + nx) / 2.0]) + inset).abs()).fold(0.0, f64::max);
        if bad < 0.05 || st < 0.15 { r.push((nx, q)); z = nx; break; } st *= 0.7; } }
    rings(&mut o, &a[6], &r); std::fs::write(&a[5], o).unwrap(); println!("{w} {inset}: {} rings, z {:.2} to {:.2}", r.len(), r[0].0, r.last().unwrap().0);
}
