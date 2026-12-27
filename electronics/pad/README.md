# Wireless floor charging pad — transmitter electronics (`pad-tx`)

**Draft v1, routed on 4 layers, passing KiCad 10.0.9 ERC and DRC. Nothing is measured, ordered, or built.**

- [`pad-tx.loon`](pad-tx.loon): complete schematic, placement, and routed copper (144 footprints, 86 nets, 140 × 95 mm, 4 layers).
- [`build.sh`](build.sh) exports `.vcad`, `.kicad_pcb`, and `.kicad_sch` and runs `polarity-check`, `net-check`, `pad-check`, KiCad 10.0.9 ERC, and [`drc.sh`](drc.sh).
- [`foot-rx/`](foot-rx/): compact foot receiver & charge-control PCB (68 × 74 mm) that mounts above the 7075 foot plate inside the shoe.
- [`sim/`](sim/): TypeScript Neumann coil/tank/thermal model ([`wpt-model.ts`](sim/wpt-model.ts)) and `ngspice` time-domain simulation ([`wpt_channel.cir`](sim/wpt_channel.cir)).
- Mechanical floor pad enclosure: [`full/pad/`](../../full/pad/).

## Bought 48 V mains supply
No AC offline converter is designed here. To eliminate any raised rear PSU hump and keep the entire floor pad completely flat (38 mm total height with a 360° integrated ramp), the pad uses **two 31 mm ultra-slim fanless Mean Well UHP-500-48** PSUs (one per foot channel, 1000 W total) bolted directly underneath the standing deck onto the aluminum cold plate:

| Model | Output | 115 VAC derating | Efficiency | Size (mm) | Cooling | Approx. price | Datasheet |
|---|---|---|---:|---|---|---:|---|
| **2 × Mean Well UHP-500-48** (selected, 1/foot) | 48 VDC, 10.4 A × 2 = **20.8 A, 1008 W** | 90% (**900 W** / 450 W ea) | 95.0% | **232 × 81 × 31** (each) | Fanless conduction | **~$210 pair** (~$105 ea, DigiKey `1866-5081-ND` / `7705051`) | [UHP-500-spec.pdf](https://www.meanwell.com/Upload/PDF/UHP-500/UHP-500-spec.pdf) |
| Mean Well UHP-1000-48 (single-brick / bench alt) | 48 VDC, 21 A, 1008 W | 90% (900 W) | 96.0% | 240 × 115 × 41 | Fanless conduction | ~$266 (DigiKey `1866-5589-ND`) | [UHP-1000-spec.pdf](https://www.meanwell.com/Upload/PDF/UHP-1000/UHP-1000-spec.pdf) |

At 600 W delivered to the robot (300 W per foot), calculated 48 V bus draw is **~642 W (~321 W / 6.7 A per foot)** — **64% of the UHP-500-48 pair's rating** (71% of their 115 VAC derated rating), completely silent and dust-free with no floor-level cooling fan.

## Transmitter architecture (two independent 300 W channels)
Channels **A (left foot)** and **B (right foot)** share only the 48 V input connector (`J1`, Amass XT90PW-M) and controller/aux rail (`U1` LM5164DDA → +12 V, `U2` AMS1117-3.3 → +3.3 V, `U3` STM32G030K8Tx). Each channel has its own fuse (`F1`/`F2`), DC input shunt (`RS1`/`RS3`), 48 V polymer bulk bank, full-bridge inverter, tank current sense, resonant capacitor bank, coil terminal, and coil NTC header — so **a single coil pair can be bench-tested on a table first** from a 48 V lab supply.

| Block | Per channel | Part | Key ratings / notes |
|---|---|---|---|
| Input fuse | 1 | Bel `0680L9150` (15 A slow, 125 VDC, 2410) | Same footprint as `nerv-pro` fuses |
| DC input FOD sense | 1 + 1 | Vishay `WSK25125L000FEA` (5 mΩ Kelvin) + TI `INA240A2D` (50 V/V) | Measures DC input power for Foreign Object Detection (FOD) |
| Full-bridge inverter | 4 | Infineon `BSC035N10NS5` (100 V, 3.5 mΩ, TDSON-8) | 100–140 kHz phase-shifted ZVS modulation; 1.5 W total FET loss/ch |
| Half-bridge gate drivers | 2 | TI `UCC27211D` (120 V, 4 A, SOIC-8) | 200 ns dead-time from STM32G0 TIM1; bootstrap diode integrated |
| Primary tank current sense | 1 + 1 | Vishay `WSK25125L000FEA` (5 mΩ) + TI `INA240A1D` (20 V/V, mid-biased +3V3/2) | 0.10 V/A bidirectional tank current telemetry |
| Hardware OCP (foot-lift protection) | 1 + 1 | TI `TLV1805DBVR` + `LM4050AIM3-5.0` ref (`U4`) + `2N7002` | **Hardware-independent 15.2 A pk trip** pulling STM32G0 `TIM1_BKIN` low in < 200 ns (required because SS primary current surges if a foot lifts mid-charge) |
| Series resonant cap bank (`C1 = 166 nF`) | 7 + 1 | 7 × 22 nF + 1 × 12 nF **630 V C0G (NP0)** 1812 (TDK `C4532C0G2J223J`/`123J`) | Simulated stress: 8.5–9.5 A rms (~1.1 A/cap), 82–94 Vrms / **115–123 Vpk** (**5.1× voltage margin**); zero thermal drift |
| TX coil (wound, mounted in pad deck) | 1 | 10 turns, OD 126 / ID 54 mm, **500 × 0.071 mm Litz** (~2.45 mm OD) over Ø134 × 3 mm **TDK PC95** ferrite | Connected via 5.08 mm 17.5 A Phoenix terminal block (`J2`/`J3`) |
| Coil thermal sense | 1 | 10 kΩ B3950 NTC header (`J4`/`J5`) | Bonded to TX ferrite plate; software + FOD cutoff > 65 °C |

## Coil pair & Series-Series simulation results (`sim/`)
Calculated by [`sim/wpt-model.ts`](sim/wpt-model.ts) (Neumann loop-pair mutual inductance integral + conservative Litz proximity factor $F_r = 1.45$) and verified in time-domain transient SPICE via [`sim/wpt_channel.cir`](sim/wpt_channel.cir) (`ngspice`):

| Operating case (10T TX 126/54 mm, 10T RX 106/46 mm, $f_0 = 100\text{ kHz}$, $f_{\text{sw}} = 104\text{ kHz}$) | $k$ | $I_{1,\text{rms}}$ | $I_{2,\text{rms}}$ | $V_{C1,\text{pk}}$ | $V_{C2,\text{pk}}$ | $V_{\text{rect}}$ | $P_{\text{rect}}$ | Link eff. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Nominal: 10 mm gap, 0 mm offset (`ngspice`, phase shift 0.14) | 0.657 | 8.55 A | 6.89 A | 115.2 V | 68.5 V | 53.3 V | **302.4 W** | **96.5%** |
| Misaligned: 10 mm gap, ±10 mm offset (`ngspice`, same phase shift) | 0.628 | 9.14 A | 7.15 A | 122.8 V | — | 54.7 V | **318.0 W** | **93.6%** |
| Foot-lift fault: $k \to 0.08$ unmitigated (`ngspice`) | 0.080 | **76.8 A pk** | — | — | — | — | — | **HW OCP trips @ 15.2 A pk** |

End-to-end calculated efficiency at 300 W/foot (including ferrite/Al shield eddy estimate, BQ/buck stage, ideal diode, knee wires, and Mean Well UHP-1000-48 at 95.5%): **93.5% (48 V → battery)**, **89.3% (wall AC → battery)**.

## Checks run
- `electronics/pad/build.sh`:
  - `polarity-check`: **0 backwards, 0 on the wrong symbol**
  - `net-check`: **419/419 pins match**, 0 wrong, 0 unexplained (`pad-tx.nets.read.json`)
  - `pad-check`: **506/506 pads match**, 0 wrong, 0 not checked
  - KiCad 10.0.9 ERC: **0 violations**
  - KiCad 10.0.9 DRC (`drc.sh`, zones refilled): **0 errors, 0 unconnected** (rule-proof test: 499 clearance errors when `PWR` set to 5 mm)

## Calculated vs. needs real bench measurement
| Item | Status | What must be measured before ordering production boards or printing the full pad |
|---|---|---|
| Self-inductance $L_1, L_2$ & mutual inductance $M(z, \Delta r)$ | **Calculated** (Neumann air integral × analytical PC95 ferrite factor 1.52–1.62) | Wind **one single TX/RX coil pair** over 3 mm PC95 ferrite + 1 mm Al shield + real 7075 foot-plate mockup above; measure $L_1, L_2, M, R_{\text{ac}}$ on LCR meter at 100 kHz across 9–11 mm gap and ±10 mm offset, then trim `C1`/`C2` bank values |
| Eddy-current heating in ankle steel pins & 7075 foot plate | **Estimated** (0.9 W assumed behind 3 mm PC95 + 1 mm Al shield) | Thermal camera test on single bench coil pair with foot metal mockup above it at 300 W for 45 min |
| Power copper ampacity & via stitching | **Routed 0.35 mm default PWR class** (DRC clean, logical connectivity verified) | Before fab order, widen heavy 10 A primary tracks (`VIN48`, `A/B_VBUS`, `SWA/B`, `TANK_IN`, `COIL_P`) into 2 oz outer/inner copper pours and run `shared/via-check` & `shared/metal-check` |
| Foreign Object Detection (FOD) thresholds | **Architecture defined** (`INA240A2D` DC power + coil NTC) | Calibrate ping impedance & loss delta on bench with coin/key/foil placed on pad top |
| Custom symbol verification (`DECISIONS.md`) | **1 custom symbol (`pad:UCC27211D`)** on standard KiCad `SOIC-8` footprint | Second engineer to verify `pad.kicad_sym` pins 1–8 against TI SLUSAD0 datasheet and `AMASS_XT90PW_M_2026` polarity before ordering |
