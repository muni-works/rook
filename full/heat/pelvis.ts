// Heat in rook's hips and pelvis, by calculation. Nothing here is measured. Run: node full/heat/pelvis.ts
// One side of the robot, a chain of lumps. Loss of a motor from the maker's figures, W = 0.0708 x torque^2 (average, rms).
const K_AL = 0.167, K_AL7 = 0.13, K_AIR = 0.028; // W/(mm K), W/(m K) for air
type Case = { name: string; tau: [number, number, number]; paste: boolean; slot: boolean; fan: number };

const ring = Math.PI * (60 ** 2 - 50 ** 2) - 10 * Math.PI * 2.25 ** 2; // motor's front on its ring, mm2
const seat = 2 * Math.PI * 60.3 * 11; // ring in the tube, mm2
// paste: 0.1 thick at 1 W/(m K). dry: bolted flat aluminum, 3000 W/(m2 K); the ring's seat dry is 0.05 of air
const face = (paste: boolean) => (paste ? (ring * 1e-3) / 0.1 : ring * 3e-3);
const fit = (paste: boolean) => (paste ? (seat * 1e-3) / 0.1 : (seat * K_AIR * 1e-3) / 0.05);
const series = (...g: number[]) => 1 / g.reduce((s, x) => s + 1 / x, 0);

const run = ({ tau, paste, slot, fan }: Case) => {
  // lumps: name, J/K, W, bare surface to the air inside in m2
  const back = Math.PI * 0.055 ** 2;
  const N: [string, number, number, number][] = [
    ["forward/back motor", 1000, tau[0], slot ? back : back / 2],
    ["pelvis tube, half", 280, 0, 0.026],
    ["hip arm and turn motor", 1350, tau[2], 0.05],
    ["sideways motor and bracket", 1330, tau[1], 0.03],
    ["thigh head and tube", 900, 0, 0.05],
    ["saddles, holder, waist motor, half", 420, 0, 0.02],
    ["air inside", 20, 0, 0],
  ];
  const cap = N.map(n => n[1]), W = N.map(n => (n[2] ? 0.0708 * n[2] ** 2 : 0));
  const bearing = 2; // greased ball bearing of this size, a guess: 1 to 3 W/K
  const tubeWay = (K_AL * 200 * 3.175) / 35; // from the ring to the saddles
  const fingers = (K_AL7 * 2 * 26 * 2.8) / 45; // up the holder
  const links: [number, number, number][] = [
    [0, 1, series(face(paste), fit(paste))],
    [0, 2, series(face(paste), bearing)],
    [2, 3, bearing],
    [3, 4, bearing],
    [1, 5, series(tubeWay, fingers)],
    ...N.slice(0, 6).map((n, i) => [i, 6, (fan ? 20 : 8) * n[3]] as [number, number, number]),
  ];
  // air to the room: 3 mm of air at most places, 2.5 of plastic, 10 W/(m2 K) outside, 0.11 m2 per side
  const out = 0.11 / (1 / 8 + 0.0025 / 0.2 + 1 / 10) + (fan / 2) * 1.15; // fan in litres per second for both sides
  const T = N.map(() => 25), dt = 0.5;
  let t75 = 0;
  for (let t = 0; t < 4 * 3600; t += dt) {
    const Q = W.slice();
    for (const [a, b, g] of links) { const q = g * (T[a] - T[b]); Q[a] -= q; Q[b] += q; }
    Q[6] -= out * (T[6] - 25);
    Q.forEach((q, i) => (T[i] += (q * dt) / cap[i]));
    if (!t75 && Math.max(...T.slice(0, 6)) >= 75) t75 = t / 60;
  }
  return { t75, T, drop: W[0] / face(paste), first: N[T.indexOf(Math.max(...T))][0] };
};

const slow: [number, number, number] = [28, 29, 18], quick: [number, number, number] = [42, 30, 26];
const cases: Case[] = [["0.4 m/s", slow], ["0.55 m/s", quick]].flatMap(([n, tau]) => [
  { name: `${n}, dry`, tau, paste: false, slot: false, fan: 0 },
  { name: `${n}, paste`, tau, paste: true, slot: false, fan: 0 },
  { name: `${n}, paste, slot`, tau, paste: true, slot: true, fan: 0 },
  { name: `${n}, paste, slot, 5 l/s of air`, tau, paste: true, slot: true, fan: 5 },
] as Case[]);
console.log("| | Minutes to 75 degrees | First | Motor over its ring, degrees |\n|---|---:|---|---:|");
for (const c of cases) { const r = run(c); console.log(`| ${c.name} | ${r.t75 ? r.t75.toFixed(0) : "never"} | ${r.first} | ${r.drop.toFixed(1)} |`); }
if (process.argv[2]) for (const c of cases) console.log(c.name, run(c).T.map(x => x.toFixed(0)).join(" "));
