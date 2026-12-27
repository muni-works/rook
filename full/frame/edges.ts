// edges.ts -- metal left round every hole and countersink of exported parts, in mm.
//   node full/frame/edges.ts [min=2] part.stl ...
// Finds every round opening in a flat face, walks along its axis and looks outward in 72 directions:
// "rim" = metal between the hole's wall and the next surface, at a part's edge or at another hole. "floor" = metal behind a blind hole.
// A hole that breaks out sideways shows 0. Holes that cross on purpose show 0 too: look at those by hand.
import { readFileSync } from "node:fs";
type V = [number, number, number];
const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], dot = (a: V, b: V) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const add = (a: V, b: V, t: number): V => [a[0] + b[0] * t, a[1] + b[1] * t, a[2] + b[2] * t], unit = (a: V): V => { const l = Math.hypot(...a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };

function read(file: string): V[][] {
  const b = readFileSync(file), n = b.readUInt32LE(80), t: V[][] = [];
  for (let i = 0; i < n; i++) t.push([0, 1, 2].map(k => [0, 4, 8].map(c => b.readFloatLE(84 + i * 50 + 12 + k * 12 + c)) as V));
  return t;
}
type Hole = { c: V; n: V; r: number };
// round openings: corners of a flat face's rim that lie on one circle, at least half of it, with air in the middle
function openings(t: V[][]): Hole[] {
  // flat faces, tilted ones too: big triangles first, then every one whose three corners lie in the face. Slivers have no direction of their own
  const key = (p: V) => p.map(x => Math.round(x * 500)).join(), faces: { n: V; d: number; f: V[][] }[] = [];
  const sized = t.map(q => { const w = cross(sub(q[1], q[0]), sub(q[2], q[0])); return { q, w, a: Math.hypot(...w) }; }).sort((x, y) => y.a - x.a);
  for (const { q, w, a } of sized) {
    const n = unit(w), face = faces.find(e => Math.abs(dot(e.n, q[0]) - e.d) < 0.004 && Math.abs(dot(e.n, q[1]) - e.d) < 0.004 && Math.abs(dot(e.n, q[2]) - e.d) < 0.004 && (a < 1e-3 || dot(e.n, n) > 0.999));
    if (face) face.f.push(q); else if (a > 1e-5) faces.push({ n, d: dot(n, q[0]), f: [q] });
  }
  const out: Hole[] = [];
  for (const { n, f } of faces) {
    const e = new Map<string, [V, V]>();
    for (const q of f) for (let k = 0; k < 3; k++) { const a = q[k], b = q[(k + 1) % 3], back = key(b) + ">" + key(a); if (!e.delete(back)) e.set(key(a) + ">" + key(b), [a, b]); }
    const next = new Map<string, [V, V]>(); for (const s of e.values()) next.set(key(s[0]), s);
    const seen = new Set<string>();
    for (const s of e.values()) {
      if (seen.has(key(s[0]))) continue;
      const loop: V[] = []; let q: [V, V] | undefined = s; while (q && !seen.has(key(q[0]))) { seen.add(key(q[0])); loop.push(q[0]); q = next.get(key(q[1])); }
      const m = loop.length, j = m > 60 ? 4 : 1; if (m < 8) continue;
      for (let i = 0; i < m; i++) { // three points give a circle, count who else is on it
        const [a, b, c] = [loop[i], loop[(i + j) % m], loop[(i + 2 * j) % m]], u = sub(b, a), v = sub(c, a), w = cross(u, v), l = dot(w, w); if (l < 1e-9 || dot(w, n) > 0) continue; // holes run the other way round
        const o = add([0, 0, 0], cross(sub(add([0, 0, 0], v, dot(u, u)), add([0, 0, 0], u, dot(v, v))), w), 1 / (2 * l));
        const r = Math.hypot(...o), ce = add(a, o, 1); if (r > 60) continue;
        const on = loop.filter(p => Math.abs(Math.hypot(...sub(p, ce)) - r) < 0.01).length; if (on < 7 || on < Math.PI * r / Math.hypot(...u) * j) continue;
        if (!out.some(h => Math.hypot(...sub(h.c, ce)) < 0.02 && Math.abs(h.r - r) < 0.02 && dot(h.n, n) > 0.99)) out.push({ c: ce, n, r });
      }
    }
  }
  return out;
}
function rays(t: V[][]) {
  return (o: V, d: V): number[] => { const l: number[] = [];
    for (const q of t) { const a = sub(q[1], q[0]), b = sub(q[2], q[0]), p = cross(d, b), e = dot(a, p); if (Math.abs(e) < 1e-12) continue; const s = sub(o, q[0]), u = dot(s, p) / e; if (u < 0 || u > 1) continue; const g = cross(s, a), v = dot(d, g) / e; if (v < 0 || u + v > 1) continue; const x = dot(b, g) / e; if (x > 1e-6) l.push(x); }
    l.sort((x, y) => x - y); return l.filter((x, i) => !i || x - l[i - 1] > 1e-5); };
}
const args = process.argv.slice(2), min = Number(args.find(a => a.startsWith("min="))?.slice(4) ?? 2); let bad = 0;
for (const file of args.filter(a => !a.includes("="))) {
  const t = read(file), hit = rays(t), hs = openings(t), name = file.split("/").pop()!.replace(".stl", ""), rows: string[] = []; let low = 99;
  for (const h of hs) {
    const u = unit(Math.abs(h.n[0]) < 0.9 ? cross(h.n, [1, 0, 0]) : cross(h.n, [0, 1, 0])), v = cross(h.n, u); let rim = 99, at: V = h.c, deep = 0;
    const dir = [...Array(72).keys()].map(k => { const a = (k * 5 + 1.3) * Math.PI / 180; return add(add([0, 0, 0], u, Math.cos(a)), v, Math.sin(a)); });
    const span = t.map(q => { const a = q.map(p => dot(h.n, p)); return [Math.min(...a) - 1e-6, Math.max(...a) + 1e-6]; });
    const end = hit(add(h.c, h.n, 0.0137), [-h.n[0], -h.n[1], -h.n[2]]); const bottom = end.length ? end[0] : 1e9;
    for (let z = 0.03; z < Math.min(bottom, 60); z += z < 4 ? 0.17 : 0.5) {
      const p = add(h.c, h.n, -z), level = dot(h.n, p), here = rays(t.filter((_, i) => span[i][0] <= level && span[i][1] >= level)), l = dir.map(d => here(p, d)), wall = l.map(x => x.length > 1 && x.length % 2 === 0 ? x[0] : 1e9).sort((a, b) => a - b)[24]; // the hole's own radius here
      if (wall > h.r * 1.05 + 0.1) break; deep = z;                                                   // out of the hole
      l.forEach((x, k) => { const m = x.length < 2 || x[0] > wall * 1.15 + 0.15 ? 0 : x[1] - x[0]; if (m < rim) { rim = m; at = add(p, dir[k], (x[0] ?? wall)); } });
    }
    if (!deep) continue;
    const floor = end.length > 1 ? end[1] - end[0] : 99; low = Math.min(low, rim, floor);
    if (rim < min || floor < min) { bad++; rows.push(`   r ${h.r.toFixed(2)} at ${h.c.map(x => x.toFixed(1))}: rim ${rim.toFixed(2)} at ${at.map(x => x.toFixed(1))}${floor < min ? `, floor ${floor.toFixed(2)}` : ""}`); }
  }
  console.log(`${name}: ${hs.length} openings, least ${low.toFixed(2)}`); if (rows.length) console.log(rows.join("\n"));
}
console.log(bad ? `${bad} under ${min}` : `none under ${min}`);
