// Gets JLC's drawings for part numbers that aren't in drawings.json yet, from its public library. Sends nothing but the part number.
//   node shared/jlc-order/fetch.ts board.parts.json...
import { readFileSync, writeFileSync } from "node:fs";
import { readDrawing, type Drawings, type Names } from "./turns.ts";

const file = new URL("drawings.json", import.meta.url);
const drawings: Drawings = JSON.parse(readFileSync(file, "utf8"));
const names: Names = JSON.parse(readFileSync(new URL("names.json", import.meta.url), "utf8"));
const wanted = [...process.argv.slice(2).flatMap((p) => JSON.parse(readFileSync(p, "utf8")).map((x: { lcsc: string }) => x.lcsc) as string[]), ...Object.values(names.like).map((l) => l.as)];
const missing = [...new Set(wanted)].filter((c) => /^C\d+$/.test(c) && !drawings[c] && !names.like[c] && !names.either[c]);
const none: string[] = [];
for (const c of missing) {
  const answer = await fetch(`https://easyeda.com/api/products/${c}/components?version=6.4.19.5`, { signal: AbortSignal.timeout(20_000) }).then((r) => r.json()).catch(() => undefined);
  const drawing = readDrawing(answer);
  if (drawing) drawings[c] = drawing;
  else none.push(answer ? `${c}: JLC has no drawing` : `${c}: no answer, try again later`);
  await new Promise((r) => setTimeout(r, 700));
}
const sorted = Object.keys(drawings).sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
writeFileSync(file, `{\n${sorted.map((c) => ` ${JSON.stringify(c)}: ${JSON.stringify(drawings[c])}`).join(",\n")}\n}\n`);
console.log(`${missing.length - none.length} new, ${sorted.length} drawings${none.length ? `\n${none.join("\n")}` : ""}`);
process.exit(none.length ? 1 : 0);
