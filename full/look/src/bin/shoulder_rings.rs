// the approved shoulder and the drum it covers, cut into rings that Loon can loft.
// args: top 0 mm-under-the-skin out.loon NAME   or   mid|over|under 1(front)|-1(rear) mm-under-the-skin out.loon NAME. All files: bash full/arm/cover/skins.sh
// top = the arm's cover above the ring seam, arm frame. mid, over, under = one half of the shoulder's cover in three strips beside each other, bracket frame (y along the first shoulder axis, z across): slices along y, each a front line and a back line
#[allow(dead_code)] #[path = "../shape.rs"] mod shape;
type P = [f64; 3];
const G: f64 = 1.2; const XI: f64 = 40.0; const XC: f64 = 40.2; const RC: f64 = 49.0; const SEAM: f64 = 1.6; const NW: f64 = 28.0; // drum's side, cap's inside, cap's radius, half width of the neck with its cover
const PIN: f64 = 84.0; const PHI: f64 = 115.0; // smallest angle between arm and neck, inside and outside
fn hy(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }
fn sm(a: f64, b: f64, k: f64) -> f64 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
/// distance to where f is 0, good near it
fn unit(f: &dyn Fn(P) -> f64, p: P) -> f64 { let v = f(p); if v.abs() > 7.0 { return v; } let e = 0.05; let g = [0, 1, 2].map(|i| { let (mut a, mut b) = (p, p); a[i] += e; b[i] -= e; (f(a) - f(b)) / (2.0 * e) }); v / (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt().max(0.3) }
fn arm0(p: P) -> f64 { let (x, u, d) = (p[0], p[1], -p[2]); sm(sm(shape::upper_at(x, u, d), 52.0 - hy(x, d - 291.0), 7.0), d - 291.0 + 20.0 - 0.18 * x, 7.0) }
/// how far the arm cover may reach forward: little beside the cap, then a soft slope up to the full arm. Right under the cap it is 38.9, that step is cut in top.loon
fn reach(r: f64) -> f64 { let t = ((r - RC - SEAM) / 29.0).clamp(0.0, 1.0); 40.9 + 8.6 * t * t * (3.0 - 2.0 * t) }
/// the arm's cover, i under its skin (i 0 = the approved one)
fn arm(p: P, i: f64) -> f64 { let (x, u, d) = (p[0], p[1], -p[2]); let s = if i > 0.0 { unit(&arm0, p) + i } else { arm0(p) }; let r = hy(u, d); let del = ((if u < 0.0 { PIN } else { PHI }) - u.abs().atan2(d).to_degrees()).to_radians();
    let neck = if del <= 0.0 { -9.0 } else if del > 1.57 { r - NW } else { r * del.sin() - NW }; let t = ((neck - G) / 6.0).clamp(0.0, 1.0); let lim = XI + (reach(r - i) - XI) * t * t * (3.0 - 2.0 * t); sm(s, x.abs() - lim + i, 3.0) }
fn inv(p: P, h: f64) -> P { let (s, c) = h.to_radians().sin_cos(); let (y, z) = (p[1] - shape::SH[1], p[2] - shape::SH[2]); [p[0], y * c + z * s, z * c - y * s] }
fn ball(x: f64, r: f64) -> f64 { (((x / 49.3).abs().powf(3.8) + (r / 59.5).powf(3.8)).powf(1.0 / 3.8) - 1.0) * 49.3 }
fn balls(p: P) -> f64 { let (s, t) = shape::shoulder_axis(p); ball(p[0], hy(s, t)) }
/// neck and two caps in one skin, cut away wherever the arm comes. i under the skin: the inside, open toward the chest and toward the drum's side
fn body(p: P, i: f64) -> f64 { let (s, t) = shape::shoulder_axis(p); let r = hy(s, t); let x = p[0].abs(); let deep = i > 0.0; let skin = if deep { unit(&shape::torso_at, p) + i } else { shape::torso_at(p) }; let low = -(s + if deep { 64.0 } else { 58.0 }); let bl = if deep { unit(&balls, p) } else { balls(p) }; let xc = if deep { 36.0 } else { XC };
    let base = sm(sm(skin, low, 3.0), sm(SEAM + i - bl, s + 14.0 + i, 3.0), 3.0);
    // cap: the arm's own round surface. toward the body it rises softly over the bracket's leg
    let (bo, so) = (balls(p), shape::torso_at(p)); let cap = sm(bl + i, r - RC + i, 1.0); let q = ((-s - 18.0) / 28.0).clamp(0.0, 1.0); let q = q * q * (3.0 - 2.0 * q); let xn = x - (bo * (1.0 - q) + so * q) - i; let leg = sm(sm(x - xn, t.abs() - NW - 0.6 + i, 6.0), s + 20.0 + i, 14.0).max(low);
    let h = (12.0 - (cap - leg).abs()).max(0.0) / 12.0; let over = (cap.min(leg) - h * h * 12.0 * 0.25).max(xc - x).max(if r > RC - i && t.abs() > NW + 2.0 - i { r - RC + i } else { -9.0 });
    let b = base.min(over); if b > 9.0 || r < 50.0 { return b; } let a = |h: f64| { let q = inv(p, h); let v = arm(q, 0.0); if hy(q[1], q[2]) < RC + SEAM { v.max(q[0].abs() - 38.9) } else { v } }; let sw = a(PIN - 100.0).min(a(PIN - 94.0)).min(a(260.0 - PHI)).min(a(254.0 - PHI)); sm(b, G + i - sw, 1.5) }
/// one strip of one half: at each y a closed outline, there along the outside, back along the inside. The rear one is written as its mirror image, x positive
fn half(w: &str, side: f64, i: f64, file: &str, name: &str) {
    let (sa, ca) = shape::TILT.to_radians().sin_cos(); let val = |s: f64, t: f64, x: f64| body([side * x, shape::SH[1] + s * ca + t * sa, shape::SH[2] - s * sa + t * ca], i);
    let floor = if i > 0.0 { -1.0 } else { 0.1 }; let m: usize = 36;
    // outside and inside x at one spot
    let span = |s: f64, t: f64| -> Option<(f64, f64)> { let st = 0.5; let cross = |p: f64, q: f64| { let (mut p, mut q) = (p, q); for _ in 0..10 { let c = (p + q) / 2.0; if val(s, t, c) < 0.0 { q = c } else { p = c } } (p + q) / 2.0 }; let mut x = 66.0; while x > floor && val(s, t, x) >= 0.0 { x -= st; } if x <= floor { return None; } let o = cross(x + st, x); while x > floor && val(s, t, x) < 0.0 { x -= st; } let n = if x <= floor { floor } else { cross(x, x + st) }; if o - n < 0.05 { None } else { Some((n, o)) } };
    // the strips meet beside the cap, 0.3 over each other
    let split = |s: f64| { let r = RC - i; f64::max(30.0, if s.abs() < r { (r * r - s * s).sqrt() + 0.8 } else { 0.0 }) };
    let line = |s: f64| -> Option<Vec<(f64, f64, f64)>> { let k = split(s); let (t0, t1) = match w { "mid" => (-k - 0.3, k + 0.3), "over" => (k, 76.0), _ => (-76.0, -k) }; let c = 160; let at = |j: usize| t0 + (t1 - t0) * j as f64 / c as f64; let full: Vec<bool> = (0..=c).map(|j| span(s, at(j)).is_some()).collect();
        let mut b = (0, 0); let mut j = 0; while j <= c { if full[j] { let a = j; while j <= c && full[j] { j += 1; } if j - a > b.1 - b.0 { b = (a, j); } } else { j += 1; } } if b.1 - b.0 < 2 { return None; }
        let end = |inn: f64, out: f64| { let (mut p, mut q) = (inn, out); for _ in 0..12 { let c = (p + q) / 2.0; if span(s, c).is_some() { p = c } else { q = c } } p }; let e0 = if b.0 == 0 { t0 } else { end(at(b.0), at(b.0 - 1)) }; let e1 = if b.1 > c { t1 } else { end(at(b.1 - 1), at(b.1)) };
        (0..=m).map(|j| { let t = e0 + (e1 - e0) * { let z = j as f64 / m as f64; 0.5 * z + 0.25 - 0.25 * (std::f64::consts::PI * z).cos() }; span(s, t.clamp(e0 + 1e-4, e1 - 1e-4)).map(|v| (t, v.0, v.1)) }).collect() };
    let (s0, s1) = (if i > 0.0 { -63.0 } else { -58.4 }, 52.0); let mut all: Vec<(f64, Vec<(f64, f64, f64)>)> = vec![]; let c = 24; let step = (s1 - s0) / 480.0;
    let mut got: Vec<(f64, Option<Vec<(f64, f64, f64)>>)> = std::thread::scope(|sc| { let line = &line; let h: Vec<_> = (0..c).map(|k| sc.spawn(move || (0..=480usize).filter(|j| j % c == k).map(|j| (s0 + step * j as f64, line(s0 + step * j as f64))).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() }); got.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    // the longest run of filled slices, then only as many as straight lines need
    let mut run: Vec<(f64, Vec<(f64, f64, f64)>)> = vec![]; for (s, l) in got { if let Some(l) = l { run.push((s, l)); } else { if run.len() > all.len() { all = run; } run = vec![]; } } if run.len() > all.len() { all = run; }
    let mut keep = vec![0usize]; let mut a = 0; while a < all.len() - 1 { let mut b = a + 1; while b + 1 < all.len() && b + 1 - a < 22 { let n = b + 1; let ok = (a + 1..n).all(|k| { let z = (k - a) as f64 / (n - a) as f64; (0..=m).all(|j| { let (p, q, r) = (all[a].1[j], all[n].1[j], all[k].1[j]); (p.0 + z * (q.0 - p.0) - r.0).abs() < 0.2 && (p.1 + z * (q.1 - p.1) - r.1).abs() < 0.12 && (p.2 + z * (q.2 - p.2) - r.2).abs() < 0.08 }) }); if !ok { break; } b = n; } keep.push(b); a = b; }
    let mut o = format!("; {}, {} half, {} mm under the approved skin, written by full/look/src/bin/shoulder_rings.rs. #[y  z x z x ...]\n[pub let {} #[\n", w, if side > 0.0 { "front" } else { "rear" }, i, name);
    for k in &keep { let (s, l) = &all[*k]; o += &format!("#[{s:.3} #[{}]]\n", l.iter().map(|p| format!("{:.3} {:.3}", p.0, p.2)).chain(l.iter().rev().map(|p| format!("{:.3} {:.3}", p.0, p.1))).collect::<Vec<_>>().join(" ")); } o += "]]\n"; std::fs::write(file, &o).unwrap(); println!("{w} side {side} inset {i}: {} slices, y {:.2} to {:.2}, {} kB", keep.len(), all[0].0, all.last().unwrap().0, o.len() / 1000);
}
/// the arm's cover above the ring seam: slices along z, each a front line and a back line over y
fn top(i: f64, file: &str, name: &str) {
    let m = 48usize; let bis = |mut p: f64, mut q: f64, f: &dyn Fn(f64) -> bool| { for _ in 0..14 { let c = (p + q) / 2.0; if f(c) { q = c } else { p = c } } q }; // from p (no) to q (yes): the edge
    let line = |z: f64| -> Option<Vec<(f64, f64, f64)>> { let edge = |y: f64, s: f64| -> Option<f64> { let f = |x: f64| arm([s * x, y, z], i) < 0.0; let mut x = 66.0; while x > 0.0 && !f(x) { x -= 1.0; } if x <= 0.0 { None } else { Some(s * bis(x + 1.0, x, &f)) } };
        let has = |y: f64| edge(y, 1.0).is_some() && edge(y, -1.0).is_some(); let (mut a, mut b) = (-66.0, 66.0); while a < 66.0 && !has(a) { a += 1.0; } if a >= 66.0 { return None; } while !has(b) { b -= 1.0; } if b - a < 2.0 { return None; } let (a, b) = (bis(a - 1.0, a, &has), bis(b + 1.0, b, &has));
        (0..=m).map(|j| { let q = j as f64 / m as f64; let y = a + (b - a) * (0.35 * q + 0.325 * (1.0 - (std::f64::consts::PI * q).cos())); let y = y.clamp(a + 1e-3, b - 1e-3); Some((y, edge(y, 1.0)?, edge(y, -1.0)?)) }).collect() };
    let n = 640usize; let zs = |j: usize| -116.0 + 180.0 * j as f64 / n as f64; let mut got: Vec<(f64, Vec<(f64, f64, f64)>)> = std::thread::scope(|sc| { let (line, zs) = (&line, &zs); let h: Vec<_> = (0..16).map(|k| sc.spawn(move || (0..=n).filter(|j| j % 16 == k).filter_map(|j| line(zs(j)).map(|l| (zs(j), l))).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() }); got.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut keep = vec![0usize]; let mut a = 0; while a < got.len() - 1 { let mut b = a + 1; while b + 1 < got.len() && b - a < 40 { let c = b + 1; let ok = (a + 1..c).all(|k| { let q = (k - a) as f64 / (c - a) as f64; (0..=m).all(|j| { let (p, r, s) = (got[a].1[j], got[c].1[j], got[k].1[j]); (p.0 + q * (r.0 - p.0) - s.0).abs() < 0.1 && (p.1 + q * (r.1 - p.1) - s.1).abs() < 0.1 && (p.2 + q * (r.2 - p.2) - s.2).abs() < 0.1 }) }); if !ok { break; } b = c; } keep.push(b); a = b; }
    let mut o = format!("; top, {i} mm under the approved skin, written by full/look/src/bin/shoulder_rings.rs. #[z  x y x y ...]\n[pub let {name} #[\n"); for &k in &keep { let (z, l) = &got[k]; o += &format!("#[{z:.3} #[{}]]\n", l.iter().map(|p| format!("{:.3} {:.3}", p.1, p.0)).chain(l.iter().rev().map(|p| format!("{:.3} {:.3}", p.2, p.0))).collect::<Vec<_>>().join(" ")); }
    o += "]]\n"; std::fs::write(file, &o).unwrap(); println!("top inset {i}: {} slices, z {:.2} to {:.2}, {} kB", keep.len(), got[0].0, got.last().unwrap().0, o.len() / 1000);
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (w, side, i) = (a[1].clone(), a[2].parse::<f64>().unwrap(), a[3].parse::<f64>().unwrap());
    if w == "top" { top(i, &a[4], &a[5]) } else { half(&w, side, i, &a[4], &a[5]) }
}
