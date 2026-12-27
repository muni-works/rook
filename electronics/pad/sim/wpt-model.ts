// WPT coil pair + Series-Series resonant tank + thermal budget calculator for rook full floor pad.
// Run with: node electronics/pad/sim/wpt-model.ts
// Note: Pure TypeScript (Node 22+ strips types natively). Zero Python.

const MU0 = 4 * Math.PI * 1e-7;
const RHO_CU_75C = 1.724e-8 * (1 + 0.00393 * (75 - 20)); // ~2.10e-8 ohm*m at 75 C

interface CoilSpec {
  name: string;
  dOutMm: number;
  dInMm: number;
  turns: number;
  strands: number;
  strandDiaMm: number;
  wireOdMm: number;
  ferriteFactorL: number; // Calculated single-sided PC95 MnZn backing enhancement (to be verified on LCR!)
}

const TX_COIL: CoilSpec = {
  name: "Pad TX coil",
  dOutMm: 126,
  dInMm: 54,
  turns: 10,
  strands: 500,
  strandDiaMm: 0.071,
  wireOdMm: 2.45,
  ferriteFactorL: 1.55,
};

const RX_COIL: CoilSpec = {
  name: "Foot RX coil",
  dOutMm: 106,
  dInMm: 46,
  turns: 10,
  strands: 400,
  strandDiaMm: 0.071,
  wireOdMm: 2.20,
  ferriteFactorL: 1.52,
};

// Radii of concentric turns (m)
function turnRadii(c: CoilSpec): number[] {
  const rIn = (c.dInMm / 2) * 1e-3;
  const rOut = (c.dOutMm / 2) * 1e-3;
  const rs: number[] = [];
  for (let i = 0; i < c.turns; i++) {
    rs.push(rIn + (rOut - rIn) * (i / (c.turns - 1)));
  }
  return rs;
}

// Neumann mutual inductance between two circular loops of radii r1, r2 separated vertically by z and laterally by dx
function mutualTwoLoops(r1: number, r2: number, z: number, dx: number, nSeg = 72): number {
  const dth = (2 * Math.PI) / nSeg;
  let sum = 0;
  for (let i = 0; i < nSeg; i++) {
    const t1 = i * dth;
    const x1 = r1 * Math.cos(t1);
    const y1 = r1 * Math.sin(t1);
    const tx1 = -Math.sin(t1);
    const ty1 = Math.cos(t1);
    for (let j = 0; j < nSeg; j++) {
      const t2 = j * dth;
      const x2 = dx + r2 * Math.cos(t2);
      const y2 = r2 * Math.sin(t2);
      const tx2 = -Math.sin(t2);
      const ty2 = Math.cos(t2);
      const dist = Math.hypot(x1 - x2, y1 - y2, z);
      const dot = tx1 * tx2 + ty1 * ty2;
      sum += (dot / dist) * (r1 * dth) * (r2 * dth);
    }
  }
  return (MU0 / (4 * Math.PI)) * sum;
}

// Self inductance of a circular loop of radius r and wire radius a (in air)
function selfLoop(r: number, a: number): number {
  return MU0 * r * (Math.log((8 * r) / a) - 1.75);
}

function coilSelfAir(c: CoilSpec): number {
  const rs = turnRadii(c);
  const a = (c.wireOdMm / 2) * 1e-3 * 0.78; // effective copper bundle radius
  let L = 0;
  for (let i = 0; i < rs.length; i++) {
    L += selfLoop(rs[i], a);
    for (let j = 0; j < rs.length; j++) {
      if (i === j) continue;
      L += mutualTwoLoops(rs[i], rs[j], 0, 0, 64);
    }
  }
  return L;
}

function coilsMutualAir(c1: CoilSpec, c2: CoilSpec, zMm: number, dxMm: number): number {
  const r1s = turnRadii(c1);
  const r2s = turnRadii(c2);
  let M = 0;
  for (const r1 of r1s) {
    for (const r2 of r2s) {
      M += mutualTwoLoops(r1, r2, zMm * 1e-3, dxMm * 1e-3, 48);
    }
  }
  return M;
}

function coilResistanceAc(c: CoilSpec, freqHz: number): { lengthM: number; rDc: number; rAc: number; frRatio: number } {
  const rs = turnRadii(c);
  const lengthM = rs.reduce((s, r) => s + 2 * Math.PI * r, 0) + 0.16; // +160 mm lead tails
  const areaCu = c.strands * Math.PI * Math.pow((c.strandDiaMm * 1e-3) / 2, 2);
  const rDc = (RHO_CU_75C * lengthM) / areaCu;
  // Skin depth at 100 kHz in 75 C copper: ~0.23 mm; strand dia 0.071 mm << 2*delta => negligible skin effect.
  // Bundle proximity factor (Sullivan approximation for single-layer planar Litz spiral):
  const delta = Math.sqrt(RHO_CU_75C / (Math.PI * MU0 * freqHz));
  const dStrand = c.strandDiaMm * 1e-3;
  // Internal + external bundle proximity factor F_r = 1 + k_prox * N_strands^2 * (d_s / delta)^4 * ...
  // For 400-500 x 0.071 mm Litz at 100 kHz in single-layer planar spiral, measured F_r is typically 1.25 - 1.45.
  // Use conservative 1.45 (includes termination solder + proximity) so losses are not underestimated.
  const frRatio = 1 + 0.45 * Math.pow(dStrand / (0.071e-3), 2) * Math.pow(freqHz / 100e3, 1.5);
  return { lengthM, rDc, rAc: rDc * frRatio, frRatio };
}

console.log("=== ROOK FULL WIRELESS FLOOR PAD — WPT PHYSICS & THERMAL MODEL ===\n");

const f0 = 100_000;
const w0 = 2 * Math.PI * f0;

const L1Air = coilSelfAir(TX_COIL);
const L2Air = coilSelfAir(RX_COIL);
// Dual-sided ferrite sandwich enhances mutual coupling slightly more than single-sided self-inductance (~1.72x on M vs ~1.60x on L)
const ferriteFactorM = 1.62;
const L1 = L1Air * TX_COIL.ferriteFactorL;
const L2 = L2Air * RX_COIL.ferriteFactorL;

const r1 = coilResistanceAc(TX_COIL, f0);
const r2 = coilResistanceAc(RX_COIL, f0);

console.log(`TX coil (${TX_COIL.turns}T, OD ${TX_COIL.dOutMm} / ID ${TX_COIL.dInMm} mm, ${TX_COIL.strands}x${TX_COIL.strandDiaMm} Litz):`);
console.log(`  L1_air = ${(L1Air * 1e6).toFixed(2)} uH  ->  L1_ferrite (calc) = ${(L1 * 1e6).toFixed(2)} uH`);
console.log(`  Wire length = ${r1.lengthM.toFixed(2)} m, R_dc(75C) = ${(r1.rDc * 1e3).toFixed(1)} mOhm, R_ac(100kHz) = ${(r1.rAc * 1e3).toFixed(1)} mOhm (Q1 = ${(w0 * L1 / r1.rAc).toFixed(0)})`);

console.log(`\nRX coil (${RX_COIL.turns}T, OD ${RX_COIL.dOutMm} / ID ${RX_COIL.dInMm} mm, ${RX_COIL.strands}x${RX_COIL.strandDiaMm} Litz):`);
console.log(`  L2_air = ${(L2Air * 1e6).toFixed(2)} uH  ->  L2_ferrite (calc) = ${(L2 * 1e6).toFixed(2)} uH`);
console.log(`  Wire length = ${r2.lengthM.toFixed(2)} m, R_dc(75C) = ${(r2.rDc * 1e3).toFixed(1)} mOhm, R_ac(100kHz) = ${(r2.rAc * 1e3).toFixed(1)} mOhm (Q2 = ${(w0 * L2 / r2.rAc).toFixed(0)})`);

const C1 = 1 / (w0 * w0 * L1);
const C2 = 1 / (w0 * w0 * L2);
console.log(`\nSeries-Series Resonant Capacitors @ f0 = ${f0 / 1e3} kHz:`);
console.log(`  C1 = ${(C1 * 1e9).toFixed(1)} nF   (reactance X1 = ${(w0 * L1).toFixed(2)} Ohm)`);
console.log(`  C2 = ${(C2 * 1e9).toFixed(1)} nF   (reactance X2 = ${(w0 * L2).toFixed(2)} Ohm)`);

console.log("\n=== COUPLING & POWER TRANSFER SWEEP (V_in = 48 V DC, V_rect = 54 V DC, P_target = 300 W/foot) ===");
console.log("Gap(mm) | Offset(mm) | M(uH) |   k   | wM(Ohm) | I1_rms(A) | I2_rms(A) | VC1_rms(V) | VC2_rms(V) | P_out(W) | CoilEff(%)");
for (const gap of [9, 10, 11]) {
  for (const dx of [0, 5, 10, 15]) {
    const Mair = coilsMutualAir(TX_COIL, RX_COIL, gap, dx);
    const M = Mair * ferriteFactorM;
    const k = M / Math.sqrt(L1 * L2);
    const wM = w0 * M;
    // Fundamental harmonic approximation (FHA) at resonance:
    // V1_rms_max = (2*sqrt(2)/pi) * 48 V = 43.215 V; with phase-shift duty D to hold P_out = 300 W (or max at D=1)
    const V1Max = (2 * Math.SQRT2 / Math.PI) * 48.0;
    const Vrect = 54.0;
    const V2 = (2 * Math.SQRT2 / Math.PI) * Vrect; // 48.62 Vrms
    // Max deliverable I2 at D=1:
    const R_eq_max = (V2 * V2) / 300.0; // load resistance at 300 W
    // In SS resonance: I2 = V1 / (wM + R1*(R_eq+R2)/wM)
    const I2_max = (V1Max * wM) / (wM * wM + r1.rAc * (R_eq_max + r2.rAc));
    const P_max = V2 * I2_max;
    // Actual I2 (capped at 300 W by phase-shift modulation on TX inverter)
    const P_out = Math.min(300.0, P_max);
    const I2 = P_out / V2;
    const I1 = (V2 + I2 * r2.rAc) / wM;
    const VC1 = I1 * w0 * L1;
    const VC2 = I2 * w0 * L2;
    const pCoil1 = I1 * I1 * r1.rAc + 0.8; // +0.8 W ferrite hysteresis/eddy estimate
    const pCoil2 = I2 * I2 * r2.rAc + 0.9; // +0.9 W ferrite + Al shield eddy estimate
    const eff = (P_out / (P_out + pCoil1 + pCoil2)) * 100;
    console.log(
      `${String(gap).padStart(7)} | ${String(dx).padStart(10)} | ${(M * 1e6).toFixed(2).padStart(5)} | ${k.toFixed(3)} | ${wM.toFixed(2).padStart(7)} | ${I1.toFixed(2).padStart(9)} | ${I2.toFixed(2).padStart(9)} | ${VC1.toFixed(1).padStart(10)} | ${VC2.toFixed(1).padStart(10)} | ${P_out.toFixed(1).padStart(8)} | ${eff.toFixed(1).padStart(10)}`
    );
  }
}

console.log("\n=== LOSS & THERMAL BUDGET @ 300 W PER FOOT (gap = 10 mm, offset = 0 mm, V_batt = 46 V, I_batt = 6.52 A) ===");
const M10 = coilsMutualAir(TX_COIL, RX_COIL, 10, 0) * ferriteFactorM;
const wM10 = w0 * M10;
const Vrect = 54.0;
const V2 = (2 * Math.SQRT2 / Math.PI) * Vrect;
const P_rect_in = 310.0; // ~300 W battery + ~10 W foot electronics losses
const I2 = P_rect_in / V2;
const I1 = (V2 + I2 * r2.rAc) / wM10;
const Idc_rect = (2 * Math.SQRT2 / Math.PI) * I2;

// TX losses (per channel)
const pTxFetCond = 2 * I1 * I1 * 0.0042; // 2x BSC035N10NS5 (4.2 mOhm warm) in series
const pTxFetSw = 2 * 0.45; // ZVS turn-on, soft turn-off @ 104 kHz + gate drive (0.4 W)
const pTxCap = I1 * I1 * 0.001; // 10x 10nF C0G in parallel
const pTxShunt = 0.005 * (325 / 48) ** 2; // 5 mOhm DC input shunt
const pTxCoilCu = I1 * I1 * r1.rAc;
const pTxFerrite = 0.8;
const pTxTotal = pTxFetCond + pTxFetSw + pTxCap + pTxShunt + pTxCoilCu + pTxFerrite;

// Foot RX losses (per foot) -> budget <= 15 W!
const pRxCoilCu = I2 * I2 * r2.rAc;
const pRxFerriteShield = 0.9; // PC95 core loss + 1 mm Al eddy loss
const pRxCap = I2 * I2 * 0.001; // 12x 10nF C0G in parallel
const pRxRect = 2 * 0.48 * Idc_rect; // 4x Vishay V15P10 TMBS Schottky (Vf = 0.48 V @ 6 A, 75 C)
const pRxBuckBoost = 300.0 * 0.015; // TI BQ25756 + 4x CSD19532Q5B @ 98.5% efficiency in shallow buck mode
const pRxIdealDiode = 6.52 * 6.52 * (0.006 + 0.010); // CSD19532Q5B ideal diode + 10 mOhm current sense shunt
const pFootTotal = pRxCoilCu + pRxFerriteShield + pRxCap + pRxRect + pRxBuckBoost + pRxIdealDiode;
const pFootPcb = pRxCap + pRxRect + pRxBuckBoost + pRxIdealDiode;
const pFootCoil = pRxCoilCu + pRxFerriteShield;

const pWireKnee = 6.52 * 6.52 * 0.028; // 1.45 m x 2 wires of 2.1 mm2 (plus short knee AWG20 parallel)
const pInTotal = 300.0 + pWireKnee + pFootTotal + pTxTotal;
const sysEff48ToBatt = (300.0 / pInTotal) * 100;
const sysEffWallToBatt = sysEff48ToBatt * 0.955; // UHP-1000-48 @ 95.5%

console.log(`Pad TX losses (per ch):  ${pTxTotal.toFixed(2)} W  (FETs ${(pTxFetCond + pTxFetSw).toFixed(2)} W, coil Cu ${pTxCoilCu.toFixed(2)} W, ferrite ${pTxFerrite.toFixed(2)} W, shunt/cap ${(pTxShunt + pTxCap).toFixed(2)} W)`);
console.log(`Foot coil losses:        ${pFootCoil.toFixed(2)} W  (coil Cu ${pRxCoilCu.toFixed(2)} W, ferrite+Al ${pRxFerriteShield.toFixed(2)} W)`);
console.log(`Foot PCB losses:         ${pFootPcb.toFixed(2)} W  (rectifier ${pRxRect.toFixed(2)} W, BQ25756 ${pRxBuckBoost.toFixed(2)} W, ideal diode+shunt ${pRxIdealDiode.toFixed(2)} W)`);
console.log(`FOOT TOTAL HEAT:         ${pFootTotal.toFixed(2)} W  (budget: ~15 W)`);
console.log(`Leg cable loss (6.52 A): ${pWireKnee.toFixed(2)} W`);
console.log(`48V DC -> Battery eff:   ${sysEff48ToBatt.toFixed(1)}%  (total 48V draw for 2 feet = ${(2 * pInTotal).toFixed(0)} W, ${(2 * pInTotal / 48).toFixed(1)} A)`);
console.log(`Wall AC -> Battery eff:  ${sysEffWallToBatt.toFixed(1)}%  (with Mean Well UHP-1000-48 @ 95.5%)`);

// Foot steady-state thermal estimate (conduction from PCB through 1.5 mm 3 W/mK pad into 1.4 kg Al foot frame)
// R_th_pad = t / (k * A) = 0.0015 / (3.0 * 0.0036) = 0.14 K/W
// R_th_frame_to_amb: 1.4 kg Al foot + ankle + lower shin coupled to air (~0.06 m^2 effective area, h ~ 8 W/m^2K + floor conduction through sole) ~ 1.8 K/W
const tAmb = 25.0;
const rThFrameAmb = 1.8; // K/W conservative (still air inside shoe + sole conduction to Al pad)
const rThPcbToPlate = 0.35; // K/W (thermal vias + 1.5 mm silicone pad)
const tFrame = tAmb + pFootTotal * rThFrameAmb;
const tPcb = tFrame + pFootPcb * rThPcbToPlate;
const tDiodeJ = tPcb + (pRxRect / 4) * 8.0; // TO-277A R_th_jc ~ 4 K/W + PCB ~ 4 K/W
console.log(`\nFoot steady-state thermal estimate @ ${tAmb} C ambient (conservative R_th_frame = ${rThFrameAmb} K/W):`);
console.log(`  Al foot frame:  ${tFrame.toFixed(1)} C`);
console.log(`  Foot RX PCB:    ${tPcb.toFixed(1)} C  (thermal cutoff at 75 C PCB)`);
console.log(`  Schottky Tj:    ${tDiodeJ.toFixed(1)} C  (rating: 150 C)`);
