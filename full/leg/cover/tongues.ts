// straight tongues for the lids: outlines #[x z] just inside the shell's edge, front and rear, 1.2 thick, 0.15 of air. Straight, because the shell curves in toward its edge and a tongue following the curve would hook. Run by skins.sh
import { readFileSync, writeFileSync } from 'node:fs'
const dir = new URL('skin/', import.meta.url)
type Row = [number, number, number]   // z, x rear, x front
// where the skin crosses y
const edge = (file: string, y: number): Row[] => readFileSync(new URL(file, dir), 'utf8').split('\n').filter(l => /^#\[\d/.test(l)).flatMap((l): Row[] => {
  const [z, ...v] = l.match(/-?\d+\.\d+/g)!.map(Number)
  const x = v.flatMap((_, i) => { if (i % 2) return []; const j = (i + 2) % v.length, a = v[i + 1], b = v[j + 1]; return (a - y) * (b - y) <= 0 && a !== b ? [v[i] + (y - a) / (b - a) * (v[j] - v[i])] : [] })
  return x.length < 2 ? [] : [[z, Math.min(...x), Math.max(...x)]]
})
const at = (rows: Row[], z: number, k: 1 | 2) => { const i = Math.max(1, rows.findIndex(r => r[0] >= z)), [a, b] = [rows[i - 1], rows[i]]; return a[k] + (z - a[0]) / (b[0] - a[0]) * (b[k] - a[k]) }
const tongue = (name: string, file: string, y: number, side: 'front' | 'rear', z0: number, z1: number, slide: number) => {
  const rows = edge(file, y), zs = Array.from({ length: 13 }, (_, i) => z0 + (z1 - z0) * i / 12), k = side === 'front' ? 2 : 1, s = side === 'front' ? 1 : -1
  // the lid goes on `slide` too high or too low: the tongue has to fit there too
  const x = (z: number) => s * Math.min(...[0, 1, 2, 3, 4, 5].map(i => s * at(rows, z + slide * i / 5, k)))
  const p = [...zs.map(z => [x(z) - s * 0.15, z]), ...zs.map(z => [x(z) - s * 1.35, z]).reverse()]
  return `[pub let ${name} #[${p.map(q => `#[${q[0].toFixed(2)} ${q[1].toFixed(2)}]`).join(' ')}]]\n`
}
writeFileSync(new URL('tongues.loon', dir), "; outlines of the lids' straight tongues, written by tongues.ts from the ring files. #[x z]\n" +
  tongue('THIGH-F1', 'thigh_in.loon', -33.9, 'front', 556, 586, 5) + tongue('THIGH-F2', 'thigh_in.loon', -33.9, 'front', 645, 685, 5) + tongue('THIGH-F3', 'thigh_in.loon', -33.9, 'front', 740, 770, 5) +
  tongue('THIGH-R', 'thigh_in.loon', -20.9, 'rear', 648, 688, 5) +
  tongue('SHIN-F', 'shin_in.loon', -28.9, 'front', 238, 268, -7) + tongue('SHIN-F2', 'shin_in.loon', -28.9, 'front', 129, 142, -7) + tongue('SHIN-R', 'shin_in.loon', -28.9, 'rear', 238, 268, -7))
