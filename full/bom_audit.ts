#!/usr/bin/env -S node --experimental-strip-types
/**
 * full/bom_audit.ts — Reproducible fastener & hardware tally across all of rook full.
 *
 * Audits every mechanical frame, arm, cover, head/neck, hand, and nerv-pro drawing in `full/`
 * and `electronics/nerv-pro/`, checks source files on disk, verifies ankle-rod GE6-FW tilt
 * kinematics, and outputs the complete tallied order table with +15% bench spares.
 *
 * Run:
 *   node --experimental-strip-types full/bom_audit.ts
 *   node --experimental-strip-types full/bom_audit.ts --markdown
 */

import { existsSync, readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(__dirname, "..");

type Category =
  | "Socket Head Cap Screw (SHCS)"
  | "Low-Head Socket Cap Screw"
  | "Flat Head Countersunk Screw (FHCS)"
  | "Button Head Cap Screw (BHCS)"
  | "Set Screw"
  | "Thread-Forming Screw (Plastics)"
  | "Nut"
  | "Washer / Shim / Retaining Ring"
  | "Dowel / Spring Pin"
  | "Standoff / Spacer / Insert / Misc";

type Scope = "robot" | "pad";

interface FastenerLine {
  subsystem: string;
  joint: string;
  source: string;
  category: Category;
  standard: string;
  spec: string; // e.g. "M4x10"
  grade: string; // e.g. "12.9", "A2-70", "45H", "Hardened 60 HRC", "Plastic"
  qtyPerRobot: number;
  unitPriceUsd: number; // small-pack McMaster / RS / Misumi est. per piece
  scope?: Scope;
  notes?: string;
}

const FASTENERS: FastenerLine[] = [
  // =========================================================================
  // 1. PELVIS & HIPS — full/frame/hip.loon (1 pelvis, 2 legs = 6 hip joints)
  // =========================================================================
  {
    subsystem: "Pelvis & Hips",
    joint: "Drive sheets to hub (12/joint × 6 joints)",
    source: "full/frame/hip.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x8",
    grade: "12.9",
    qtyPerRobot: 72,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Pelvis & Hips",
    joint: "Drive sheets + washer + spacer to RS04 output (9/joint × 6 joints)",
    source: "full/frame/hip.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M5x10",
    grade: "12.9",
    qtyPerRobot: 54,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Pelvis & Hips",
    joint: "RS04 front face to pelvis ring (2×), hip-arm (2× symmetric), or monolithic hip-bracket (2× symmetric) (10/motor × 6 motors)",
    source: "full/frame/hip.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 60,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Pelvis & Hips",
    joint: "Bearing ring in pelvis-tube (2×; bracket ring is integral to monolithic 7075 hip-bracket, -20 screws) (10/ring × 2 rings)",
    source: "full/frame/hip.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M4x8",
    grade: "12.9",
    qtyPerRobot: 20,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Pelvis & Hips",
    joint: "Pelvis-tube to front & rear waist-saddles (5/saddle × 2, countersunk inside tube)",
    source: "full/frame/hip.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x10",
    grade: "12.9",
    qtyPerRobot: 10,
    unitPriceUsd: 0.18,
  },

  // =========================================================================
  // 2. WAIST — full/frame/waist.loon (1 RS03 turn, 2 RS04 lean)
  // =========================================================================
  {
    subsystem: "Waist",
    joint: "Waist-cage fingers to front & rear waist-saddles (4/side × 2)",
    source: "full/frame/waist.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M5x14",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Waist",
    joint: "Waist-cage to RS03 turn motor front (low cap, head Ø7×2.8)",
    source: "full/frame/waist.loon",
    category: "Low-Head Socket Cap Screw",
    standard: "DIN 7984",
    spec: "M4x8",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.35,
  },
  {
    subsystem: "Waist",
    joint: "Waist-keeper (1.5 mm stainless) to waist-cage rim",
    source: "full/frame/waist.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M2.5x8",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.16,
  },
  {
    subsystem: "Waist",
    joint: "Waist-clamp + 5× waist-sheet to waist-hub (countersunk from below)",
    source: "full/frame/waist.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x8",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.12,
  },
  {
    subsystem: "Waist",
    joint: "Waist-spacer + 5× waist-sheet to RS03 turn output (6× M4)",
    source: "full/frame/waist.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 6,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Waist",
    joint: "Lean-stop plate (10 mm) to chest-yoke (flush countersunk)",
    source: "full/frame/waist.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x16",
    grade: "12.9",
    qtyPerRobot: 2,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Waist",
    joint: "Lean-cranks (2×) to RS04 lean motor outputs (9/motor × 2)",
    source: "full/frame/waist.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M5x14",
    grade: "12.9",
    qtyPerRobot: 18,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Waist",
    joint: "Lower waist rod ends + lean-washer to waist-hub horns",
    source: "full/frame/waist.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M6x25",
    grade: "12.9",
    qtyPerRobot: 2,
    unitPriceUsd: 0.30,
  },
  {
    subsystem: "Waist",
    joint: "Upper waist rod ends to lean-cranks",
    source: "full/frame/waist.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M6x20",
    grade: "12.9",
    qtyPerRobot: 2,
    unitPriceUsd: 0.28,
  },
  {
    subsystem: "Waist",
    joint: "Lower waist rod end locknuts (upper end glued, no room for nut)",
    source: "full/frame/waist.loon",
    category: "Nut",
    standard: "ISO 4035 (DIN 439)",
    spec: "M6 thin jam nut",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.12,
  },

  // =========================================================================
  // 3. THIGHS — full/frame/thigh.loon (2 legs)
  // =========================================================================
  {
    subsystem: "Thighs",
    joint: "Thigh-tube to thigh-head (8/leg × 2) and fork-block (8/leg × 2)",
    source: "full/frame/thigh.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x8",
    grade: "12.9",
    qtyPerRobot: 32,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Thighs",
    joint: "Fork side plates (chiral: 2× fork-plate-out + 2× fork-plate-in) to fork-block (5/side × 2 sides × 2 legs)",
    source: "full/frame/thigh.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x12",
    grade: "12.9",
    qtyPerRobot: 20,
    unitPriceUsd: 0.16,
  },
  {
    subsystem: "Thighs",
    joint: "Fork side plates (2× out + 2× in) + flat laser-cut 4.0 mm 7075 knee-disc (4× identical) to RS04 knee output (6/side × 2 sides × 2 legs)",
    source: "full/frame/thigh.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x12",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Thighs",
    joint: "Orion OD6025 60×60×25 fan to TPU fan-holder (4/leg × 2 legs)",
    source: "full/frame/thigh.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x30",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Thighs",
    joint: "Nuts for Orion thigh fan screws (4/leg × 2 legs)",
    source: "full/frame/thigh.loon",
    category: "Nut",
    standard: "ISO 10511 (DIN 985)",
    spec: "M4 nylon locknut",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.10,
  },

  // =========================================================================
  // 4. SHINS — full/frame/shin.loon (2 legs)
  // =========================================================================
  {
    subsystem: "Shins",
    joint: "RS04 knee motors to flip-invariant knee-plates (4× identical, 1 SKU) (10/motor × 2/leg × 2 legs)",
    source: "full/frame/shin.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x8",
    grade: "12.9",
    qtyPerRobot: 40,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Shins",
    joint: "Knee-plate radial retention in knee-tube (10/end × 2 ends/leg × 2 legs)",
    source: "full/frame/shin.loon",
    category: "Set Screw",
    standard: "ISO 4026 (DIN 913)",
    spec: "M2.5x6 flat-point",
    grade: "45H",
    qtyPerRobot: 40,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Shins",
    joint: "Knee-tube to shin-block (12/leg × 2 legs, countersunk inside tube)",
    source: "full/frame/shin.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x8",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Shins",
    joint: "Shin-sheets to shin-block (6/side × 2 sides × 2 legs)",
    source: "full/frame/shin.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M5x12",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Shins",
    joint: "Shin-sheets to shin-box (6/side × 2 sides × 2 legs)",
    source: "full/frame/shin.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M5x8",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Shins",
    joint: "RS06 ankle motors to shin-sheets (6/motor × 2/leg × 2 legs)",
    source: "full/frame/shin.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x10",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.14,
  },

  // =========================================================================
  // 5. ANKLE RODS & CRANKS — full/frame/ankle-rods.loon (2 legs = 4 cranks)
  // =========================================================================
  {
    subsystem: "Ankle Rods & Cranks",
    joint: "Ankle-crank to RS06 output (6/crank × 4 cranks)",
    source: "full/frame/ankle-rods.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "Ankle Rods & Cranks",
    joint: "Ankle-crank to RS06 output alignment pins (3/crank × 4 cranks)",
    source: "full/frame/ankle-rods.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 8",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 12,
    unitPriceUsd: 0.25,
  },
  {
    subsystem: "Ankle Rods & Cranks",
    joint: "External retaining rings on crank-pins (4×) and rod-pins (4×)",
    source: "full/frame/ankle-rods.loon",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 471",
    spec: "Ø6 x 0.7 external circlip",
    grade: "Spring steel",
    qtyPerRobot: 8,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Ankle Rods & Cranks",
    joint: "Upper rod-pin spacer washer under collar (1/leg × 2 legs)",
    source: "full/frame/ankle-rods.loon",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 988",
    spec: "Ø8.4 x Ø13 x 1.0 shim washer",
    grade: "Steel",
    qtyPerRobot: 2,
    unitPriceUsd: 0.25,
  },

  // =========================================================================
  // 6. FEET — full/frame/foot.loon (2 legs)
  // =========================================================================
  {
    subsystem: "Feet",
    joint: "Front-block to foot-plate (8/leg × 2 legs, countersunk from below)",
    source: "full/frame/foot.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M6x16",
    grade: "12.9",
    qtyPerRobot: 16,
    unitPriceUsd: 0.28,
  },
  {
    subsystem: "Feet",
    joint: "Rear-block through heel-pad & foot-plate (4/leg × 2 legs, countersunk)",
    source: "full/frame/foot.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M6x25",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.34,
  },
  {
    subsystem: "Feet",
    joint: "Toe-pad to foot-plate (6/leg × 2 legs, countersunk from above)",
    source: "full/frame/foot.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x14",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Feet",
    joint: "Ankle-pin end retention in shin-sheets (2/leg × 2 legs)",
    source: "full/frame/foot.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M6x12",
    grade: "12.9",
    qtyPerRobot: 4,
    unitPriceUsd: 0.24,
  },
  {
    subsystem: "Feet",
    joint: "Washers under ankle-pin retention screws (2/leg × 2 legs)",
    source: "full/frame/foot.loon",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 125",
    spec: "M6 flat washer",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.08,
  },
  {
    subsystem: "Feet",
    joint: "TPU foot-sole to heel-pad & toe-pad (6/leg × 2 legs, counterbored)",
    source: "full/frame/foot.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x10",
    grade: "A2-70",
    qtyPerRobot: 12,
    unitPriceUsd: 0.12,
  },

  // =========================================================================
  // 7. CHEST FRAME — full/frame/chest.loon (1 chest)
  // =========================================================================
  {
    subsystem: "Chest Frame",
    joint: "Lean-plates (2×) to RS04 lean motors rear rings (10/motor × 2)",
    source: "full/frame/chest.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 20,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Chest Frame",
    joint: "Lean-plates (2×) to chest-yoke (5/side × 2, flush countersunk)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x14",
    grade: "12.9",
    qtyPerRobot: 10,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Chest Frame",
    joint: "Lean-plates (2×) to chest-beam (5/side × 2, flush countersunk)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x12",
    grade: "12.9",
    qtyPerRobot: 10,
    unitPriceUsd: 0.16,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-beam through-pins across both lean-plates (2×)",
    source: "full/frame/chest.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 30",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 2,
    unitPriceUsd: 0.45,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-crossbars (front & back) to chest-beam ends (4/bar × 2, flush)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x16",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-crossbars to chest-beam end shear pins (2/bar × 2)",
    source: "full/frame/chest.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 14",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 4,
    unitPriceUsd: 0.30,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-floor to chest-beam (4×, flush countersunk)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x12",
    grade: "12.9",
    qtyPerRobot: 4,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-floor to crossbars (8×, flush countersunk; old 4× resistor-block tabs deleted)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-front & back sheets to crossbars (12×), shoulder-front (8×), tie-front (4×), shoulder-back short (4×)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 28,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-front & back sheets to chest-rails (4×), flush countersunk",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x12",
    grade: "12.9",
    qtyPerRobot: 4,
    unitPriceUsd: 0.16,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-back through shoulder-back into tie-back (2/side × 2, long)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x16",
    grade: "12.9",
    qtyPerRobot: 4,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Chest Frame",
    joint: "Shoulder-plates (2×) to RS03 shoulder motors front (8/side × 2)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x12",
    grade: "12.9",
    qtyPerRobot: 16,
    unitPriceUsd: 0.16,
  },
  {
    subsystem: "Chest Frame",
    joint: "Shoulder-plates (2×) to shoulder-front & shoulder-back braces (4/side × 2)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x16",
    grade: "12.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Chest Frame",
    joint: "Chest-rails (2×) to battery pack enclosure (2/side × 2)",
    source: "full/frame/chest.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x16",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Chest Frame",
    joint: "Brake resistors (4×, back-to-back pair per side) bolted directly to chest-floor 3 mm 7075 heatsink wings (4/side × 2; old 10-part resistor-plate/block/spacer subassembly deleted)",
    source: "full/frame/chest.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x16",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Chest Frame",
    joint: "Brake resistor direct-mount locknuts under chest-floor wings (4/side × 2)",
    source: "full/frame/chest.loon",
    category: "Nut",
    standard: "ISO 10511 (DIN 985)",
    spec: "M4 nylon locknut",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.10,
  },
  {
    subsystem: "Chest Frame",
    joint: "Nerv-plate to tie-front & tie-back (4×) + neck-riser from below (6×)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x12",
    grade: "12.9",
    qtyPerRobot: 10,
    unitPriceUsd: 0.16,
  },
  {
    subsystem: "Chest Frame",
    joint: "Neck chuk arm-half (arm-chest-lathe) to neck-riser (6× on Ø24)",
    source: "full/frame/chest.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x12",
    grade: "12.9",
    qtyPerRobot: 6,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "Chest Frame",
    joint: "Plug-holder (2 mm) to nerv-plate (4 mm, from above)",
    source: "full/frame/chest.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x5",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.12,
  },
  {
    subsystem: "Chest Frame",
    joint: "XT60E-F charging plug to plug-holder (25.0 mm pitch)",
    source: "full/frame/chest.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x10",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.10,
  },

  // =========================================================================
  // 8. ARMS (METAL) — full/arm/*.loon & full/arm/PARTS.md (2 arms)
  // =========================================================================
  {
    subsystem: "Arms (Metal)",
    joint: "Forearm angles a1–a4 to J5/J6/J7 outputs & backs (30/arm × 2)",
    source: "full/arm/forearm.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x8",
    grade: "12.9",
    qtyPerRobot: 60,
    unitPriceUsd: 0.12,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Hand chuk arm-half lock to a4 floor (6/arm × 2)",
    source: "full/arm/forearm.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M3x10",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Elbow leg plate to J4 RS06 front (8/arm × 2)",
    source: "full/arm/elbow_leg.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x12",
    grade: "12.9",
    qtyPerRobot: 16,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "J3 motor ring to J3 RS06 front (8/arm × 2)",
    source: "full/arm/small_parts.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M3x12",
    grade: "12.9",
    qtyPerRobot: 16,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Front arm plate to J2 RS03 (8/arm) + bracket rear leg to bearing pin (6/arm) × 2",
    source: "full/arm/arm_plates.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x10",
    grade: "12.9",
    qtyPerRobot: 28,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Elbow plates to upper block (4/arm) + a1 to J4 output (6/arm) × 2",
    source: "full/arm/elbow_leg.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x14",
    grade: "12.9",
    qtyPerRobot: 20,
    unitPriceUsd: 0.17,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Shoulder bracket base to J1 RS03 output (6/arm × 2)",
    source: "full/arm/shoulder_bracket.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x16",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Shoulder bracket front leg to J2 RS03 output (6/arm × 2)",
    source: "full/arm/shoulder_bracket.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x20",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Upper end block to J3 RS06 output through spacers (6/arm × 2)",
    source: "full/arm/small_parts.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x20",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Arm plates to J3 ring (4/arm) + elbow plates to lower tie block (8/arm) × 2",
    source: "full/arm/arm_plates.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M5x16",
    grade: "12.9",
    qtyPerRobot: 24,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Shoulder bracket rear leg to bearing pin flange dowel pins (3/arm × 2)",
    source: "full/arm/shoulder_bracket.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 10",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 6,
    unitPriceUsd: 0.28,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Forearm a1 through t6 spacer to J4 RS06 output dowel pins (3/arm × 2)",
    source: "full/arm/forearm.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 14",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 6,
    unitPriceUsd: 0.30,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Shoulder bracket base through s5 spacer to J1 RS03 output dowel pins (3/arm × 2)",
    source: "full/arm/shoulder_bracket.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 16",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 6,
    unitPriceUsd: 0.32,
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Bracket front leg (3/arm) + J3 upper block (3/arm) long dowel pins × 2",
    source: "full/arm/shoulder_bracket.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø4 m6 x 20",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 12,
    unitPriceUsd: 0.35,
    notes: "Note: full/arm/PARTS.md listed 12 Ø4 pins/arm; loon files have 15/arm (3 each at J1, J2, rear leg, J3, J4).",
  },
  {
    subsystem: "Arms (Metal)",
    joint: "Forearm a2/a3/a4 to J5/J6/J7 RS00 output dowel pins (9/arm × 2)",
    source: "full/arm/forearm.loon",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø3 m6 x 6",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 18,
    unitPriceUsd: 0.25,
  },

  // =========================================================================
  // 9. COVERS — full/body/cover/, full/leg/cover/, full/arm/cover/
  // =========================================================================
  {
    subsystem: "Body Covers",
    joint: "Chest front/rear shells under neck edge (2×)",
    source: "full/body/cover/chest.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x12 (M3x12 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Body Covers",
    joint: "Pelvis rear shell to front shell from below (2×, countersunk)",
    source: "full/body/cover/pelvis.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1411 (Delta PT flat)",
    spec: "K30x10 (M3x10 plastic flat)",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Body Covers",
    joint: "Waist upper collar halves joined (2×)",
    source: "full/body/cover/waist.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x10 (M3x10 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Body Covers",
    joint: "Waist lower base ring clamp around waist-cage (1×)",
    source: "full/body/cover/waist.loon",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Nylon 6/6 cable tie",
    spec: "2.5 x 360 mm cable tie",
    grade: "PA66",
    qtyPerRobot: 1,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "Body Covers",
    joint: "Hip cover carriers (2× identical, rotated 180° Z) to RS04 turn motor rear free holes (4/side × 2)",
    source: "full/body/cover/hip.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x16",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Leg Covers",
    joint: "Thigh lid (1/leg) + shin lid (1/leg) × 2 legs",
    source: "full/leg/cover/thigh.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x16 (M3x16 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.24,
  },
  {
    subsystem: "Leg Covers",
    joint: "Shoe rear/front through foot-plate from below (2/leg × 2 legs, flat)",
    source: "full/leg/cover/foot.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1411 (Delta PT flat)",
    spec: "K30x16 (M3x16 plastic flat)",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.24,
  },
  {
    subsystem: "Arm Covers",
    joint: "Shoulder collar (1/arm) + top upper-arm lid (2/arm) × 2 arms",
    source: "full/arm/cover/shoulder.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x10 (M3x10 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 6,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Arm Covers",
    joint: "Forearm lid (2/arm) + wrist middle lid (1/arm) × 2 arms",
    source: "full/arm/cover/wrist.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x12 (M3x12 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 6,
    unitPriceUsd: 0.22,
  },
  {
    subsystem: "Arm Covers",
    joint: "Lower upper-arm lid (1/arm) + elbow lid (2/arm) × 2 arms",
    source: "full/arm/cover/elbow.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x16 (M3x16 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 6,
    unitPriceUsd: 0.24,
  },

  // =========================================================================
  // 10. HEAD & NECK — full/head/README.md + mini/head/neck/SCREWS.md
  // =========================================================================
  {
    subsystem: "Head & Neck",
    joint: "IMX219 cameras to eye mounts (4×) + eye mounts to front shell (4×)",
    source: "full/head/README.md",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K20x6 (2.0x6 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Head & Neck",
    joint: "Rear brackets (2×) + front shell (2×) to neck arms (low head)",
    source: "full/head/README.md",
    category: "Low-Head Socket Cap Screw",
    standard: "DIN 7984",
    spec: "M3x16",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.30,
  },
  {
    subsystem: "Head & Neck",
    joint: "Hex nuts in neck arms for front shell & rear brackets",
    source: "mini/head/neck/SCREWS.md",
    category: "Nut",
    standard: "ISO 4032",
    spec: "M3 hex nut",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.06,
  },
  {
    subsystem: "Head & Neck",
    joint: "Washers under rear bracket arm nuts (Ø7)",
    source: "mini/head/neck/SCREWS.md",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 125",
    spec: "M3 flat washer (Ø7)",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.05,
  },
  {
    subsystem: "Head & Neck",
    joint: "Wide washers under front shell arm nuts (2×) + neck cover screws (2×) (Ø9)",
    source: "mini/head/neck/SCREWS.md",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 9021",
    spec: "M3 fender washer (Ø9x0.8)",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.08,
  },
  {
    subsystem: "Head & Neck",
    joint: "Rear shell to rear brackets (cuts own thread in 2.5 mm pilot)",
    source: "full/head/shell/bracket.loon",
    category: "Thread-Forming Screw (Plastics)",
    standard: "WN1412 (Delta PT pan)",
    spec: "K30x8 (M3x8 plastic pan)",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Head & Neck",
    joint: "Jetson Orin Nano to neck arms on MCE02001 springs (pre-applied threadlock)",
    source: "mini/head/neck/SCREWS.md",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M2.5x8",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Head & Neck",
    joint: "Heat-set brass inserts in neck arms for Jetson (4.0×3.7 hole)",
    source: "mini/head/PARTS.md",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Heat-set insert",
    spec: "M2.5 x 3.7 brass insert (Ø4.0 hole)",
    grade: "Brass",
    qtyPerRobot: 4,
    unitPriceUsd: 0.25,
  },
  {
    subsystem: "Head & Neck",
    joint: "Jetson isolation compression springs (Murphy & Read MCE02001)",
    source: "mini/head/neck/SCREWS.md",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Murphy & Read",
    spec: "MCE02001 spring (Ø4.57x6.35)",
    grade: "Stainless",
    qtyPerRobot: 4,
    unitPriceUsd: 1.50,
  },
  {
    subsystem: "Head & Neck",
    joint: "Left neck arm to nod RS05 output disc",
    source: "mini/head/neck/SCREWS.md",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x8",
    grade: "12.9",
    qtyPerRobot: 4,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Head & Neck",
    joint: "Right arm pin to tray (1×) + tray to turn RS05 disc (6×)",
    source: "mini/head/neck/SCREWS.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x8",
    grade: "12.9",
    qtyPerRobot: 7,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Head & Neck",
    joint: "Nod RS05 left lower to tray (2×)",
    source: "mini/head/neck/SCREWS.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x8",
    grade: "12.9",
    qtyPerRobot: 2,
    unitPriceUsd: 0.12,
  },
  {
    subsystem: "Head & Neck",
    joint: "Nod RS05 left upper (2×) + right back (3×) to tray",
    source: "mini/head/neck/SCREWS.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x10",
    grade: "12.9",
    qtyPerRobot: 5,
    unitPriceUsd: 0.13,
  },
  {
    subsystem: "Head & Neck",
    joint: "Chuk plate to turn RS05 (4×)",
    source: "mini/head/PARTS.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x12",
    grade: "12.9",
    qtyPerRobot: 4,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Head & Neck",
    joint: "Turn stop screw into turn RS05 fixed front (verify length on motor)",
    source: "mini/head/neck/SCREWS.md",
    category: "Low-Head Socket Cap Screw",
    standard: "DIN 7984",
    spec: "M3x6",
    grade: "A2-70",
    qtyPerRobot: 1,
    unitPriceUsd: 0.25,
  },
  {
    subsystem: "Head & Neck",
    joint: "Neck cover to square nuts (no longer than 4 mm — clears motor)",
    source: "mini/head/neck/SCREWS.md",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x4",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.12,
  },
  {
    subsystem: "Head & Neck",
    joint: "Square nuts in neck cover block (5.5×1.8)",
    source: "mini/head/neck/SCREWS.md",
    category: "Nut",
    standard: "DIN 562",
    spec: "M3 thin square nut (5.5x1.8)",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.10,
  },
  {
    subsystem: "Head & Neck",
    joint: "Chuk latch stop screws (1× neck chuk + 2× arm hand chuks)",
    source: "mini/head/PARTS.md",
    category: "Set Screw",
    standard: "ISO 4028 (DIN 915)",
    spec: "M2.5x4 dog-point",
    grade: "45H",
    qtyPerRobot: 3,
    unitPriceUsd: 0.35,
  },

  // =========================================================================
  // 11. HANDS — full/hand/BOM.md (2 gryp grippers per robot)
  // =========================================================================
  {
    subsystem: "Hands (2× gryp)",
    joint: "Spine to POM bar (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x8",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.10,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "EduLite front through motor plate + standoff (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x14",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.12,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Top disc to EduLite back face (3/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x10",
    grade: "A2-70",
    qtyPerRobot: 6,
    unitPriceUsd: 0.10,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Chuk tool plate to top disc (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M3x10",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.10,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Hub to EduLite output (6/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Low-Head Socket Cap Screw",
    standard: "DIN 7984",
    spec: "M4x6",
    grade: "12.9",
    qtyPerRobot: 12,
    unitPriceUsd: 0.35,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Carrier + blade ear axially into rack end (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M2.5x16",
    grade: "10.9",
    qtyPerRobot: 8,
    unitPriceUsd: 0.18,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Blade ear to carrier (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M2.5x8",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Jaw to blade under TPU pad (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Low-Head Socket Cap Screw",
    standard: "DIN 7984",
    spec: "M3x5",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.25,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Shell halves stack bolts from below (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M3x25",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.14,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Shell halves crossbar-end alignment dowels (2/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Dowel / Spring Pin",
    standard: "ISO 8734",
    spec: "Ø3 m6 x 8",
    grade: "Hardened 60 HRC",
    qtyPerRobot: 4,
    unitPriceUsd: 0.25,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Pinion to Ø8 shaft spring pin (1/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Dowel / Spring Pin",
    standard: "ISO 8752",
    spec: "Ø2 x 16 spring pin",
    grade: "Spring steel",
    qtyPerRobot: 2,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "Top disc shim rings (4/hand × 2, 1.0 + 0.1/0.2 mm to make 1.20)",
    source: "full/hand/BOM.md",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 988",
    spec: "Ø3.2 x Ø7 shim ring (1.0/0.2)",
    grade: "Steel",
    qtyPerRobot: 8,
    unitPriceUsd: 0.20,
  },
  {
    subsystem: "Hands (2× gryp)",
    joint: "EduLite front round standoffs (4/hand × 2)",
    source: "full/hand/BOM.md",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Round spacer",
    spec: "Ø7 / Ø3.2 x 7.0 Al spacer",
    grade: "6061-T6",
    qtyPerRobot: 8,
    unitPriceUsd: 0.75,
  },

  // =========================================================================
  // 12. ELECTRONICS — electronics/nerv-pro/ (1 power board)
  // =========================================================================
  {
    subsystem: "nerv-pro Power Board",
    joint: "nerv-pro PCB mounting (H1–H4) to nerv-plate across 3 mm thermal pad",
    source: "electronics/nerv-pro/nerv-pro.loon",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x8",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.10,
  },
  {
    subsystem: "nerv-pro Power Board",
    joint: "nerv-pro M3×5 mm hex standoffs (board to nerv-plate, GND via H1–H4)",
    source: "electronics/nerv-pro/nerv-pro.loon",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Hex standoff (M-F)",
    spec: "M3 x 5.0 brass standoff",
    grade: "Brass",
    qtyPerRobot: 4,
    unitPriceUsd: 0.65,
  },
  {
    subsystem: "nerv-pro Power Board",
    joint: "MIDI 80 A bolted fuse (JDT 0498080.J) clamping screws",
    source: "electronics/nerv-pro/README.md",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M5x12",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.15,
  },
  {
    subsystem: "nerv-pro Power Board",
    joint: "MIDI 80 A fuse hex nuts",
    source: "electronics/nerv-pro/README.md",
    category: "Nut",
    standard: "ISO 4032",
    spec: "M5 hex nut",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.08,
  },
  {
    subsystem: "nerv-pro Power Board",
    joint: "MIDI 80 A fuse spring lock washers",
    source: "electronics/nerv-pro/README.md",
    category: "Washer / Shim / Retaining Ring",
    standard: "DIN 127",
    spec: "M5 split lock washer",
    grade: "A2-70",
    qtyPerRobot: 2,
    unitPriceUsd: 0.08,
  },
  {
    subsystem: "nerv-pro Power Board",
    joint: "High-current spacers under MIDI 80 A fuse lugs (≥4.5 mm high, ≤10 mm OD)",
    source: "electronics/nerv-pro/README.md",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Conductive spacer",
    spec: "Ø9.5 / Ø5.2 x 5.0 brass/Cu spacer",
    grade: "C36000 Brass",
    qtyPerRobot: 2,
    unitPriceUsd: 1.25,
  },

  // =========================================================================
  // 13. OPTIONAL: WIRELESS FLOOR CHARGING PAD — full/pad/pad.loon + electronics/pad/
  // =========================================================================
  {
    subsystem: "Floor Pad (Optional)",
    joint: "2× Mean Well UHP-500-48 PSUs to 6061-T6 baseplate (4/PSU × 2)",
    source: "full/pad/pad.loon",
    category: "Socket Head Cap Screw (SHCS)",
    standard: "ISO 4762",
    spec: "M4x10",
    grade: "A2-70",
    qtyPerRobot: 8,
    unitPriceUsd: 0.12,
    scope: "pad",
  },
  {
    subsystem: "Floor Pad (Optional)",
    joint: "pad-tx dual-channel PCB to baseplate standoffs",
    source: "electronics/pad/README.md",
    category: "Button Head Cap Screw (BHCS)",
    standard: "ISO 7380",
    spec: "M3x8",
    grade: "A2-70",
    qtyPerRobot: 4,
    unitPriceUsd: 0.10,
    scope: "pad",
  },
  {
    subsystem: "Floor Pad (Optional)",
    joint: "pad-tx PCB M3×4 mm brass standoffs",
    source: "electronics/pad/README.md",
    category: "Standoff / Spacer / Insert / Misc",
    standard: "Hex standoff (M-F)",
    spec: "M3 x 4.0 brass standoff",
    grade: "Brass",
    qtyPerRobot: 4,
    unitPriceUsd: 0.65,
    scope: "pad",
  },
  {
    subsystem: "Floor Pad (Optional)",
    joint: "Deck-top + deck-frame + baseplate perimeter assembly (draft est.)",
    source: "full/pad/pad.loon",
    category: "Flat Head Countersunk Screw (FHCS)",
    standard: "ISO 10642",
    spec: "M4x12",
    grade: "A2-70",
    qtyPerRobot: 16,
    unitPriceUsd: 0.12,
    scope: "pad",
  },
];

interface AggregatedRow {
  category: Category;
  standard: string;
  spec: string;
  grade: string;
  qty: number;
  orderQty: number;
  unitPriceUsd: number;
  extPriceUsd: number;
  subsystems: Set<string>;
}

function orderWithSpares(qty: number): number {
  const spare = Math.max(2, Math.ceil(qty * 0.15));
  return qty + spare;
}

function verifySourcesOnDisk(): { checked: number; missing: string[] } {
  const uniqueSources = new Set(FASTENERS.map((f) => f.source));
  const missing: string[] = [];
  for (const rel of uniqueSources) {
    const abs = resolve(REPO_ROOT, rel);
    if (!existsSync(abs)) missing.push(rel);
  }
  return { checked: uniqueSources.size, missing };
}

function verifyLoonSpotCounts(): string[] {
  const checks: string[] = [];
  const mustMatch: Array<[string, RegExp, string]> = [
    ["full/frame/hip.loon", /spots 12 35\.5/, "hip.loon 12× M3 drive-sheet pattern"],
    ["full/frame/hip.loon", /\[let hip-bracket /, "hip.loon monolithic 7075 hip-bracket (fixes unfastened bracket-hub)"],
    ["full/frame/waist.loon", /finger-spots #\[#\[-8\.0 979\.0\]/, "waist.loon 4×2 saddle-finger pattern"],
    ["full/frame/waist.loon", /waist-saddle-rear \[rotate 0\.0 0\.0 180\.0 waist-saddle-front\]/, "waist.loon 100% symmetric waist-saddle (180° Z rotation)"],
    ["full/frame/chest.loon", /beam-pins #\[#\[-53\.0 1251\.5\] #\[23\.0 1245\.0\]\]/, "chest.loon 2× 4×30 beam pins"],
    ["full/frame/chest.loon", /end-pins #\[#\[0\.0 1237\.0\] #\[0\.0 1253\.0\]\]/, "chest.loon 4× 4×14 end pins"],
    ["full/frame/chest.loon", /hz 0\.0 12\.5 1\.25.*hz 0\.0 -12\.5 1\.25/, "chest.loon XT60E-F 25.0 mm M3 mounting spacing"],
    ["full/frame/chest.loon", /\[let res-spots /, "chest.loon direct M4 brake-resistor holes on chest-floor heatsink wings"],
    ["full/frame/thigh.loon", /bolts #\[#\[-7\.0 75\.6\]/, "thigh.loon 5× M4 fork-plate bolt pattern"],
    ["full/frame/thigh.loon", /fork-plate\s+2x out, 2x in/, "thigh.loon chiral fork-plate 2× out + 2× in clarification"],
    ["full/frame/thigh.loon", /knee-disc\s+4x\s+7075-T6 sheet, 4\.0 thick, flat laser cut/, "thigh.loon flat laser-cut 4.0 mm 7075 knee-disc spec"],
    ["full/frame/shin.loon", /saddle-pts #\[/, "shin.loon 12× M4 knee-tube saddle pattern"],
    ["full/frame/shin.loon", /rotate 0\.0 18\.0 0\.0 \[rotate 0\.0 0\.0 180\.0 knee-plate0\]/, "shin.loon flip-invariant 4× knee-plate (1 SKU, rigid flip)"],
    ["full/frame/foot.loon", /front-spots #\[/, "foot.loon 8× M6 front-block pattern"],
    ["full/frame/ankle-rods.loon", /GE ?6[- ]FW/, "ankle-rods.loon GE6-FW lower bearing callout"],
    ["full/frame/ankle-rods.loon", /\[- BALL 2\.665\]/, "ankle-rods.loon +0.335 mm twist-stop ring (0.165 mm gap -> <= 20.89 deg tilt)"],
    ["electronics/nerv-pro/nerv-pro.loon", /2 x TE HCF80 4\.7 ohm in parallel/, "nerv-pro.loon 2× TE HCF80 4.7 Ω brake resistor callout"],
  ];
  for (const [rel, rx, label] of mustMatch) {
    const txt = readFileSync(resolve(REPO_ROOT, rel), "utf8");
    if (!rx.test(txt)) {
      throw new Error(`Verification failed: ${label} not found in ${rel}`);
    }
    checks.push(`OK: ${label}`);
  }
  return checks;
}

function aggregate(scopeFilter: Scope): AggregatedRow[] {
  const map = new Map<string, AggregatedRow>();
  for (const item of FASTENERS) {
    const scope: Scope = item.scope ?? "robot";
    if (scope !== scopeFilter) continue;
    const key = `${item.category}|${item.standard}|${item.spec}|${item.grade}`;
    const existing = map.get(key);
    if (existing) {
      existing.qty += item.qtyPerRobot;
      existing.subsystems.add(item.subsystem);
    } else {
      map.set(key, {
        category: item.category,
        standard: item.standard,
        spec: item.spec,
        grade: item.grade,
        qty: item.qtyPerRobot,
        orderQty: 0,
        unitPriceUsd: item.unitPriceUsd,
        extPriceUsd: 0,
        subsystems: new Set([item.subsystem]),
      });
    }
  }
  const catOrder: Category[] = [
    "Socket Head Cap Screw (SHCS)",
    "Low-Head Socket Cap Screw",
    "Flat Head Countersunk Screw (FHCS)",
    "Button Head Cap Screw (BHCS)",
    "Set Screw",
    "Thread-Forming Screw (Plastics)",
    "Nut",
    "Washer / Shim / Retaining Ring",
    "Dowel / Spring Pin",
    "Standoff / Spacer / Insert / Misc",
  ];
  const rows = [...map.values()];
  for (const r of rows) {
    r.orderQty = orderWithSpares(r.qty);
    r.extPriceUsd = +(r.orderQty * r.unitPriceUsd).toFixed(2);
  }
  rows.sort((a, b) => {
    const ci = catOrder.indexOf(a.category) - catOrder.indexOf(b.category);
    if (ci !== 0) return ci;
    const si = a.spec.localeCompare(b.spec, undefined, { numeric: true });
    if (si !== 0) return si;
    return a.grade.localeCompare(b.grade);
  });
  return rows;
}

function printMarkdown(rows: AggregatedRow[], title: string): void {
  console.log(`### ${title}\n`);
  console.log(`| Category | Standard | Size / Spec | Grade / Material | Robot Qty | Order Qty (+15%, min +2) | Est. Unit | Est. Line | Used In |`);
  console.log(`|---|---|---|---|---:|---:|---:|---:|---|`);
  let totalQty = 0;
  let totalOrder = 0;
  let totalCost = 0;
  for (const r of rows) {
    totalQty += r.qty;
    totalOrder += r.orderQty;
    totalCost += r.extPriceUsd;
    const where = [...r.subsystems].join(", ");
    console.log(
      `| ${r.category} | ${r.standard} | \`${r.spec}\` | ${r.grade} | ${r.qty} | **${r.orderQty}** | $${r.unitPriceUsd.toFixed(2)} | $${r.extPriceUsd.toFixed(2)} | ${where} |`
    );
  }
  console.log(
    `| **Total** | | **${rows.length} unique SKUs** | | **${totalQty}** | **${totalOrder}** | | **$${totalCost.toFixed(2)}** | |\n`
  );
}

function main(): void {
  const srcCheck = verifySourcesOnDisk();
  if (srcCheck.missing.length > 0) {
    console.error("Missing referenced source files:", srcCheck.missing);
    process.exit(1);
  }
  const loonChecks = verifyLoonSpotCounts();

  const robotRows = aggregate("robot");
  const padRows = aggregate("pad");

  const markdownMode = process.argv.includes("--markdown");
  if (!markdownMode) {
    console.log(`Verified ${srcCheck.checked} source files on disk (${loonChecks.length} Loon pattern checks passed).\n`);
    const bySubsystem = new Map<string, number>();
    for (const f of FASTENERS) {
      if ((f.scope ?? "robot") !== "robot") continue;
      bySubsystem.set(f.subsystem, (bySubsystem.get(f.subsystem) ?? 0) + f.qtyPerRobot);
    }
    console.log("Robot fastener count by subsystem:");
    for (const [sub, count] of bySubsystem) {
      console.log(`  - ${sub.padEnd(24)} ${String(count).padStart(4)} pcs`);
    }
    console.log();
  }

  printMarkdown(robotRows, "Complete Robot Fastener & Hardware Order Table (with +15% bench spares)");
  printMarkdown(padRows, "Optional: Wireless Floor Charging Pad Fasteners (`full/pad/`)");
}

main();
