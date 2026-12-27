// writes skin/wrist_cuts.loon: the outlines that cut the wrist's skin at the two joints. Run by skins.sh.
// Each joint: OWN = the side with the motor, body and one full round knuckle flowing into each other. OTH = the other side, body with one round cheek.
// REAR-OWN, REAR-OTH: at the second joint the other side has a second cheek at the rear, a flat plate 1.0 behind the end of the knuckle and 0.5 from a3, the wires lie inside. One body each, edges soft toward the skin
// Each has nine sets: seven for the soft edge, one 1.8 deep for the inside, one 1.25 deep for the rooms cut into the wall. A set = two bodies that overlap, one with the round part and one beside it, each as rings #[place along the joint's axis, points]
import { writeFileSync } from "node:fs"
const W6 = -426.5, W7 = -488.5, R = 33, GAP = 0.9, CHEEK = 25.6
const LEVELS = [0, 0.2, 0.38, 0.6, 0.88, 1.2, 2.1, 1.8, 1.25]
const RAD = Math.PI / 180
type F = (side: number, e: number, ax: number) => number
const smax = (a: number, b: number, k: number) => { const h = Math.max(k - Math.abs(a - b), 0) / k; return Math.max(a, b) + h * h * k * 0.25 }
const smin = (a: number, b: number, k: number) => -smax(-a, -b, k)
const lipAt = (side: number, e: number, deg: number) => Math.abs(side) * Math.sin(deg * RAD) - e * Math.cos(deg * RAD)
// side = across the joint, e = away from it into this part, ax = along the axis toward the cheek
const own = (deg: number): F => (side, e, ax) => {
  const lip = lipAt(side, e, deg), r = Math.hypot(side, e), ck = ax - (CHEEK - GAP), bite = Math.min(R + GAP - r, ck)
  return Math.max(smin(Math.max(lip, bite), smax(r - R, ck, 2.4), 5), bite)
}
const oth = (deg: number): F => (side, e, ax) => {
  const lip = lipAt(side, e, deg), r = Math.hypot(side, e), ck = CHEEK - ax, bite = Math.min(R + GAP - r, ck)
  return Math.max(smin(smax(lip, bite, 2), smax(ck, r - R, 2), 5), bite, Math.min(lip, r - R))
}
const root = (g: (t: number) => number, a: number, b: number) => { for (let i = 0; i < 30; i++) { const m = (a + b) / 2; if (g(m) > 0) a = m; else b = m } return (a + b) / 2 }
// outline of f < -q in the layer at ax. A bite: columns, everything above the lower edge. A round part: rays from a point inside
const BOX = 50, TOP = 110
function outline(f: F, ax: number, q: number, round: boolean): [number, number][] {
  const g = (s: number, e: number) => f(s, e, ax) + q
  const pts: [number, number][] = []
  if (round) {
    for (let i = 0; i <= 360; i++) { const t = (-90 + i / 2) * RAD, c = Math.cos(t), n = Math.sin(t); let r = 0; while (g(r * c, 16 + r * n) < 0 && r * c < BOX && 16 + r * n < TOP) r += 0.25
      if (r * c >= BOX) { pts.push([BOX, 16 + BOX * n / c]); break }
      const z = root(v => -g(v * c, 16 + v * n), Math.max(r - 0.25, 0), r); pts.push([z * c, 16 + z * n]) }
  } else {
    for (let i = 0; i <= 400; i++) { const s = BOX * i / 400; let e = TOP; while (g(s, e) < 0 && e > -BOX) e -= 0.25; const z = root(v => -g(s, v), e + 0.25, e); pts.push([s, z]) }
  }
  return pts
}
// fewer points, the same ones in all rings of a body: drop what lies closer than tol to the line everywhere
function thin(rs: [number, number][][], tol: number, i0 = 0, i1 = rs[0].length - 1): number[] {
  let m = 0, k = 0
  for (const p of rs) { const a = p[i0], b = p[i1], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
    for (let i = i0 + 1; i < i1; i++) { const c = p[i], d = Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / l; if (d > m) { m = d; k = i } } }
  return m < tol ? [i0, i1] : [...thin(rs, tol, i0, k).slice(0, -1), ...thin(rs, tol, k, i1)]
}
const n2 = (v: number) => { const s = v.toFixed(2).replace("-0.00", "0.00"); return s }
// w = height of the axis, up = 1 when the part lies above the joint. A ring = [place, depth of the cut there, where the shape is read]
function sets(name: string, f: F, w: number, up: number, kind: "own" | "oth", rear?: [number, number, number][]): string {
  const body = (round: boolean, rings: [number, number, number][]) => {
    const hs = rings.map(([, q, ax]) => outline(f, ax, q, round)), n = Math.max(...hs.map(h => h.length)); for (const h of hs) { const k = n - h.length, e = h.pop()!, b = h[h.length - 1]; for (let i = 1; i <= k + 1; i++) h.push([b[0] + (e[0] - b[0]) * i / (k + 1), b[1] + (e[1] - b[1]) * i / (k + 1)]) }
    const keep = thin(hs, 0.02)
    return `#[${rings.map(([at], i) => { const h = keep.map(k => hs[i][k])
      const full = [...h, [BOX, TOP], [-BOX, TOP], ...h.slice(h[0][0] < 1e-6 ? 1 : 0).reverse().map(([s, e]) => [-s, e])]
      return `#[${n2(at)} #[${full.map(([s, e]) => `${n2(s)} ${n2(w + up * e)}`).join(" ")}]]` }).join("\n")}]`
  }
  if (rear) return `[pub let ${name} ${body(kind === "oth", rear)}]\n`
  return `[pub let ${name} #[\n${LEVELS.map(q => {
    if (kind === "own") { const c = CHEEK - GAP - q, k = q === 1.8 ? 0 : 1
      return `#[${body(true, [[-60, q, 0], ...[2.4, 1.6, 1, 0.5, 0.2, 0.01].map(d => [c - d * k - (1 - k) * d / 100, q, c - d * k - (1 - k) * d / 100] as [number, number, number])])}\n${body(false, [[c - 1, q + 0.1, 50], [c - 0.05, q + 0.1, 50], ...[0.01, 0.6, 1.5, 3, 5].map(d => [c + d, q, c + d] as [number, number, number]), [60, q, 50]])}]` }
    const c = CHEEK + q
    return `#[${body(false, [[-60, q, 0], ...[5, 3, 1.5, 0.6, 0.01].map(d => [c - d, q, c - d] as [number, number, number])  , [c + 0.05, q + 0.1, 0], [c + 1, q + 0.1, 0]])}\n${body(true, [...[0.01, 0.2, 0.5, 1, 2].map(d => [c + d, q, c + d] as [number, number, number]), [60, q, 50]])}]`
  }).join("\n")}]]\n`
}
// from the skin inward: how deep the edge is taken back at x
const soft = (x: number): [number, number, number][] => [[-60, 2.4, 50], [-36.2, 2.4, 50], [-35.7, 1.5, 50], [-35.2, 0.85, 50], [-34.7, 0.4, 50], [-34.2, 0.1, 50], [-33.9, 0, 50], [x, 0, 50]]
writeFileSync(new URL("skin/wrist_cuts.loon", import.meta.url), "; the wrist's cuts at both joints, written by full/arm/cover/cuts.ts. Nine sets each, a set = two bodies as rings #[place #[points]]\n" +
  sets("OWN6", own(18), W6, 1, "own") + sets("OTH6", oth(18), W6, -1, "oth") + sets("OWN7", own(38), W7, 1, "own") + sets("OTH7", oth(38), W7, -1, "oth") +
  sets("REAR-OWN", own(38), W7, 1, "own", soft(-32.5)) + sets("REAR-OTH", oth(38), W7, -1, "oth", soft(-33.5)))
