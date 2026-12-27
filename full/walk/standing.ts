// rook full standing still on both feet: torque and heat of the leg motors, for charging on a floor pad. Simulation only, no motor measured.
// The mini's simulation in its standing mode, scaled like table.ts, 4 runs each, seconds 3 to 6. Run: node standing.ts
process.env.GEO ??= '{"order":"pyr","zp":-0.041,"zr":-0.13,"yr":0.078,"zk":-0.316,"dt":0.01443,"ds":0.01443,"knees":2}'
const { run } = await import('../../mini/walk/new-legs/walk.ts')
const KM = 4.29, DEG = 57.3, HEAT = [.0708, .0708, .0708, .0708 / 2, .02, .02] // W per (N.m)^2 at the joint; the knee has two motors
// h: height of the hips; mid: how far the weight is in front of the ankle; both in the mini's metres
const hs = (process.env.HS ?? '.6,.595,.573').split(',').map(Number), mids = (process.env.MIDS ?? '0,.03').split(',').map(Number)
console.log('| Knee, degrees | Weight in front of the ankle, mm | Up | Forward/back | Turn | Sideways | Knee, both | Ankle, up/down | Ankle, sideways | Heat, both legs, W |\n|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|')
for (const h of hs) for (const mid of mids) {
  const sq = Array(6).fill(0); let c = 0, kn = 0, up = 0
  for (let s = 0; s < 4; s++) {
    const r: any = run({ mode: 'stand', est: 1, play: .25, legs: true, lim: 28, h, g: { mid, fx: 0 }, vlim: 7.6, T: 6, seed: 500 + s } as any)
    if (r.fall !== null) continue
    up++
    for (let k = 3000; k < r.n; k++) for (const i of [0, 1]) { for (let j = 0; j < 6; j++) sq[j] += (r.tqAll[j][2 * k + i] * KM) ** 2; kn += r.kq[2 * k + i] * DEG; c++ }
  }
  const f = sq.map(v => Math.sqrt(v / c)), W = 2 * f.reduce((a, t, j) => a + HEAT[j] * t * t, 0)
  console.log(`| ${(kn / c).toFixed(0)} | ${(mid * 1663.6).toFixed(0)} | ${up} of 4 | ${f.map(v => v.toFixed(1)).join(' | ')} | ${W.toFixed(0)} |`)
}
