# Build `lymb mini` v2 First — Complete Execution Guide (Path B, 6-DoF)

**Goal:** Go from Cam's existing bench hardware (`2× RS00`, `1× EL05`, Orin Nano Super, bench PSU, USB-CAN, 3D printer, calipers) to a working, calibrated **6-DoF `lymb mini` v2** arm running closed-loop `ipse` motion in **4–5 weeks** — while validating **100% of `full/arm`'s calm 2-DoF wrist (`a3`, `a4`, `mid-shell`, `mid-lid`, `end`, `arm-rs00-lathe` `chuk`)** before spending a dollar on `RS03`/`RS04` or `nerv-pro`.

**Design status:** CAD/STEP/STL verified (`lymb/mini/frame.loon`, `cover.loon`, `desk-base.loon`, `assembly.loon`). **Nothing ordered yet — complete Week 0 caliper checks before sending any STEP/DXF to fabrication.**

---

## 1. Path B Architecture Summary (100% L/R Symmetric)

| Joint | Function (Desk / Humanoid) | Motor | Owned / Buy | Key Structural Role |
|---|---|---|---|---|
| **J1** | Base yaw / shoulder pitch | **RobStride RS02** | Buy (1) | Bolted horizontally under 8 mm 6061 `j1-deck` (0 gravity load on desk) |
| **J2** | Shoulder pitch / shoulder roll | **RobStride RS06** | Buy (1) | **Kills the 1-min thermal cliff!** Holds **+0.53 kg w/ `gryp` (+0.98 kg bare)** continuously straight out; off-side `PAP2010` bush + 7075 turned pin |
| **J3** | Upper-arm roll (`175 mm` to J4) | **RobStride RS00** | **Owned (#1)** | Bolted to 8 mm edge-tapped 7075 `ring` between symmetric `arm-front`/`arm-rear` |
| **J4** | Elbow pitch | **RobStride RS00** | **Owned (#2)** | Mounted to flat 4 mm 7075 `elbow-leg`; drives flat 4.5 mm 7075 `a2-mini` (`SF > 5.5` at 14 N·m, zero 3D milling!) |
| **J6** | Wrist yaw (`±30°`) | **RobStride RS00** | Buy (1) | **1:1 shared `full/arm` calm wrist** (`a3` w/ thickened slanted corner + `mid-shell`/`mid-lid`) |
| **J7** | Wrist pitch (`±70°`) | **RobStride RS00** | Buy (1) | **1:1 shared `full/arm` calm wrist** (`a4` + `end` w/ rear cheek + `arm-rs00-lathe` `chuk`) |
| *(Tool)* | Quick-lock gripper (`gryp`) | **RobStride EL05** | **Owned (freed!)** | Dropping EL05 from J7 frees Cam's owned EL05 directly for `gryp`! |

**Geometry & Mass (verified from `vcad eval-json`):**
- Reach: `J2 → J4 = 175.0 mm`, `J4 → J6 = 74.0 mm` (leaves a **17 mm open bay** between J4 and J6 motors for the inline 4 A Littelfuse `0251004` holder + `R ≥ 9 mm` wire loop), `J6 → J7 = 62.0 mm`, `J7 → chuk lock = 38.5 mm` → **Total `J2 → lock = 349.5 mm`** (forearm/upper ratio `= 0.997`).
- Total custom + shared 7075 metal mass (`lymb/mini/frame.loon`, 17 parts): **`701 g`** (down from 987 g+ on the stop-laden 5-DoF mini arm; zero steel, zero 3003-O crush arcs, zero mechanical stop blocks, zero bent sheet, zero cut screws).

---

## 2. Complete `lymb mini` v2 BOM (Path B, Excluding Owned Bench Gear)

| Category | Item | File / Source | Qty | Est. Cheapest | Est. In-Stock | Notes |
|---|---|---|---:|---:|---:|---|
| **Motors** | RobStride **RS02** (J1) | `aifitlab` / `roboticscenter.ai` | 1 | $145 | $228 | Front mount only |
| | RobStride **RS06** (J2) | `aifitlab` (BO) / `roboticscenter.ai` | 1 | $210 | $312 | Eliminates 1-min thermal cliff |
| | RobStride **RS00** (J3, J4) | Already on bench | 2 | **$0** | **$0** | Owned (#1, #2) |
| | RobStride **RS00** (J6, J7) | `aifitlab` / `roboticscenter.ai` | 2 | $250 | $396 | Frees owned EL05 for `gryp`! |
| **Desk Base** | 5× flat 6061-T6 laser plates (`base-plate` 10 mm, `j1-deck` 8 mm, 2× `gusset` 8 mm, `bulkhead` 4 mm) + 2× heavy desk C-clamps | `lymb/mini/desk-base.loon` (SendCutSend) | 1 set | $45 | $45 | Zero welding/bending; edge-tap M5/M4 |
| **Arm Metal (7075-T651)** | `bracket`, `arm-front`, `arm-rear` (3 milled 7075 parts) | `lymb/mini/frame.loon` | 3 | $340 | $440 | 100% L/R symmetric, zero stop lugs |
| | `pin` (turned 7075-T6 hard-anodized) + `PAP2010` bush (`20×23×10` cut to 7 mm) | `lymb/mini/frame.loon` / 123bearing | 1+1 | $37 | $37 | `$1.09` bush, zero 42CrMo4 steel |
| | Flat 7075 plates/blocks/spacers: `ring` (8 mm), `block` (8 mm), `tie` (16 mm), `elbow-leg` (4 mm), `elbow-back` (4 mm), `a2-mini` (4.5 mm), 5 spacers (`s-j1/j2a/j2b/j3/j4`) | `lymb/mini/frame.loon` | 11 | $220 | $290 | Waterjet/2.5D plate + edge-tap; zero 3D milling on `a2-mini` |
| | Shared `full/arm` calm wrist metal: **`a3`** (thickened corner) + **`a4`** | `full/arm/forearm.loon` | 2 | $260 | $340 | Shared 1:1 with `rook full` & `lymb full`! |
| | Quick-lock arm half: **`arm-rs00-lathe`** `chuk` + latch pin/button + 3× leaf springs + pin holders | `mini/head/neck/chuk/arm-rs00-lathe.loon` | 1 set | $100 | $140 | Validates `chuk v3` immediately |
| **Fasteners** | Consolidated 12.9 M3/M4/M5 screw + hardened dowel pin kit (~10 SKUs, Section 3) + Loctite 243 | McMaster / Accu (order **after** Week 0 caliper!) | 1 lot | $50 | $50 | **Zero hand-cut screws** |
| **Wiring** | 16 AWG silicone (2 m), 26 AWG CAN (2 m), 20 AWG ETFE `M22759/44-20` (1 m), 6× `XT30(2+2)-F`, inline **4 A Littelfuse `0251004`** + holder, 120 Ω | DigiKey / Mouser | 1 lot | $60 | $60 | All rolling bends `R ≥ 9 mm` |
| **Bench Box** | 22 mm IDEC E-stop, 48 V DC contactor, Schurter `0031.1622` + 4/10/15 A DC fuses, 54 V active regen dump, isolated USB-CAN (if needed) | `lymb/bench/BENCH-BOX.md` | 1 set | $85 | $150 | Shared with `lymb full` |
| **Prints** | 1 kg spool ASA or PETG (1:1 wire mock-up + 11 smooth covers: 8 custom + 3 shared wrist) | `lymb/mini/cover.loon` | 1 kg | $27 | $27 | 24-station Hermite lofts — zero sanding steps |
| **TOTAL** | | | | **`~$1,830`** | **`~$2,515`** | Cheapest to all-in-stock range (`~$1,830–$2,550`) |

---

## 3. Consolidated Fastener Table (~10 Standard 12.9 SKUs — ZERO Cut Screws!)

**Rule:** Do **not** order screws until Week 0/Week 4 motor caliper measurements confirm every blind thread depth. All structural screws are **Class 12.9 steel** (DIN 912 / ISO 4762 SHCS or ISO 10642 90° FHCS; zero BHCS on structural joints; zero aluminum screws).

| SKU # | Standard | Size | Grade | Arm Qty | Desk Base Qty | Order Qty (+spare) | Exact Joints & Verified Engagement |
|---:|---|---|---|---:|---:|---:|---|
| **1** | ISO 10642 FHCS | **`M3 × 8`** | 12.9 | **30** | 0 | **40** | `elbow-leg → J4 RS00` (6, 4.0/5.5 mm), `a2-mini → J6 back` (4, 3.5/4.0 mm), `a3` (10) & `a4` (10) shared wrist |
| **2** | ISO 10642 FHCS | **`M3 × 10`** | 12.9 | **8** | 0 | **15** | `arm-front → J2 RS06 front` (8, 6.0/8.5 mm) |
| **3** | ISO 4762 SHCS | **`M3 × 10`** | 12.9 | **12** | 0 | **20** | `J3 ring → J3 RS00 front` (6, 2.5 mm cbore → 4.5/5.5 mm), `chuk → a4` (6, 4.5 mm in 7075) |
| **4** | ISO 10642 FHCS | **`M3 × 12`** | 12.9 | **6** | **9** | **20** | `a2-mini → J4 RS00 out` thru 4 mm `s-j4` (6, 3.5/5.0 mm), `j1-deck → J1 RS02 front` (9, 4.0/8.0 mm) |
| **5** | ISO 4762 SHCS | **`M3 × 20`** | 12.9 | **6** | 0 | **10** | `upper block → J3 RS00 out` thru 8 mm `s-j3` (6, 4.0/5.0 mm) |
| **6** | ISO 10642 FHCS | **`M4 × 10`** | 12.9 | **6** | 0 | **12** | `bracket rear leg → pin flange` (6, 5.0 mm in 7075) |
| **7** | ISO 10642 FHCS | **`M4 × 12`** | 12.9 | **8** | **4** | **18** | `elbow-leg/back → block & tie` (8, 8.0 mm in 7075), `bulkhead → gussets` (4, 8.0 mm in 6061) |
| **8** | ISO 10642 FHCS / SHCS | **`M4 × 14`** | 12.9 | **10** | 0 | **16** | `arm-front/rear → J3 ring` (4× FHCS, 10.0 mm in 7075), `bracket base → J1 RS02 out` thru 3 mm `s-j1` (6× SHCS, 5.0/6.0 mm) |
| **9** | ISO 10642 FHCS | **`M4 × 20`** | 12.9 | **6** | 0 | **10** | `bracket front leg → J2 RS06 out` thru `6+5 mm` spacers (6, **4.0/4.7 mm — NEVER LONGER!**) |
| **10** | ISO 10642 FHCS | **`M5 × 16`** | 12.9 | 0 | **8** | **12** | `base-plate` & `j1-deck → gussets` (8, 8.0 mm in 6061) |
| **11** | Torx PT / Plastics | **`M3 × 12`** | A2-70 | **11** | 0 | **20** | All printed cover lids (`turret` 2, `upper` 2, `elbow` 2, `fore-cheek` 2, shared `mid` 1 + spares) |
| **Pins** | ISO 8734 m6 | `Ø3×6` (6), `Ø3×10` (3), `Ø3×14` (3), `Ø4×10` (3), `Ø4×12` (3), `Ø4×20` (3) | 60 HRC | **21** | 0 | **30** | Hardened shear dowels on every motor output & bearing pin flange |

---

## 4. Week-0 Zero-Dollar Motor Caliper Sheet (Start Today!)

Measure Cam's **already-owned `2× RS00` + `1× EL05`** unplugged with digital calipers (no force; record results in `shared/motors/` before ordering any CNC metal). Repeat for `RS02` and `RS06` the day they arrive.

### Owned `2× RS00` (J3 & J4)
| # | Dimension | Expected (`robstride.loon`) | Stop / Redraw If | Unit #1 | Unit #2 |
|---:|---|---:|---|---|---|
| 1 | Front 6× M3 hole depth (Ø50.0 BCD) | `5.5 mm` (STEP) | `< 5.0 mm` | | |
| 2 | Back 4× M3 hole depth (Ø38.0 BCD) | `4.0 mm` | `< 3.8 mm` | | |
| 3 | Output disc 6× M3 hole depth (Ø27.0 BCD) | `5.0 mm` | `< 4.5 mm` | | |
| 4 | Output 3× Ø3.0 pin holes (Ø24.46 BCD, 3.0 deep) | `3.00 × 3.0` | `<2.95` or `>3.08` or `<2.8` deep | | |
| 5 | Body OD × length & output step | `Ø57.0 × 51.1`, step `1.0` | OD `>57.3` or step `<0.7` | | |
| 6 | Plugged `XT30(2+2)-F` radial protrusion + cable bend | `~11 mm` (unverified!) | Write exact mm for cover check | | |

### Owned `1× EL05` (Freed for `gryp` Gripper!)
| # | Dimension | Expected (`robstride.loon`) | Stop / Redraw If | Measured |
|---:|---|---:|---|---|
| 1 | Label check & body size | `EL05P`, `Ø46.0 × 44.0`, `242 g` | Wrong variant / voltage | |
| 2 | Output 6× M4 depth (Ø24.0 BCD) | `3.0 mm` | `< 2.8 mm` | |
| 3 | Output 3× Ø4.0 raised pins: BCD & height | **`Ø17.7` BCD**, `3.0 mm` tall | `>0.1 mm` off Ø17.7 or `>3.25` tall | |
| 4 | Back 4× M3 thread start offset & total depth | Thread starts `1.9 mm` in, `8.0` deep | Starts `>2.4 mm` in | |

### Arriving `1× RS06` (J2) & `1× RS02` (J1) — Day-1 Gate
- **`RS06` CRITICAL:** Measure turning-disc M4 hole depth (STEP = **`4.7 mm`** thru-threaded vs manual `6.0 mm`!) and test magnet on output disc & housing. Our `M4×20 FHCS` through `5 mm` bracket leg + `11 mm` spacers (`s-j2a` + `s-j2b`) gives exactly `4.0 mm` engagement — if real disc is `<4.5 mm`, add a `0.5 mm` shim.
- **`RS02` CRITICAL:** Verify fixed ring (`Ø43.0 × 3.5`), output disc pride (`+0.5 mm` above ring → `4.0 mm`), and 6× M4 output depth (`6.0 mm` STEP vs `7.0 mm` manual).

---

## 5. 1:1 Printable Plastic & Wire Mock-Up Instructions (Before CNC!)

Before spending a dollar on 7075 CNC machining, print a **1:1 full-arm plastic mock-up** on Cam's 3D printer (`~$27` ASA/PETG, 0.4 mm nozzle, 0.2 mm layers, 3 perimeters, 20% gyroid infill):

1. **Export mock-up STLs:**
   - Metal frame stand-ins: `VCAD_LOON_PATH=$PWD $VCAD export lymb/mini/frame.loon /tmp/mini_frame_mockup.stl` (or export individual parts to fit build plate).
   - Smooth covers: all 11 manifold STLs from `lymb/mini/cover.loon` (`turret-front/rear`, `upper-shell/lid`, `elbow-shell/lid`, `fore-collar/cheek`, shared `mid-shell/mid-lid/end`).
2. **Bolt real owned `2× RS00` motors into the printed J3 and J4 seats** and thread real harness wires (`16 AWG` silicone to J4, `20 AWG` ETFE `M22759/44-20` + `26 AWG` CAN after J4) with real `XT30(2+2)-F` plugs and the **inline 4 A Littelfuse `0251004` holder** zipped to `a2-mini`'s waist holes (`z = -212, x = ±12`).
3. **Verify physically before sending STEPs/DXFs out:**
   - Every moving hairpin bend maintains **`R ≥ 9 mm`** inside radius across `J1 ±180°`, `J2 -90..+90°`, `J3 ±150°`, `J4 -20..+120°`, `J6 ±30°`, `J7 ±70°`.
   - `XT30(2+2)-F` plugs clear `upper-shell`, `elbow-shell`, `fore-cheek`, and `mid-shell` cleanly at extreme angles.
   - `arm-rs00-lathe` `chuk` 4.6 mm pinhole release aligns with `end`'s button hole.

---

## 6. 4–5 Week Fast-Track Checklist to First `ipse` Closed-Loop Motion

- **Week 0 (2–3 days, `$0`):**
  - [ ] Complete Section 4 caliper sheet on owned `2× RS00 + 1× EL05` and log values in `shared/motors/`.
  - [ ] Bench-spin the 2 owned `RS00` motors on owned PSU (`48 V / 2 A CC`) + USB-CAN with **`ipse`**: confirm 1 Mbit/s MIT mode, `0x700B` (`limit_torque`) write/readback, `0x7017` (`limit_spd`), and CAN timeout behavior.
  - [ ] Check whether owned bench PSU reaches `48 V / 10 A` and owned USB-CAN is galvanically isolated.
- **Week 1 (Orders & 1:1 Mock-Up):**
  - [ ] Order `1× RS02`, `1× RS06`, `2× RS00`, plus `lymb/mini/desk-base.loon` laser plates (SendCutSend `~$45`), plus `BENCH-BOX.md` safety/fuse/regen parts (`~$85–$150`).
  - [ ] Print 1:1 plastic + wire mock-up from `lymb/mini/frame.loon` + `lymb/mini/cover.loon`; test real `RS00` plugs, `R ≥ 9 mm` wire loops, and inline 4 A fuse bay.
- **Weeks 2–3 (Machining & Bench Box):**
  - [ ] Export strict-BRep STEPs (`$VCAD export --strict-brep lymb/mini/frame.loon ...` + `full/arm/forearm.loon` for `a3`/`a4`) and submit for 7075-T651 CNC/waterjet + `arm-rs00-lathe` lathe quote/cut.
  - [ ] Assemble and test the 48 V bench safety box (verify 54.0 V active regen clamp trip before connecting any motor!).
  - [ ] Print final ASA smooth covers (`lymb/mini/cover.loon`) — zero sanding required on the 24-station Hermite lofts!
- **Week 4 (Caliper Gate & Mechanical Assembly):**
  - [ ] Day-1 caliper check on arriving `RS02` + `RS06` (verify RS06 `4.7 mm` disc depth!).
  - [ ] Order Section 3 consolidated 12.9 screw + dowel pin kit (2-day shipping).
  - [ ] Assemble desk pedestal + `lymb mini` v2 frame with Loctite 243; dry-sweep all 6 joints by hand (`J1 ±180°`, `J2 -90..+90°`, `J3 ±150°`, `J4 -20..+120°`, `J6 ±30°`, `J7 ±70°`) confirming zero binding and zero wire pinch.
- **Week 5 (First Closed-Loop `ipse` Motion & Calibration):**
  - [ ] Power up with **4 A** fuse & `4.0 A` PSU CC limit → verify all 6 motors enumerate → enforce `0x700B` / `0x7017` / timeout readback gate.
  - [ ] Run slow zero-load joint sweeps → swap to **10 A** fuse → run 50-pose gravity, sag, and sim-to-real calibration (`ε` gate: `≤ 1.4 mm RMS` at 0 kg and 0.3–0.5 kg!).
  - [ ] Mount `gryp` (built with Cam's freed owned `EL05`!) onto `chuk v3` and run full 6-DoF pick-and-place under `ipse`.
