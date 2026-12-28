# Foot wireless receiver & charge-control PCB (`foot-rx`)

**Pre-fab v1 verified in repo; fab deferred off v1 critical path (Cam approved 2026-12-28).** Routed on 4 layers with 2 oz outer / 1–2 oz inner heavy power copper, passing KiCad 10.0.9 ERC/DRC and all Muni ECAD checks. Wireless pad fabrication is deferred until `rook full` walks on its wired rear `XT60E-F` charge port. **Nothing is measured, ordered, or built.**

- [`foot-rx.loon`](foot-rx.loon): complete schematic, placement, and routed heavy copper (108 footprints, 54 nets, 68 × 74 mm, 4 layers: `F.Cu` 2 oz power buses + signals, `In1.Cu` solid `RX_GND` plane, `In2.Cu` 26 heavy power planes, flat `B.Cu` 2 oz `RX_GND` thermal face + signals).
- [`build.sh`](build.sh) exports `.vcad`, `.kicad_pcb`, and `.kicad_sch` and runs `polarity-check`, `net-check`, `pad-check`, KiCad 10.0.9 ERC, [`drc.sh`](drc.sh) (KiCad DRC + 5 mm rule-proof, `metal-check --filled`, `via-check`, `thin-check`), and `copper-check`.

## Mechanical fit & thermal path (verified against `full/frame/foot.loon` and `full/leg/cover/skin/foot_in.loon`)
- **Board size:** `68.0 × 74.0 mm` (single-sided top placement, completely flat bottom copper `B.Cu`).
- **Location inside foot:** Forefoot bay directly on top of the 7 mm 7075 aluminum `foot-plate` (`z = -38.0`), occupying `x = [65..133] mm, y = [-37..+37] mm` in the foot coordinate frame.
  - Clears `front-block` (`x <= 62.0`) by **3 mm**.
  - Verified against `full/leg/cover/skin/foot_in.loon` loft rings: **≥ 18.6 mm vertical clearance** above the foot plate over the full footprint (max component height is 12.6 mm polymer cap + 1.6 mm PCB + 1.5 mm thermal pad = **15.7 mm**, leaving **≥ 2.9 mm** air clearance to the inner shoe upper; 6.5 mm inductor leaves > 10 mm).
  - Coil input terminal `J1` sits near foot `x = 125` (right beside `foot-plate`'s Ø9 mm coil wire pass-through hole at `(111, 0)`).
  - DC output connector `J2` (`AMASS_XT30PW-M`) exits straight rearward (`x = 65`) over `front-block` up the shin's front ankle loop.
  - **Mirror-symmetric on `y = 0`**: the exact same PCB fits **both left and right feet**.
- **Thermal path:** Flat `B.Cu` couples via a 1.5 mm 3 W/m·K silicone thermal pad directly into the 466 g 7075 aluminum `foot-plate` (connected to heel/toe pads and ankle blocks, 1.40 kg aluminum frame total).

## Isolation & hardware-independent safety protections
Per [`full/WIRELESS.md`](../../../full/WIRELESS.md) and [`DECISIONS.md`](../../../DECISIONS.md):
- **Isolated charging return (`RX_GND` / `CHG_NEG`):** Never connected to foot frame metal or `nerv pro` GND. Two dedicated DC wires per foot (`J2`, XT30) run up the ankle loop, through the knee's parallel AWG 20 wires, straight to the battery pack's own charging input.
- **No protection relies on firmware alone:**

| Protection | Firmware regulation (`U3` STM32G030K8Tx) | Independent hardware protection |
|---|---|---|
| **7.0 A knee-wire current limit** | CC loop regulates to **6.8 A** via `RS1` (10 mΩ Kelvin) + `U5` (`INA240A1D`, 0.20 V/A) | `U9` (`TLV1805DBVR` + `LM4050-5.0` ref) trips at **7.05 A** → asserts `HW_FAULT` (turns off back-to-back disconnect `Q3A`+`Q3B` via `Q6` + `U6` + pulls `TIM1_BKIN` low) + `F1` 10 A slow fuse |
| **50.4 V 12S Li-ion ceiling (OVP)** | CV loop regulates to **50.2 V** via `R12`/`R13` divider | `U7` (`TLV1805DBVR` + 0.1% `R15`/`R16` 200k/21.8k + `LM4050-5.0`) trips at **50.87 V** → asserts `HW_FAULT` (blocks forward fault current even if buck HS FET `Q1` shorts!) + `D6` `8.0SMDJ51CA` pack-side TVS |
| **Thermal cutoff (OTP)** | Monitors `TH1` (10 kΩ B3950 NTC near rectifier) | `U10` (`TLV1805DBVR`) trips at **75 °C** PCB temp → asserts `HW_FAULT` |
| **Bidirectional disconnect (reverse & forward fault blocking)** | Buck PWM off | Back-to-back common-source N-FETs **`Q3A` + `Q3B`** (`CSD19532Q5B`, common source `ID_SRC`, opposing body diodes) driven by `U6` (`LM5050-1`) via `R34 (100k) ‖ D13 (BAV21WS)` + `D12` (`BZT52C15` 15 V `V_GS` clamp) + `Q6` (`DMN10H220L-7` 100 V N-FET pulling `Q3_G` to `RX_GND` in < 200 ns on `HW_FAULT`): blocks BOTH reverse battery discharge off-pad AND forward OVP/OCP/OTP fault current into `VCHG_OUT` |
| **End-of-charge / fault signaling to pad** | `Q4` (`2N7002`) + `R1` (220 Ω 1 W) ASK load-modulation pulse | `D5` (`SMDJ58CA`) clamps `VRECT` transients below 64 V |

## Power stages & thermal budget (~15 W foot limit)
| Stage | Parts | Calculated loss @ 300 W (6.52 A @ 46 V) |
|---|---|---:|
| Foot RX coil + ferrite + Al shield (in sole bay) | 10T `400 × 0.071 mm` Litz, 3 mm PC95, 1 mm Al | 2.89 W (coil Cu 1.99 W + ferrite/Al 0.90 W est.) |
| Resonant tank `C2 = 198 nF` | 9 × 22 nF 630 V C0G 1812 (`C1`–`C9`) | 0.05 W (~0.77 A rms, 69 Vpk per cap) |
| Full-bridge rectifier | 4 × `SBR10U100P5` (100 V 10 A low-$V_f$, PowerDI-5) | 5.51 W (~1.38 W per diode into Al foot plate) |
| Synchronous buck charger | 2 × `CSD19532Q5B` + `UCC27211DR` + Bourns `SRP1265A-100M` (10 µH, 16 A sat) | ~2.40 W (single-stage sync buck from 54 V → 46 V, ~99.2% core) |
| Back-to-back ideal diode + shunt + aux rails | 2 × `CSD19532Q5B` (`Q3A`+`Q3B`, 9.8 mΩ total) + 10 mΩ `WSK2512` + `LM5164DDA`/`AMS1117-3.3` | 1.06 W |
| **Total foot heat** | | **~11.9 W** (well inside the ~15 W foot budget) |

Calculated steady-state temperatures @ 25 °C ambient (conservative `1.8 K/W` frame-to-ambient): aluminum foot frame **~46 °C**, PCB **~49 °C**, rectifier diode junction **~60 °C** (rated 150 °C).

## Heavy 2 oz power copper & checks run
- **Build-up:** 4 layers, **2 oz outer (`F.Cu`/`B.Cu`) / 1–2 oz inner (`In1.Cu` solid `RX_GND`, `In2.Cu` 26 power planes)**, compact 0.90 mm-pitch filled/capped thermal & power via arrays under `D1`–`D4`, `Q1`–`Q2`, `Q3A`–`Q3B`, `RS1`, `L1`, `C10`/`C11`/`C17` into the flat `B.Cu` thermal face. All 7 A paths (`AC_IN1`, `AC_A`, `AC_B`, `VRECT`, `BK_SW`, `VBK_OUT`, `VCHG_SW`, `ID_SRC`, `VCHG_OUT`, `CHG_POS`, `RX_GND`) run on 1.6–2.0 mm `F.Cu` buses and `In2.Cu` planes at **0.6–1.4 A/via** (limit 3.5 A/via).
- `electronics/pad/foot-rx/build.sh` (all 9 Muni & KiCad checks pass with 0 errors):
  - `polarity-check`: **0 backwards, 0 on the wrong symbol**
  - `net-check`: **287/287 pins match**, 0 wrong, 0 unexplained (`foot-rx.nets.read.json`)
  - `pad-check`: **0 wrong, 0 not checked**
  - KiCad 10.0.9 ERC: **0 violations**
  - KiCad 10.0.9 DRC (`drc.sh`, zones refilled): **0 errors, 0 unconnected** (rule-proof test: 499 clearance errors when `PWR` set to 5 mm)
  - `metal-check --filled`: **108 parts, 95 neighbours, 0 too close**
  - `via-check`: **19/19 power paths PASS** (0.6–1.4 A/via, limit 3.5 A/via; config [`foot-rx.current.json`](foot-rx.current.json))
  - `thin-check`: **11 power nets, 82 pads, 0 nets wrong** (12 sense/aux pads explicitly documented in [`foot-rx.thin.json`](foot-rx.thin.json))
  - `copper-check`: **404/404 vias kept, 499/499 traces kept, 26/26 areas kept, 0 vias on foreign copper**

## Symbol & footprint second-eye verification
- **`pad:UCC27211D` (`U4`):** Verified 8/8 pins against TI `SLUSAT7H` (Rev. Sept 2025, pp. 3–4, 30, 48): `1=VDD, 2=HB, 3=HO, 4=HS, 5=HI, 6=LI, 7=VSS, 8=LO`. Active tape-and-reel MPN is **`UCC27211DR`** (tube `UCC27211D` is Obsolete).
- **`AMASS_XT30PW-M_1x02_P2.50mm_Horizontal` (`J2`):** Inspected KiCad 10 footprint directly: actual pin pitch is **5.00 mm** (KiCad's `P2.50mm` filename is a misnomer; `pad 1` at `(0,0)` with `"-"` silkscreen, `pad 2` at `(-5,0)` with `"+"` silkscreen, Ø1.9 mm drill, 3.5 mm pad, 2× Ø1.0 mm mounting holes at 11.0 mm spacing / 10.0 mm setback). `J2` nets (`1=RX_GND`, `2=CHG_POS`) match KiCad's pads & silkscreen; still verify the molded `+`/`-` marks on the physical Amass XT30PW-M part before soldering.

## Open before ordering
- [x] Widen high-current 7 A paths (`AC_IN1`, `AC_A/B`, `VRECT`, `BK_SW`, `VBK_OUT`, `VCHG_SW`, `VCHG_OUT`, `CHG_POS`) to 2 oz copper pours with thermal via arrays under `D1`–`D4` and `Q1`–`Q3`, and run `shared/via-check`, `shared/metal-check`, `shared/thin-check`, and `shared/copper-check`.
- [x] Verify `pad:UCC27211D` pinout (`SLUSAT7H`, active MPN `UCC27211DR`) and `AMASS_XT30PW-M` footprint pitch/polarity (`pad 1 = -`, `pad 2 = +`).
- [ ] Verify molded `+`/`-` marks on the real physical `AMASS_XT30PW-M` (`J2`) part before soldering.
- [ ] Confirm `SBR10U100P5` vs `V15P10` forward voltage & thermal rise on the first single-coil bench test at 300 W for 45 minutes inside a closed TPU/PETG shoe mockup.
