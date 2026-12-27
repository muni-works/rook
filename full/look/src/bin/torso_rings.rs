// the approved torso as polygon rings for the Loon covers in full/body/cover. args: piece(chest|collar|waist|pelvis|hip) mm-under-the-skin points out.loon NAME. All files: bash full/body/cover/skins.sh
// rings lie flat, z up; the pelvis has them upright, #[y  x z x z ...]. Points at equal angles round (cx, cy), the same angles on every ring. Seams, openings and splits are cut in Loon
// piece "ball": the hip cover's lower cut as a profile round the vertical axis through the hip, #[distance z ...]
#[allow(dead_code)] #[path = "../shape.rs"] mod shape;
fn sm(a: f64, b: f64, k: f64) -> f64 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
/// distance to the outside. minus = inside
/// i > 0: the inside, open at the ends
fn f(w: &str, p: [f64; 3], i: f64) -> f64 { let p = if w == "pelvis" { [p[0], p[2], p[1]] } else { p }; let e = |v: f64| if i > 0.0 { -30.0 } else { v }; let q = [p[0], p[1].abs(), p[2]]; match w {
    "chest" => sm(sm(shape::torso_at(q), e(sm(1115.0 - p[2], p[2] - 1565.0, 1.0)), 3.0), q[1] - 162.0, 0.5),
    "collar" => shape::torso_at(q), "waist" => sm(shape::waist_at(q), e(sm(1008.0 - p[2], p[2] - 1064.0, 1.0)), 3.0),
    "pelvis" => shape::hips_at(q).max(822.0 - p[2]).max(p[2] - 1012.0),
    "hip" => shape::hips_at(p).max(p[2] - 1012.0).max(57.0 - p[1]), _ => panic!("piece?") } }
fn dist(w: &str, p: [f64; 3], i: f64) -> f64 { let v = f(w, p, i); if v.abs() > 9.0 { return v; } let e = 0.05; let mut g = 0.0; for k in 0..3 { let (mut a, mut b) = (p, p); a[k] += e; b[k] -= e; g += ((f(w, a, i) - f(w, b, i)) / (2.0 * e)).powi(2); } v / g.sqrt().max(0.3) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let w = a[1].as_str(); let (inset, n) = (a[2].parse::<f64>().unwrap(), a[3].parse::<usize>().unwrap());
    if w == "ball" { // where the approved lower edge of the hip runs
        let g = |r: f64, z: f64| sm(1.7 + shape::BALL - (r * r + (z - shape::HIP[2]).powi(2)).sqrt(), shape::HIP[2] + 8.5 - z, 8.0) - inset; let mut v = vec![];
        for i in 0..=60 { let r = 95.0 * i as f64 / 60.0; let (mut lo, mut hi) = (shape::HIP[2], shape::HIP[2] + 90.0); for _ in 0..40 { let m = (lo + hi) / 2.0; if g(r, m) > 0.0 { lo = m } else { hi = m } } v.push(format!("{r:.3} {lo:.3}")); }
        std::fs::write(&a[4], format!("; the hip cover's lower cut, written by full/look/src/bin/torso_rings.rs. Distance from the vertical axis through the hip, height\n[pub let {} #[{}]]\n", a[5], v.join(" "))).unwrap(); return; }
    if w == "blunt" { // the same lower cut, raised so far that the hip cover's edge is `inset` thick instead of running out to nothing. Rings round (0, HIP y)
        let rb = |z: f64| { let d = z - shape::HIP[2]; let g = |r: f64| sm(1.7 + shape::BALL - (r * r + d * d).sqrt(), 8.5 - d, 8.0); let (mut lo, mut hi) = (0.0, 95.0); if g(hi) > 0.0 { return 95.0; } if g(lo) < 0.0 { return 0.0; } for _ in 0..40 { let m = (lo + hi) / 2.0; if g(m) > 0.0 { lo = m } else { hi = m } } lo };
        let depth = |z: f64, k: f64| { let r = rb(z); -dist("hip", [r * k.cos(), shape::HIP[1] + r * k.sin(), z], 0.0) };
        let ang = |i: usize| std::f64::consts::TAU * i as f64 / n as f64; let (z0, z1) = (789.5, 830.0);
        let edge: Vec<f64> = (0..n).map(|i| { let mut z = z1; while z > z0 && depth(z, ang(i)) > inset { z -= 0.02; } z }).collect(); let mut o = vec![];
        for j in 0..=54 { let z = z0 + 0.75 * j as f64; let b = rb(z).min(94.0); o.push(format!("#[{z:.3} #[{}]]", (0..n).map(|i| { let r = b + (94.0 - b) * ((edge[i] - z) / 3.0).clamp(0.0, 1.0); format!("{:.2} {:.2}", r * ang(i).cos(), shape::HIP[1] + r * ang(i).sin()) }).collect::<Vec<_>>().join(" "))); }
        println!("blunt: edge at z {:.1} to {:.1}", edge.iter().cloned().fold(1e9, f64::min), edge.iter().cloned().fold(0.0, f64::max));
        std::fs::write(&a[4], format!("; the hip cover's lower edge, {inset} thick, written by full/look/src/bin/torso_rings.rs. #[z  x y x y ...]\n[pub let {} #[\n{}\n]]\n", a[5], o.join("\n"))).unwrap(); return; }
    if w == "groin" { // the seam between pelvis and hip as a body turned round the hips' forward axis: outer and inner radius by y
        let g = |r: f64| shape::groin_at([r, 0.0, shape::PITCH_Z]); let top = (660..930).map(|i| i as f64 / 10.0).max_by(|a, b| g(*a).total_cmp(&g(*b))).unwrap(); let yt = g(top);
        let find = |y: f64, mut lo: f64, mut hi: f64, up: bool| { for _ in 0..40 { let m = (lo + hi) / 2.0; if (g(m) < y) == up { lo = m } else { hi = m } } lo };
        let outer: Vec<String> = [-1.0, 20.0, 40.0, 50.0, 55.0, 58.0, 60.0, 61.5, 62.5, 63.5, 64.2, 64.8].iter().filter(|y| **y < yt - 0.1).chain([yt - 0.05].iter()).map(|&y| format!("#[{y:.3} {:.3}]", find(y, top, 160.0, false))).collect();
        let inner: Vec<String> = [62.02, 62.2, 62.5, 63.0, 63.5, 64.0, 64.4, 64.8].iter().filter(|y| **y < yt - 0.1).chain([yt - 0.05].iter()).map(|&y| format!("#[{y:.3} {:.3}]", find(y, 66.0, top, true))).collect();
        std::fs::write(&a[4], format!("; the seam between pelvis and hip, written by full/look/src/bin/torso_rings.rs. #[y radius]: outer edge, and the hollow in the middle\n[pub let GROIN-O #[{}]]\n[pub let GROIN-I #[{}]]\n", outer.join(" "), inner.join(" "))).unwrap(); println!("groin: highest {yt:.2} at r {top:.1}"); return; }
    let (z0, z1, cy) = match w { "chest" => (1115.0, 1565.0, 0.0), "waist" => (1008.0, 1064.0, 0.0), "collar" => (1152.0, 1162.0, 0.0), "pelvis" => (-69.0, 69.0, 925.0), _ => (786.0, 1005.0, 118.0) };
    let sect = |z: f64| -> Option<Vec<[f64; 2]>> { // the hip gets narrow and leans inward at the top: the rings' middle moves with it
        let c = if w == "hip" { let t = ((z - 930.0) / 60.0f64).clamp(0.0, 1.0); [0.0, cy - 52.0 * t * t * (3.0 - 2.0 * t)] } else { [-4.0, cy] };
        if dist(w, [c[0], c[1], z], inset) + inset > -0.03 { return None; }
        Some((0..n).map(|i| { let (s, k) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos(); let g = |r: f64| dist(w, [c[0] + r * k, c[1] + r * s, z], inset) + inset; let mut r = 0.0; while g(r) < 0.0 { r += 0.75; } let (mut p, mut q) = (r - 0.75, r); for _ in 0..16 { let m = (p + q) / 2.0; if g(m) < 0.0 { p = m } else { q = m } } [c[0] + p * k, c[1] + p * s] }).collect()) };
    let mid = (z0 + z1) / 2.0; let edge = |a: f64| { if sect(a).is_some() { return a; } let (mut p, mut q) = (a, mid); for _ in 0..14 { let m = (p + q) / 2.0; if sect(m).is_some() { q = m } else { p = m } } q }; let (s, e) = (edge(z0), edge(z1));
    // rings close together where the shape turns fast: straight lines between neighbours miss by less than 0.06
    let mut r = vec![(s, sect(s).unwrap())]; let mut z = s; let mut st: f64 = 6.0; let mut worst = (0.0f64, 0.0);
    while z < e - 1e-6 { st = (st * 2.0).min(9.0); loop { let nx = (z + st).min(e); let nx = if e - nx < 0.08 { e } else { nx }; let q = sect(nx); let bad = match &q { None => 9.0, Some(q) => { let p = &r.last().unwrap().1; [0.25, 0.5, 0.75].iter().flat_map(|t| (0..n).map(move |i| (*t, i))).map(|(t, i)| [p[i][0] + t * (q[i][0] - p[i][0]), p[i][1] + t * (q[i][1] - p[i][1]), z + t * (nx - z)]).filter(|p| match w { "pelvis" => p[2].abs() < shape::groin_at([p[0], p[2], p[1]]) + 0.5 && p[1] > 823.0 && p[1] < 1004.0, "hip" => p[1] > shape::groin_at(*p) + 1.0, _ => true }).map(|p| (dist(w, p, inset) + inset).abs()).fold(0.0, f64::max) } };
        if bad < 0.06 || (st < 0.1 && q.is_some()) { if bad > worst.0 { worst = (bad, z); } r.push((nx, q.unwrap())); z = nx; break; } st *= 0.7; if st < 1e-3 { panic!("stuck at {z}"); } } }
    let mut o = format!("; {} of the {} cover as rings, {} mm under the approved skin, written by full/look/src/bin/torso_rings.rs. #[{}]\n[pub let {} #[\n", if inset > 0.0 { "inside" } else { "outside" }, w, inset, if w == "pelvis" { "y  x z x z ..." } else { "z  x y x y ..." }, a[5]); for (z, v) in &r { o += &format!("#[{:.3} #[{}]]\n", z, v.iter().map(|p| format!("{:.2} {:.2}", p[0], p[1])).collect::<Vec<_>>().join(" ")); } o += "]]\n"; std::fs::write(&a[4], &o).unwrap(); println!("{w} {inset}: {} rings, {s:.2} to {e:.2}, off by {:.2} at most, near z {:.0}, {} kB", r.len(), worst.0, worst.1, o.len() / 1000);
}
