// rook full's leg motors over a day: 30 minutes of slow walking, 45 standing on the charging pad, again and again. By calculation, nothing measured. Run: node full/heat/cycle.ts
// One side of the robot as lumps. Areas from the covers' meshes, torques from the walking simulation, loss from the maker's figures.
type Set = { name: string; gel: boolean; fan: number }; // fan: litres per second and leg
const SKIN = 0.0025 / 0.2, OUT = 10; // cover 2.5 of plastic; outside, still air and radiation, W/(m2 K)
const cover = (area: number, inside: number) => area / (1 / inside + SKIN + 1 / OUT);
const loss = (t: number) => 0.0708 * t * t;
const E = (k: string, d: number) => +(process.env[k] ?? d);
const TW = E('TORQUE', 1), FILM = E('FILM', 20), SPREAD = E('SPREAD', 1); // torque x this; film where the air passes; metal ways x this
export const run = ({ gel, fan }: Set, room: number, walk = 30, rest = 45, days = 12) => {
  // lump: J/K, W walking, W standing (knees 7 degrees), cover beside it m2, touching it: air gap inside or gel, W/(m2 K)
  const near = gel ? 150 : 9; // gel 3 to 5 thick at 1.5 W/(m K) and more; else 4 mm of air and radiation
  const N: [string, number, number, number, number, number][] = [
    ["hip forward/back motor", 1000, loss(28), 1, 0, 0],
    ["pelvis tube, half", 280, 0, 0, 0.045, 0.6],
    ["hip turn motor and arm", 1350, loss(18), 0, 0.055, 0.7],
    ["hip sideways motor", 1330, loss(29), 1, 0.05, 0.7],
    ["thigh metal", 900, 0, 0, 0.13, 0.35],
    ["knee motors", 2300, loss(53) / 2, 1, 0.05, 0.7],
    ["shin metal, ankle motors", 1900, 2 * 0.02 * 25 ** 2 / 2, 6, 0.16, 0.35],
    ["waist metal, half", 420, 0, 0, 0.022, 0.3],
  ];
  // metal ways, W/K: pasted joints, ball bearings about 2 (guess), tubes and plates by length
  const L: [number, number, number][] = [[0, 1, 8], [0, 2, 1.6], [2, 3, 1.7], [3, 4, 1.7], [4, 5, 1.2], [5, 6, 2.5], [1, 7, 0.9]];
  // share of a cover's inside that metal comes near enough to for gel
  const wall = N.map(n => (n[4] ? cover(n[4] * (gel ? n[5] : 1), gel ? near : 9) + (gel ? cover(n[4] * (1 - n[5]), 5) : 0) : 0));
  // air: in at waist and hip seams, past the hips, down the thigh tube, past the knee, out at the knee's rear seam. Film 20 W/(m2 K) on the bare metal beside the way
  const way: [number, number][] = [[7, 0.02], [1, 0.02], [0, 0.012], [2, 0.03], [3, 0.03], [4, 0.05], [5, 0.045]];
  const T = N.map(() => room), dt = 1, peak = N.map(() => 0), end: number[][] = []; let first = 0;
  for (let c = 0; c < days; c++) { const p = N.map(() => 0);
    for (let t = 0; t < (walk + rest) * 60; t += dt) {
      const on = t < walk * 60, Q = N.map(n => (on ? n[2] * TW * TW : n[3]));
      for (const [a, b, g] of L) { const q = g * SPREAD * (T[a] - T[b]); Q[a] -= q; Q[b] += q; }
      N.forEach((_, i) => { Q[i] -= wall[i] * (T[i] - room); });
      if (fan) { let air = room; const C = 1.15 * fan; for (const [i, a] of way) { const q = C * (T[i] - air) * (1 - Math.exp(-FILM * a / C)); Q[i] -= q; air += q / C; } }
      Q.forEach((q, i) => { T[i] += q * dt / N[i][1]; p[i] = Math.max(p[i], T[i]); });
      if (!first && Math.max(T[0], T[2], T[3], T[5]) >= 75) first = c * (walk + rest) + t / 60;
    }
    end.push(p); }
  return { names: N.map(n => n[0]), peak: end[days - 1], first, end };
};
if (process.argv[1]?.endsWith('cycle.ts')) {
  const sets: Set[] = [{ name: "1. closed cover", gel: false, fan: 0 }, { name: "2. gel to the cover", gel: true, fan: 0 }, ...[2, 3, 4].map(f => ({ name: `3. gel, ${f} l/s per leg`, gel: true, fan: f })), ...[2, 3, 4].map(f => ({ name: `3b. no gel, ${f} l/s per leg`, gel: false, fan: f }))];
  console.log("Hottest housing in the last round, degrees\n\n| | Room | Forward/back | Turn | Sideways | Knee | 75 first after |\n|---|---:|---:|---:|---:|---:|---|");
  for (const s of sets) for (const room of [25, 30]) { const r = run(s, room), f = (i: number) => r.peak[i].toFixed(0); console.log(`| ${s.name} | ${room} | ${f(0)} | ${f(2)} | ${f(3)} | ${f(5)} | ${r.first ? r.first.toFixed(0) + " min" : "never"} |`); }
}
