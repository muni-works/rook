// Parts list and placement list for JLCPCB, from the board KiCad checked and its parts file.
//   node shared/jlc-order/order.ts NAME NAME.parts.json NAME.kicad_pcb pos.csv OUT
// A part is found by its value and its footprint together. Change either one and its entry no longer counts, so an old part number can't stay behind.
// `hand` in the parts file: fitted by hand, so it's in neither list.
import { readFileSync, writeFileSync } from 'node:fs'
import { basename } from 'node:path'
import { place, readBack, readParts, type Drawings, type Names, type Place } from './turns.ts'

type Bought = { value: string; footprint: string; maker: string; mpn: string; lcsc: string; hand?: string }
const [name, bought, pcb, pos, out] = process.argv.slice(2)
if (!out) { console.error('node order.ts NAME NAME.parts.json NAME.kicad_pcb pos.csv OUT'); process.exit(64) }
const json = (file: string) => JSON.parse(readFileSync(new URL(file, import.meta.url), 'utf8'))
const drawings: Drawings = json('drawings.json')
const names: Names = json('names.json')
const parts: Bought[] = JSON.parse(readFileSync(bought, 'utf8'))
const file = basename(bought)
const key = (value: string, footprint: string) => `${value.replace(/ \(.*$/, '')}|${footprint}`
const table = new Map(parts.map((p) => [`${p.value}|${p.footprint}`, p]))
const wrong: string[] = []
if (table.size !== parts.length) wrong.push(`${file}: two entries for the same value and footprint`)

const board = readParts(readFileSync(pcb, 'utf8'))
const lines = new Map<string, Bought & { refs: string[] }>()
const codes = new Map<string, string>()
const hand: string[] = []
const used = new Set<string>()
for (const b of board.filter((b) => b.fitted)) {
  const k = key(b.value, b.footprint)
  const p = table.get(k)
  if (!p || !p.mpn || !p.lcsc) { wrong.push(`${b.ref}: no part number for ${k}`); continue }
  used.add(k)
  if (p.hand) { hand.push(`${b.ref}, ${p.mpn}: ${p.hand}`); continue }
  // One line per part number, also if two values on the board use the same part.
  const line = lines.get(p.mpn) ?? { ...p, refs: [] }
  if (line.footprint !== p.footprint && !/_XT30|^AMASS/.test(p.footprint)) wrong.push(`${p.mpn}: used on two footprints, ${line.footprint} and ${p.footprint}`)
  line.refs.push(b.ref)
  lines.set(p.mpn, line)
  codes.set(b.ref, /^C\d+$/.test(p.lcsc) ? p.lcsc : p.mpn)
}
for (const k of table.keys()) if (!used.has(k)) wrong.push(`${file}: ${k} isn't on the board`)

// KiCad's own list has to name the same parts at the same places. Its angles aren't used.
const kicad = new Map(readFileSync(pos, 'utf8').trim().split('\n').slice(1).map((l) => l.match(/("[^"]*"|[^,]+)/g)!.map((x) => x.replace(/^"|"$/g, ''))).map((p) => [p[0], p]))
const places: Place[] = []
for (const b of board) {
  const k = kicad.get(b.ref)
  if (b.fitted !== !!k) wrong.push(`${b.ref}: in only one of the two lists`)
  if (!k || !codes.has(b.ref)) continue
  if (Math.hypot(+k[3] - b.x, +k[4] - b.y) > 0.001 || (k[6] === 'bottom') !== b.bottom) wrong.push(`${b.ref}: KiCad's list has it elsewhere`)
  try { places.push(place(b, codes.get(b.ref)!, drawings, names)) } catch (e) { wrong.push((e as Error).message) }
}
if (wrong.length) { console.log(wrong.join('\n')); process.exit(1) }

const byRef = (a: string, b: string) => a.localeCompare(b, 'en', { numeric: true })
const cell = (s: string) => (/[",]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s)
const csv = (rows: string[][]) => rows.map((r) => r.map(cell).join(',')).join('\n') + '\n'
const bom = [...lines.values()].map((l) => ({ ...l, refs: l.refs.sort(byRef) })).sort((a, b) => byRef(a.refs[0], b.refs[0]))
writeFileSync(`${out}/${name}_bom.csv`, csv([['Comment', 'Designator', 'Footprint', 'Quantity', 'Manufacturer', 'MPN', 'LCSC Part #'],
  ...bom.map((l) => [l.value, l.refs.join(','), l.footprint, String(l.refs.length), l.maker, l.mpn, l.lcsc])]))
const cpl = `${out}/${name}_cpl.csv`
writeFileSync(cpl, csv([['Designator', 'Mid X', 'Mid Y', 'Layer', 'Rotation'],
  ...places.sort((a, b) => byRef(a.ref, b.ref)).map((p) => [p.ref, `${p.x.toFixed(3)}mm`, `${p.y.toFixed(3)}mm`, p.bottom ? 'Bottom' : 'Top', String(p.turn)])]))

// Read the finished file, not what's in memory
const back: Place[] = readFileSync(cpl, 'utf8').trim().split('\n').slice(1).map((l) => l.split(',')).map(([ref, x, y, side, turn]) => ({ ref, x: parseFloat(x), y: parseFloat(y), bottom: side === 'Bottom', turn: +turn }))
const bad = readBack(back, board, (ref) => codes.get(ref)!, drawings, names)
if (bad.length || back.length !== codes.size) { console.log(bad.join('\n')); console.log(`FAILED: ${back.length} of ${codes.size} parts in the list, ${bad.length} pads off`); process.exit(1) }
console.log(`${places.length} parts, ${bom.length} part numbers, ${places.filter((p) => !p.bottom).length} on top. Read back: every pad under JLC's pad`)
const look = [...codes].filter(([, c]) => names.like[c] || names.either[c]).map(([ref]) => ref).sort(byRef)
if (look.length) console.log(`no JLC drawing of their own, look at them in the preview: ${look.join(', ')}`)
for (const h of hand) console.log(`by hand: ${h}`)
