import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { place, readBack, readParts, type Drawings, type Names } from "./turns.ts";

const json = (file: string) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const names: Names = { pads: {}, like: {}, either: {}, stripe: {} };
// Three legs like a SOT-23. KiCad: pad 1 top left. JLC: pad 1 bottom right, so half a turn away.
const drawings: Drawings = { C1: { title: "SOT-23", pads: [["1", 1, -1, 0.5, 0.5], ["2", 1, 1, 0.5, 0.5], ["3", -1, 0, 0.5, 0.5]] } };
const board = (side: string, angle: number) => {
  // KiCad mirrors a part on the bottom from top to bottom in its file, y points down
  const y = side === "F.Cu" ? 1 : -1;
  const pad = (n: string, px: number, py: number) => `(pad "${n}" smd rect (at ${px} ${py * y} ${angle}) (size 0.5 0.5) (layers "${side}"))`;
  return readParts(`(kicad_pcb (footprint "lib:SOT-23" (layer "${side}") (at 20 30 ${angle}) (property "Reference" "Q1") (property "Value" "x") (attr smd) ${pad("1", -1, -1)} ${pad("2", -1, 1)} ${pad("3", 1, 0)}))`);
};

test("the turn counts from JLC's drawing, on the bottom seen from below", () => {
  for (const [side, angle, turn] of [["F.Cu", 0, 180], ["F.Cu", 90, 270], ["B.Cu", 0, 0], ["B.Cu", 90, 270], ["B.Cu", 270, 90]] as const) {
    const parts = board(side, angle);
    const at = place(parts[0], "C1", drawings, names);
    assert.deepEqual([at.turn, +at.x.toFixed(6), +at.y.toFixed(6)], [turn, 20, -30], `${side} ${angle}`);
    assert.deepEqual(readBack([at], parts, () => "C1", drawings, names), []);
  }
});
test("the read-back finds a wrong turn, a wrong place and a wrong side", () => {
  for (const side of ["F.Cu", "B.Cu"]) {
    const parts = board(side, 90);
    const at = place(parts[0], "C1", drawings, names);
    for (const wrong of [{ turn: (at.turn + 180) % 360 }, { turn: (at.turn + 90) % 360 }, { x: at.x + 0.5 }, { bottom: !at.bottom }])
      assert.notEqual(readBack([{ ...at, ...wrong }], parts, () => "C1", drawings, names).length, 0, JSON.stringify(wrong));
  }
});
const diode = readParts('(kicad_pcb (footprint "lib:D_SMC" (layer "F.Cu") (at 0 0) (property "Reference" "D1") (attr smd) (pad "1" smd rect (at -3 0) (size 2 3) (layers "F.Cu")) (pad "2" smd rect (at 3 0) (size 2 3) (layers "F.Cu"))))')[0];
const pads = [["1", 3, 0, 2, 3], ["2", -3, 0, 2, 3]] as Drawings[string]["pads"];
test("a diode JLC numbers the other way round stops, until its pads are named", () => {
  assert.throws(() => place(diode, "C2", { C2: { title: "SMC", cathode: "2", pads } }, names), /cathode/);
  assert.equal(place(diode, "C2", { C2: { title: "SMC", cathode: "2", pads } }, { ...names, pads: { C2: { 1: ["2"], 2: ["1"] } } }).turn, 0);
  assert.throws(() => place(diode, "C2", { C2: { title: "SMC", pads } }, names), /stripe/);
});
test("a part without a drawing stops", () => assert.throws(() => place(diode, "C9", drawings, names), /no drawing/));

// The finished list of the board in the repo, read back.
test("nerv's placement list lies on its pads", () => {
  const parts = readParts(readFileSync(new URL("../../electronics/nerv/nerv.kicad_pcb", import.meta.url), "utf8"));
  const table = (file: string) => readFileSync(new URL(`../../electronics/nerv/fab/${file}`, import.meta.url), "utf8").trim().split("\n").slice(1).map((l) => l.match(/("[^"]*"|[^,]+)/g)!.map((x) => x.replaceAll('"', "")));
  const codes = new Map(table("nerv_bom.csv").flatMap((l) => l[1].split(",").map((ref) => [ref, /^C\d+$/.test(l[6]) ? l[6] : l[5]] as const)));
  const list = table("nerv_cpl.csv").map(([ref, x, y, side, turn]) => ({ ref, x: parseFloat(x), y: parseFloat(y), bottom: side === "Bottom", turn: +turn }));
  assert.equal(list.length, codes.size);
  assert.deepEqual(readBack(list, parts, (ref) => codes.get(ref)!, json("drawings.json"), json("names.json")), []);
});
