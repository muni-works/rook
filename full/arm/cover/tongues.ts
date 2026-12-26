// straight tongues for the lids: outlines #[x z] just inside the shell's edge, front and rear, 1.2 thick, 0.15 of air. Straight, because the shell curves in toward its edge and a tongue following the curve would hook
import { readFileSync, writeFileSync } from 'node:fs'
const dir = new URL('skin/', import.meta.url)
type Row = [number, number, number]   // d, x rear, x front
// where the skin crosses height y
const edge = (file: string, y: number): Row[] => readFileSync(new URL(file, dir), 'utf8').split('\n').filter(l => /^#\[\d/.test(l)).flatMap((l): Row[] => {
  const [d, ...v] = l.match(/-?\d+\.\d+/g)!.map(Number)
  const x = v.flatMap((_, i) => { if (i % 2) return []; const j = (i + 2) % v.length, a = v[i + 1], b = v[j + 1]; return (a - y) * (b - y) <= 0 && a !== b ? [v[i] + (y - a) / (b - a) * (v[j] - v[i])] : [] })
  return x.length < 2 ? [] : [[d, Math.min(...x), Math.max(...x)]]
})
const at = (rows: Row[], d: number, k: 1 | 2) => { const i = Math.max(1, rows.findIndex(r => r[0] >= d)), [a, b] = [rows[i - 1], rows[i]]; return a[k] + (d - a[0]) / (b[0] - a[0]) * (b[k] - a[k]) }
const tongue = (name: string, file: string, y: number, d0: number, d1: number) => {
  const rows = edge(file, y), ds = Array.from({ length: 13 }, (_, i) => d0 + (d1 - d0) * i / 12)
  const side = (k: 1 | 2, s: number) => [...ds.map(d => [at(rows, d, k) - s * 0.15, -d]), ...ds.map(d => [at(rows, d, k) - s * 1.35, -d]).reverse()]
  const text = (n: string, p: number[][]) => `[pub let ${name}-${n} #[${p.map(q => `#[${q[0].toFixed(2)} ${q[1].toFixed(2)}]`).join(' ')}]]\n`
  return text('F', side(2, 1)) + text('R', side(1, -1))
}
writeFileSync(new URL('tongues.loon', dir), "; outlines of the lids' straight tongues, written by tongues.ts from the ring files. #[x z]\n" + tongue('ELBOW', 'elbow_in.loon', -21.9, 357.5, 371) + tongue('LOW', 'low_in.loon', -25.9, 147, 176))
