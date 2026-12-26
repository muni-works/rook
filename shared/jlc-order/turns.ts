// How JLCPCB has to turn each part. KiCad's angles don't fit: JLC counts from its own drawing of a part, and sees the bottom from below.
// So JLC's drawing is laid over our pads, pad by pad. No table of corrections by package name.
import { parseSexp } from "../copper-check/copper.ts";

type Sexp = string | Sexp[];
/** Middle and size in mm, y up. */
export type Pad = { name: string; x: number; y: number; w: number; h: number };
export type Part = { ref: string; value: string; footprint: string; fitted: boolean; bottom: boolean; x: number; y: number; angle: number; pads: Pad[] };
/** JLC's drawing, measured from the middle of all its pads. `cathode`: the pad its symbol calls K or C. */
export type Drawing = { title: string; cathode?: string; pads: [name: string, x: number, y: number, w: number, h: number][] };
export type Drawings = Record<string, Drawing>;
export type Names = {
  /** Our pad -> JLC's pads, for the drawings that number them differently. */
  pads: Record<string, Record<string, string[]>>;
  /** Parts without a drawing: taken like this other part in the same package. Look at them in JLC's preview. */
  like: Record<string, { as: string; why: string }>;
  /** Parts without a drawing or a stand-in that fit either way round, with the reason. */
  either: Record<string, string>;
  /** Drawings of diodes whose symbol doesn't name the cathode, looked at by hand: the pad at the stripe, or "both" for a two-way clamp. */
  stripe: Record<string, string>;
};
export type Place = { ref: string; x: number; y: number; bottom: boolean; turn: number };

const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
const args = (s: Sexp, name: string) => (lists(s, name)[0] ?? []).slice(1) as string[];
const spin = (x: number, y: number, degrees: number) => {
  const [c, s] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
  return { x: x * c - y * s, y: x * s + y * c };
};

/** Parts of a KiCad board, y turned to point up. */
export const readParts = (text: string): Part[] =>
  lists(parseSexp(text)[0], "footprint").map((f) => {
    const [x, y, angle = 0] = args(f, "at").map(Number);
    const property = (name: string) => (lists(f, "property").find((p) => p[1] === name)?.[2] ?? "") as string;
    const attr = args(f, "attr");
    const pads = lists(f, "pad").filter((p) => p[2] !== "np_thru_hole" && args(p, "layers").some((l) => l.endsWith("Cu"))).map((p) => {
      const [px, py, pa = 0] = args(p, "at").map(Number);
      const [w, h] = args(p, "size").map(Number);
      const at = spin(px, -py, angle);
      const [c, s] = [Math.abs(Math.cos((pa * Math.PI) / 180)), Math.abs(Math.sin((pa * Math.PI) / 180))];
      return { name: p[1] as string, x: x + at.x, y: -y + at.y, w: w * c + h * s, h: w * s + h * c };
    });
    return { ref: property("Reference"), value: property("Value"), footprint: (f[1] as string).replace(/^.*:/, ""), fitted: !attr.includes("exclude_from_bom") && !attr.includes("dnp"), bottom: args(f, "layer")[0] === "B.Cu", x, y: -y, angle, pads };
  });

export const drawingOf = (lcsc: string, drawings: Drawings, names: Names) => {
  const id = names.like[lcsc]?.as ?? lcsc;
  const drawing = drawings[id];
  const theirs = (pad: string) => names.pads[id]?.[pad] ?? [pad];
  // Pads without a name only count if names.json says what they are, like the hold-down pins of a plug.
  return drawing && { id, drawing, theirs, ours: (part: Part) => part.pads.filter((p) => p.name || names.pads[id]?.[""]) };
};

/** Turn and middle for the placement list. The turn is the one at which JLC's pads lie best on ours, seen from the part's own side. */
export const place = (part: Part, lcsc: string, drawings: Drawings, names: Names): Place => {
  const seen = (((part.bottom ? 180 - part.angle : part.angle) % 360) + 360) % 360;
  const found = drawingOf(lcsc, drawings, names);
  if (!found && names.either[lcsc]) {
    const middle = (at: "x" | "y") => part.pads.reduce((n, p) => n + p[at], 0) / part.pads.length;
    return { ref: part.ref, x: middle("x"), y: middle("y"), bottom: part.bottom, turn: seen };
  }
  if (!found) throw new Error(`${part.ref}: no drawing for ${lcsc}. Run fetch.ts, or name a part in the same package under "like" in names.json`);
  const { drawing, theirs, id } = found;
  const ours = found.ours(part);
  if (/^D_/.test(part.footprint)) {
    const cathode = drawing.cathode ?? names.stripe[id];
    if (!cathode) throw new Error(`${part.ref}: JLC's drawing ${id} doesn't say where the cathode is. Look at its stripe and put the pad under "stripe" in names.json`);
    if (cathode !== "both" && !theirs("1").includes(cathode)) throw new Error(`${part.ref}: our pad 1 is the cathode, on JLC's drawing ${id} it's pad ${cathode}`);
  }
  const side = part.bottom ? -1 : 1;
  const fit = [0, 90, 180, 270].map((step) => {
    const turn = (seen + step) % 360;
    const moves = ours.flatMap((p) => {
      const near = drawing.pads.filter(([n]) => theirs(p.name).includes(n)).map(([, x, y, w, h]) => {
        const at = spin(x, y, turn);
        const flat = Math.round(turn / 90) % 2 ? [h, w] : [w, h];
        return { x: p.x - part.x - side * at.x, y: p.y - part.y - at.y, alike: Math.abs(flat[0] - p.w) < 0.6 && Math.abs(flat[1] - p.h) < 0.6 };
      }).sort((a, b) => Math.hypot(a.x, a.y) - Math.hypot(b.x, b.y));
      return near.slice(0, 1);
    });
    if (!moves.length) throw new Error(`${part.ref}: none of its pads is on JLC's drawing ${id}`);
    // Large pads are often drawn longer on one side, so the middle comes from the pads of about the same size.
    const good = moves.some((m) => m.alike) ? moves.filter((m) => m.alike) : moves;
    const mean = (of: (m: { x: number; y: number }) => number) => good.reduce((n, m) => n + of(m), 0) / good.length;
    const [dx, dy] = [mean((m) => m.x), mean((m) => m.y)];
    return { turn, dx, dy, off: moves.reduce((n, m) => n + Math.hypot(m.x - dx, m.y - dy), 0) / moves.length };
  }).sort((a, b) => a.off - b.off)[0];
  return { ref: part.ref, x: part.x + fit.dx, y: part.y + fit.dy, bottom: part.bottom, turn: Math.round(fit.turn * 1000) / 1000 % 360 };
};

/** The way back: JLC's drawing put where the finished list says. Every pad of ours needs its JLC pad on it, every JLC pad has to overlap one of ours. */
export const readBack = (list: Place[], parts: Part[], lcsc: (ref: string) => string, drawings: Drawings, names: Names): string[] =>
  list.flatMap((row) => {
    const part = parts.find((p) => p.ref === row.ref);
    const found = part && drawingOf(lcsc(row.ref), drawings, names);
    if (part && !found && names.either[lcsc(row.ref)]) return [];
    if (!part || !found) return [`${row.ref}: not on the board, or no drawing`];
    if (part.bottom !== row.bottom) return [`${row.ref}: on the wrong side`];
    const quarter = Math.round(row.turn / 90) % 2 === 1;
    const laid = found.drawing.pads.map(([name, x, y, w, h]) => {
      const at = spin(x, y, row.turn);
      return { name, x: row.x + (row.bottom ? -at.x : at.x), y: row.y + at.y, w: quarter ? h : w, h: quarter ? w : h };
    });
    // The middle of one lies on the other
    const on = (a: Pad, b: Pad) => Math.abs(a.x - b.x) < b.w / 2 && Math.abs(a.y - b.y) < b.h / 2;
    const touch = (a: Pad, b: Pad) => on(a, b) || on(b, a);
    // The way round: they overlap. Of a pad with its own shape KiCad only gives the core's size.
    const meet = (a: Pad, b: Pad) => Math.abs(a.x - b.x) < (a.w + b.w) / 2 && Math.abs(a.y - b.y) < (a.h + b.h) / 2;
    return [
      ...found.ours(part).filter((p) => !laid.some((l) => found.theirs(p.name).includes(l.name) && touch(p, l))).map((p) => `${row.ref}: JLC's pad isn't on our pad ${p.name}`),
      ...laid.filter((l) => !found.ours(part).some((p) => found.theirs(p.name).includes(l.name) && meet(p, l))).map((l) => `${row.ref}: JLC's pad ${l.name} lies beside ours`),
    ];
  });

/** JLC's answer for one part -> drawing. Its units are 0.254 mm, y down. */
export const readDrawing = (answer: any): Drawing | undefined => {
  if (!answer?.success) return undefined;
  const pads = (answer.result.packageDetail.dataStr.shape as string[]).filter((s) => s.startsWith("PAD~")).map((s) => {
    const f = s.split("~");
    const corners = f[10] && (f[1] === "RECT" || f[1] === "POLYGON") ? f[10].trim().split(/\s+/).map(Number) : [];
    const size = (from: number) => { const v = corners.filter((_, i) => i % 2 === from); return Math.max(...v) - Math.min(...v); };
    const lying = Math.round(Number(f[11] || 0)) % 180 === 90;
    const [w, h] = corners.length ? [size(0), size(1)] : lying ? [+f[5], +f[4]] : [+f[4], +f[5]];
    return { name: f[8], x: +f[2] * 0.254, y: -f[3] * 0.254, w: w * 0.254, h: h * 0.254 };
  });
  const middle = (at: "x" | "y", size: "w" | "h") => (Math.min(...pads.map((p) => p[at] - p[size] / 2)) + Math.max(...pads.map((p) => p[at] + p[size] / 2))) / 2;
  const [mx, my] = [middle("x", "w"), middle("y", "h")];
  const round = (v: number) => Math.round(v * 1000) / 1000 + 0;
  const pins = (answer.result.dataStr.shape as string[]).filter((s) => s.startsWith("P~")).map((s) => s.split("^^")).map((s) => ({ name: s[3]?.split("~")[4], pad: s[4]?.split("~")[4] }));
  const cathode = pads.length <= 3 ? pins.find((p) => p.name === "K" || p.name === "C")?.pad : undefined;
  return { title: answer.result.packageDetail.title, ...(cathode && { cathode }), pads: pads.map((p) => [p.name, round(p.x - mx), round(p.y - my), round(p.w), round(p.h)]) };
};
