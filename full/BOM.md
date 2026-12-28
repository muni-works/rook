# rook full: parts list, whole robot

**A verified fab-ready BOM, not an order.** Nothing here is released to be made or bought. Every metal part stays a draft until its exported STEP/DXF and the real motors, rod ends, and charging plug are measured on the bench.

Prices are single-unit USD without shipping and tax, verified 2026-12-27 unless noted. **my guess** = no machine shop quoted yet. **est.** = distributor midpoint or sub-BOM rollup.

## Cost rollup (one complete robot)

| Category | Status | Subtotal (USD) | Notes |
|---|---|---:|---|
| 31 body joint motors (RS04, RS03, RS06, RS00) | In-stock shop price | 9,174.00 | Robotics Center (all 4 types) |
| 2 neck motors (RS05) + 2 hand motors (EL05) | Est. | 560.00 | [head/README.md](head/README.md), [hand/BOM.md](hand/BOM.md) |
| Bearings, rod ends & sleeve bushings | SKU + datasheet locked | 706.50 | All load & tilt gates verified |
| 12S8P 21700 battery pack (1.73 kWh, 100 A BMS) | Cell + BMS SKU locked | 1,078.04 | Fits `≤ 140 × 124 × 227 mm` |
| External 50.4 V 18 A charger (`NPB-1200-48`) | SKU + datasheet locked | 265.00 | Mean Well UL/CE programmable |
| Power board (`nerv-pro`, 6-layer 1 oz PCBA) | Est. (1-robot share) | 750.00 | [electronics/nerv-pro/](../electronics/nerv-pro/) — single unified 6L PCB across `rook full` & `rook mini` (DNP variant for mini; 0 consigned parts) |
| Brake resistors, fans, plugs, robot wire & thermal | SKU + datasheet locked | 693.50 | Continuous-flex wire, Chomerics gel, NT-H2 |
| Covers (ASA/PETG/TPU filament) & waist stretch fabric | SKU locked | 229.00 | In-house FDM + Seattle Fabrics spandex (`hip` cover `carrier` 2× symmetric, rotated 180° Z) |
| Tallied fasteners, pins & hardware (+15% spares) | Audited (`bom_audit.ts`) | 295.12 | 89 SKUs, 1,299 robot pcs (1,574 w/ spares) |
| Head compute/cameras/audio & 2× hand sub-BOMs | Sub-BOM rollup (est.) | 886.00 | Excl. motors & fasteners counted above |
| **Subtotal — bought & in-house items** | **SKU-locked / est.** | **14,637.16** | **No remaining `open` items** |
| Custom metal frame (hips, legs, feet, waist, chest, arms, neck) | **my guess (quote needed)** | ~11,940.00 | Formal CNC + laser quotes required |
| **Whole-robot prototype estimate** | **Excl. shipping & tax** | **~26,577** | Likely **$24k–$30k** once CNC is quoted |
| *Optional (fab deferred):* Wireless floor charging pad (`full/pad/`) | Deferred until walk on wired `XT60E-F` | ~1,110.00 | 2× `UHP-500-48`, `pad-tx`, 2× `foot-rx`, coils (foot coil bay stays reserved) |

## Motors

| Motor | Where | Pieces | Unit price (in stock) | Line (USD) |
|---|---|---:|---:|---:|
| RobStride RS04 | hips 6, knees 4, waist lean 2 | 12 | [$330](https://www.roboticscenter.ai/store/product/robstride-04) | 3,960.00 |
| RobStride RS03 | waist turn 1, shoulders 4 | 5 | [$306](https://www.roboticscenter.ai/store/product/robstride-03/), 2026-12-26 | 1,530.00 |
| RobStride RS06 | ankles 4, upper arm turn 2, elbows 2 | 8 | [$312](https://www.roboticscenter.ai/store/product/robstride-06), 2026-12-26 | 2,496.00 |
| RobStride RS00 | forearm turn 2, wrists 4 | 6 | [$198](https://www.roboticscenter.ai/store/product/robstride-00), 2026-12-26 | 1,188.00 |
| **Body joints** | | **31** | | **9,174.00** |
| RobStride RS05 | neck turn + nod ([head/README.md](head/README.md)) | 2 | ~$160 est. | ~320.00 |
| RobStride EL05 (EduLite 05) | hands ([hand/BOM.md](hand/BOM.md)) | 2 | ~$120 est. | ~240.00 |
| **All actuators** | | **35** | | **~9,734.00** |

## Custom Metal Parts

Pieces per robot. Materials, tolerances, and screw lengths are documented in each drawing header. **All machining prices below are `my guess` until shop quotes return.**

| Subsystem | Parts per robot | Drawing | Est. fab (my guess) |
|---|---|---|---:|
| Pelvis and hips | pelvis tube 1, pelvis ring 2 (identical), hip arm 2 (100% symmetric, rotated 180° Z), monolithic `hip-bracket` 2 (7075 CNC, 100% L/R symmetric; merges old bracket-tube + bracket-hub + 2× ring), drive sheet 30, spacer 6, washer 6 | [hip.loon](frame/hip.loon) | ~1,800 |
| Thighs & shins | thigh tube 2, head 2, fork block 2, `fork-plate` 2× out + 2× in (chiral: `fork-plate-out`, `fork-plate-in`), `knee-disc` 4 (flat laser-cut 4.0 mm 7075-T6, nested w/ `shin-sheet`/`knee-plate`, zero lathe work), knee tube 2, `knee-plate` 4 (flip-invariant, 1 SKU), shin block 2, shin sheets 4 (2× `-a`, 2× `-b`), box 2 | [thigh.loon](frame/thigh.loon), [shin.loon](frame/shin.loon) | ~2,600 |
| Ankles | upper rod 2, lower rod 2, crank 4, crank pin 4, rod pin 4 | [ankle-rods.loon](frame/ankle-rods.loon) | 610 |
| Feet | foot plate 2, heel pad 2, toe pad 2, front block 2, rear block 2, cross 2, pin 2 | [foot.loon](frame/foot.loon) | 1,210 |
| Waist | `waist-saddle` 2 (100% symmetric, rotated 180° Z), motor holder 1, keeper 1, hub 1, clamp 1, spacer 1, drive sheet 5, cross 1, yoke 1, stop plate 1, washer 2, crank 2, rod 2 | [waist.loon](frame/waist.loon) | 1,240 |
| Chest | 22 flat/bar/turned parts + bent 5052 plug-holder (`resistor-plate` 2×, `resistor-block` 4×, and 4× Al spacers deleted; brake resistors bolt directly to `chest-floor` 3 mm 7075 heatsink wings) | [chest.loon](frame/chest.loon), [SIZE.md](SIZE.md#chest-the-metal) | ~1,400 |
| Arms (both) | 1.05 kg finished 7075 per arm (~$480 raw plate + CNC/laser) | [arm/PARTS.md](arm/PARTS.md) | ~2,480 |
| Neck & chuks | tray, chuk plate, sleeves, pivot, chest/arm chuk halves, 17-4PH latches, 17-7PH springs | [../mini/head/PARTS.md](../mini/head/PARTS.md) | ~600 |
| **Metal fab subtotal** | | | **~11,940** |

## Bearings, Rod Ends & Sleeve Bushings (bought — datasheet gates resolved)

All four mechanical datasheet gates (`GE 6 FW` tilt angle, `M6` waist rod end head/neck clearance, `61816-2RS` static load $C_0 \ge 13.3\text{ kN}$, and sleeve bushings) are resolved below. Hardened ISO 8734 dowel pins (`4 m6 × 14`, `4 m6 × 30`, plus ankle/arm/hand pins) are tallied in the Fastener Order Table so they are not double-counted.

| Item & Role | Selected MPN & Maker | Verified Datasheet Specs | Where | Qty | Unit (USD) | Line (USD) |
|---|---|---|---|---:|---:|---:|
| Thin-section ball bearing `80 × 100 × 10` | **NSK `6816DDU`** *(alt: FAG `61816-2RSR-Y`)* | **$C_{0r} = 14.5\text{ kN}$** ($C_r = 13.9\text{ kN}$), sealed; FAG alt $C_{0r} = 13.8\text{ kN}$. Both clear $\ge 13.3\text{ kN}$ gate (**avoid SKF `61816-2RS1`**, $C_0 = 11.2\text{–}13.2\text{ kN}$). [NSK](https://www.nsk.com/) | hips 6, waist turn 1 | 7 | 55.00 | 385.00 |
| Spherical plain bearing `6 × 14 × 6` | **Schaeffler INA `GE6-UK`** *(alt: SKF `GE 6 C`)* | ISO 12240-1 Series E, maintenance-free PTFE composite, $B = 6$, $C = 4$, $d_K = 10$, $C_r = 3.6\text{ kN}$, $C_{0r} = 9.0\text{ kN}$, $\alpha = 13^\circ$ (needs $\le 0.59^\circ$). [Schaeffler](https://medias.schaeffler.com/) | ankle rods, upper | 4 | 16.00 | 64.00 |
| Wide spherical plain bearing `6 × 16 × 9` | **Schaeffler INA `GE6-FW`** | ISO 12240-1 Series G, maintenance-free PTFE composite, $B = 9$, $C = 5$, $d_K = 13$, $C_r = 5.85\text{ kN}$, $C_{0r} = 14.6\text{ kN}$ (7.7× static margin), **official $\alpha = 21^\circ$** ([Schaeffler p/347144](https://medias.schaeffler.com/en/product/rotary/plain-bearings/spherical-plain-bearings/radial-spherical-plain-bearings/ge6-fw/p/347144)). *Gate fix applied:* `ankle-rods.loon` twist-stop stepped +0.335 mm (`r = 6..9`, 0.165 mm gap, exact B-rep STEP verified) + eyes parallel-milled → max twisted tilt **$\le 20.89^\circ < 21^\circ$** | ankle rods, lower | 4 | 18.00 | 72.00 |
| Heavy-duty M6 male rod end, PTFE-lined | **Aurora Bearing `AM-M6T`** *(commercial alt: `MM-M6T`, ~$22)* | M6×1.0 RH male, alloy steel body, AT1400 PTFE liner, **$B = 9.0\text{ mm}$**, $H = 7.0\text{ mm}$, **$D = 19.0\text{ mm}$**, $A = 36\text{ mm}$, $C_0 = 17.72\text{ kN}$ (`MM-M6T`: $7.3\text{ kN}$ vs 1.93 kN load). Ø6 mm male shank transitions out of 19 mm head ($r = 9.5\text{ mm}$) well under the Ø10 mm neck limit from 9 mm outward; clears `lean-crank` Ø20 mm pocket by 0.5 mm radially. *(Note: ISO Series K `GAKR6-PW` / `FLURO GAXSW 6` have $d_2 = 20\text{ mm}$ = 0 mm crank air.)* [Aurora](https://www.aurorabearing.com/) | waist lean rods | 4 | 35.00 | 140.00 |
| Flanged sleeve `14 × 16 × 17` | **SKF `PCMF 141617 E`** *(alt: INA `EGF14170-E40`, igus `GFM-1416-17`)* | ISO 3547 PTFE/steel backing, flange Ø22 × 1 mm, maintenance-free. [SKF](https://www.skf.com/) | ankle cross | 4 | 3.00 | 12.00 |
| Flanged sleeve `12 × 14 × 15` | **SKF `PCMF 121415 E`** *(alt: INA `EGF12150-E40`, igus `GFM-1214-15`)* | ISO 3547 PTFE/steel backing, flange Ø20 × 1 mm, $C_r = 12.5\text{ kN}$, $C_{0r} = 39\text{ kN}$. [SKF](https://www.skf.com/) | ankle front block | 2 | 6.00 | 12.00 |
| Flanged sleeve `12 × 14 × 12` | **SKF `PCMF 121412 E`** *(alt: INA `EGF12120-E40`, igus `GFM-1214-12`)* | ISO 3547 PTFE/steel backing, flange Ø20 × 1 mm. [SKF](https://www.skf.com/) | ankle rear block | 2 | 3.00 | 6.00 |
| Straight sleeve `10 × 12 × 10` | **Schaeffler INA `EGB1010-E40`** *(alt: SKF `PCM 101210 E`)* | DIN 1494 / ISO 3547 steel-backed PTFE composite, $C_r = 14\text{ kN}$, $C_{0r} = 25\text{ kN}$ (max waist stress 34 MPa). [Schaeffler](https://medias.schaeffler.com/) | waist cross | 4 | 1.80 | 7.20 |
| Straight polymer bush `20 × 23 × 7` | **igus iglidur G `GSM-2023-07`** | Exact 7 mm width (no cutting), dry-running, 80 MPa max pressure (load ~6 MPa), 23 H7 bore / 20 h8 pin. [igus](https://www.igus.com/) | rear arm plates | 2 | 1.40 | 2.80 |
| Straight sleeve `12 × 14 × 10` (cut to 6.7) | **SKF `PCM 121410 E`** | PTFE composite, cut to 6.7 mm per [mini/head/PARTS.md](../mini/head/PARTS.md) | right neck arm | 1 | 1.50 | 1.50 |
| Ball bearing `8 × 16 × 5` | **NSK / SKF `688ZZ`** | Shielded deep-groove ball bearing ([hand/BOM.md](hand/BOM.md)) | hands (1/hand) | 2 | 2.00 | 4.00 |
| **Bearings & joints subtotal** | | | | **35** | | **706.50** |

## Covers, Filament & Waist Stretch Fabric

| Item | Material / SKU | Quantity | Unit (USD) | Line (USD) | From |
|---|---|---:|---:|---:|---|
| Rigid body, leg, arm & head shells | **ASA or PETG filament** (robot colorway, 1.75 mm; ~4.1 kg finished across chest/pelvis 1.4 kg + legs 1.4 kg + arms 0.9 kg + head 0.4 kg → 6 spools w/ supports) | 6 × 1 kg | 27.00 | 162.00 | [SIZE.md](SIZE.md#covers-of-chest-waist-pelvis-and-hips), [leg/README.md](leg/README.md), [arm/PARTS.md](arm/PARTS.md#covers) |
| Soles, fan holders & ankle sleeves | **TPU 95A filament** (~0.41 kg finished: 0.33 kg soles/holders + 0.08 kg ankle sleeves) | 1 × 1 kg | 32.00 | 32.00 | [foot.loon](frame/foot.loon), [thigh.loon](frame/thigh.loon), [leg/cover/sleeve.loon](leg/cover/sleeve.loon) |
| Waist stretch sleeve fabric (white & black) | **Seattle Fabrics Matte Finish Nylon Spandex** (88% Perfo-Tek Nylon / 12% Spandex, 9.5 oz/yd² ≈ 265 GSM, ~0.65 mm thick, 4-way stretch ≥ 100% length / ≥ 40% width, 60" wide; alt: **Spandex World Milliskin Matte** 80/20 @ $10/yd) + 2 mm low-stretch braided polyester hem cord | 2 yd (1 white, 1 black) + cord | 17.50 | 35.00 | [body/cover/waist.loon](body/cover/waist.loon) |
| **Covers & fabric subtotal** | | | | **229.00** | |

## Electrics, Power, Wiring & Thermal Materials

| Subsystem / Item | Selected SKU & Verified Specs | Qty | Unit (USD) | Line (USD) | Notes |
|---|---|---:|---:|---:|---|
| **12S8P 21700 battery pack** (1.728 kWh, `≤ 140 × 124 × 227 mm`) | **96 × Molicel `INR-21700-P50B`** (5.0 Ah, 3.6 V nom, 60 A cont/cell → 43.2 V nom / 50.4 V max, 40 Ah, **1.728 kWh**; budget alt: `P45B` 4.5 Ah @ $7.49 = $719) + **1 × JBD Smart BMS 12S 100 A** (compact `130 × 65 × 10 mm`, 100 A cont / 200 A peak, BT/UART/NTC) + nickel/copper-nickel busbars, FR4/Nomex insulation, 10 AWG leads, XT90-F discharge & XT60-M charge pigtails, case | 1 pack (96 cells + BMS + build) | 1,078.04 | 1,078.04 | Hex-packed 3 vertical layers × 32 cells (`131.5 × 116.8 × 210.6 mm` bare stack) + 10 mm top BMS + 2 mm walls = **`136 × 121 × 225 mm ≤ 140 × 124 × 227 mm`**. Cell price: [Liion Wholesale](https://liionwholesale.com/) $8.99/cell. Pack-level UL/UN38.3 testing & BMS trip calibration required before first power. |
| **50.4 V external charger** | **Mean Well `NPB-1200-48`** (1200 W programmable CC/CV, 42–80 V set to **50.4 V**, **18 A**, 90–264 VAC, UL/CE/TUV, CANBus; optional `SBP-001` programmer ~$60). [Mean Well](https://www.meanwell.com/) | 1 | 265.00 | 265.00 | Charges 1.73 kWh pack in ~2.2 h via chest `XT60E-F`; Mouser/DigiKey ~$250–$285. |
| **Power board (`nerv-pro`)** | Single unified 6-layer 1 oz PCB + 517 parts (0 consigned parts; JLCPCB bare 5× boards $130.30 + PCBA share; shared across both `rook full` & `rook mini` via mini DNP variant, eliminating old 8-layer `nerv` spin & `J2` 48 V/16.8 V hazard; see [electronics/nerv-pro/README.md](../electronics/nerv-pro/README.md)) | 1 | 750.00 | 750.00 | Includes `JDT 0498080.J` 80 A MIDI fuse (hand-bolted w/ brass spacers in fastener table). |
| **Charging port & mate** | **Amass `XT60E-F`** panel-mount female (flange `34.0 × 15.8 mm`, **verified `25.0 mm` M3 hole pitch** matching `chest.loon` `plug-holder`, 30 A cont / 500 VDC) + **Amass `XT60H-M`** charger cable mate | 1 pair | 4.00 | 4.00 | Measure physical flange depth before bending `plug-holder`. Primary wired charge path while WPT floor pad fab is deferred. |
| **Thigh cooling fans** | **Orion Fans `OD6025-48HBIP68`** (60 × 60 × 25, 28–60 V, 5.3 W, 42 m³/h, IP68, [RS](https://us.rs-online.com/product/orion-fans/od6025-48hbip68/71732509/)) | 2 | 26.00 | 52.00 | Runs straight off `nerv-pro` switched 48 V (`J8`). |
| **Brake resistors** (chest frame, 2 per side = 2 per `nerv-pro` channel) | **Ohmite/Arcol `HS50 4R7 J` / TT `WH50 4R7 J`** (4.7 Ω ±5%, 50 W aluminum-housed chassis mount, `49.1 × 28.0 × 14.8 mm` body, `39.7 × 21.4 mm` mounting pitch; 2 in parallel per channel = **2.35 Ω** matching `nerv-pro.loon` `J5`/`J7`; alt: TE `HCF80J4R7J` if re-pitched) | 4 | 20.00 | 80.00 | Bolts back-to-back directly onto `chest-floor` 3 mm 7075 heatsink wings (old 10-part `resistor-plate`/`resistor-block`/spacer subassembly deleted); verify pulse energy & inductance ($\le 5\,\mu\text{H}$ w/ twisted leads). |
| **`nerv-pro` harness mating plugs** | `1× Amass XT90-F` (pack `J1`), `2× Amass XT90(2+2)-F` (legs `P1`/`P2`), `3× Amass XT30(2+2)-F` (arms/waist `P3`–`P5`), `2× Molex Micro-Fit 43645-0200` + `4× 43030-0007` (brakes `J5`/`J7`), `1× Molex Nano-Fit 105307-1202` + `2× 105300-1100` (head `J6`), `1× Molex DuraClik 502351-0200` + `4× 560085-0101` (DigiKey `5600850101-ND`, thigh fans `J8`) | 1 kit | 18.50 | 18.50 | Beep out `XT90(2+2)` CAN_H/CAN_L & polarity on real parts before crimping. |
| **Motor connectors (35 actuators, daisy-chain)** | `34× Amass XT30U-F` power + `34× JST GHR-02V-S` (DigiKey `455-1592-ND`) + `80× JST SSHL-002T-P0.2` contacts (12× RS04 + 5× RS03); `32× Amass XT30(2+2)-F` (8× RS06 + 6× RS00 + 2× RS05 + 2× EL05) | 1 kit | 55.00 | 55.00 | RS03/RS04 use split `XT30APW-M` + `GH1.25-2PWT`; RS06/RS00/RS05/EL05 use `XT30PB(2+2)-M` (`shared/robstride.loon`). |
| **Continuous-flex robot wire (knee & arm loops, 20 AWG)** | **Cooner Wire `CW5052-20` / `AS155-20`** (`259/44` = **0.05 mm strands**, OD **~1.50 mm**, min dynamic bend radius **≤ 9 mm** / 6× OD) *or* **Daburn `2671/20`** (`266/44` = **0.05 mm strands**, OD **1.60 mm**, 105 °C UL PVC) | 30 m (100 ft, red/blk) | 110.00 | 110.00 | Parallel pairs carry knee/arm power & 7 A foot wireless charging; bench flex-cycle test required before locking harness. |
| **Thin high-flex CAN twisted pair (`≤ 1.5–1.8 mm` OD)** | **SAE `AS22759/32-26`** (26 AWG ETFE, single OD ~0.95 mm, twisted pair ~1.7 mm) *or* **Cooner Wire `66/44` 26 AWG** PU/FEP ultra-flex for moving wrist/knee loops | 30 m (100 ft) | 65.00 | 65.00 | Meets arm wrist/shoulder 1.5–1.8 mm channel limit ([arm/WIRES.md](arm/WIRES.md)). |
| **Main leg & trunk bus wire** | **14 AWG ultra-flex silicone wire** (200 °C, 400/0.08 mm strands, red & black, 2 parallel per pole for legs) | 15 m | 25.00 | 25.00 | Matches `nerv-pro/README.md` leg bus sizing (22.5 A/wire at 45.6 A trip). |
| **Brake, fan & neck aux wire** | **16 AWG silicone wire** (105+ °C brake resistor leads, twisted) + **22 AWG `AS22759/32-22`** (thigh fans & neck) | 15 m | 25.00 | 25.00 | Keeps brake lead inductance low ($\le 1\,\mu\text{H}/$m). |
| **Thermal paste (motor-to-frame faces)** | **Noctua `NT-H2` 10 g** (non-conductive, ultra-thin bond line; hip rings/tubes, lean motor plates) | 2 × 10 g | 26.00 | 52.00 | Thin paste only — no pads on motor faces ([SIZE.md](SIZE.md#heat-out-of-the-hip-motors)). |
| **Thermal gap gel (metal-to-cover gaps)** | **Parker Chomerics `THERM-A-GAP GEL 30`** 30 cc syringe (`65-02-GEL30-0030`, DigiKey `1944-1137-ND`, 3.5 W/m·K low-compression silicone gel; alt: `GEL 20` 2.4 W/m·K) | 1 × 30 cc | 56.00 | 56.00 | Pelvis tube front/rear (3.4–6.6 mm gap) & knee tube top (2.0–2.8 mm gap); covers detach cleanly. |
| **Soft thermal pad (`nerv-pro` → `nerv-plate`)** | **Bergquist `GPVOUS-0.125-01-0816`** (3.175 mm ultra-soft gap pad VO, Mouser; 8"×16" sheet yields multiple boards) | 1 sheet | 90.00 | 90.00 | Bridges 2.3 mm back-side MOSFETs to `nerv-plate` ([electronics/nerv-pro/README.md](../electronics/nerv-pro/README.md#room-and-heat)). |
| **Adhesives, threadlock & thigh fan foam** | `Loctite 243` (blue threadlock), `Loctite 648` (bearing/pin retaining compound), `Loctite 406 + 770` (TPU-to-PA12 hand pads), 20 mm soft open-cell sealing foam sheet (`fan-foam`) | 1 kit | 65.00 | 65.00 | Required for all class 12.9 frame joints, glued hip bearing inner rings, and thigh fan seal. |
| **Head electronics & chuk** | Jetson Orin Nano Super dev kit (~$249), 2× Waveshare `IMX219-120` (~$36), 2× 15-to-22 pin CSI cables (~$10), Same Sky `CES-36269-24-L200` (~$6), Adafruit `3006` + 2× `3421` (~$20), USB-CAN adapter (~$25), chuk Mill-Max `0908-1` pins / `ASRaymond D20470` springs / contact ring (~$60) | 1 head | 406.00 | 406.00 | [head/README.md](head/README.md), [../mini/head/PARTS.md](../mini/head/PARTS.md) (no head battery in rook full). |
| **Hands non-fastener sub-BOM (2× `gryp`)** | Laser 6061 + black anodize (~$180), MJF PA12 shells/jaws (~$90), KHK/MISUMI m1 racks/pinions/Ø8 shafts/POM/tubes (~$160), 2× 12×12 UVC palm cameras (~$50) | 2 hands | 240.00 | 480.00 | Full breakdown in [hand/BOM.md](hand/BOM.md) (2× `EL05` motors & all hand fasteners tallied separately). |
| **Electrics, thermal & sub-BOMs subtotal** | | | | **3,672.54** | |

## Tallied Fastener & Hardware Order Table

Generated reproducibly from all 30 source `.loon` and `.md` files across `full/frame/`, `full/arm/`, `full/body/cover/`, `full/leg/cover/`, `full/arm/cover/`, `full/head/`, `full/hand/BOM.md`, `electronics/nerv-pro/`, and `full/pad/` via:

```bash
node --experimental-strip-types full/bom_audit.ts
```

> **Note caught by audit:** `full/arm/PARTS.md` listed 12× Ø4 mm pins per arm, while the arm `.loon` files call out **15× Ø4 mm pins per arm** (3 each at J1 base, J2 front leg, rear leg bearing pin, J3 upper block, and J4 elbow output = **30×** for both arms). The table below reflects the true `.loon` drawing counts. **Measure real motor thread depths before tightening or buying motor screws.**

### Complete Robot Fastener & Hardware Order Table (with +15% bench spares)

| Category | Standard | Size / Spec | Grade / Material | Robot Qty | Order Qty (+15%, min +2) | Est. Unit | Est. Line | Used In |
|---|---|---|---|---:|---:|---:|---:|---|
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M2.5x8` | 12.9 | 8 | **10** | $0.16 | $1.60 | Waist |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M2.5x8` | A2-70 | 12 | **14** | $0.14 | $1.96 | Head & Neck, Hands (2× gryp) |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M3x10` | 12.9 | 12 | **14** | $0.14 | $1.96 | Arms (Metal) |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M3x12` | 12.9 | 16 | **19** | $0.14 | $2.66 | Arms (Metal) |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M3x25` | A2-70 | 8 | **10** | $0.14 | $1.40 | Hands (2× gryp) |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x8` | 12.9 | 4 | **6** | $0.14 | $0.84 | Head & Neck |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x10` | 12.9 | 86 | **99** | $0.14 | $13.86 | Pelvis & Hips, Waist, Chest Frame |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x10` | A2-70 | 12 | **14** | $0.12 | $1.68 | Feet |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x12` | 12.9 | 6 | **8** | $0.15 | $1.20 | Chest Frame |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x16` | 12.9 | 12 | **14** | $0.18 | $2.52 | Arms (Metal) |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x16` | A2-70 | 20 | **23** | $0.14 | $3.22 | Chest Frame, Body Covers |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x20` | 12.9 | 12 | **14** | $0.20 | $2.80 | Arms (Metal) |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M4x30` | A2-70 | 8 | **10** | $0.18 | $1.80 | Thighs |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M5x10` | 12.9 | 54 | **63** | $0.18 | $11.34 | Pelvis & Hips |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M5x12` | A2-70 | 2 | **4** | $0.15 | $0.60 | nerv-pro Power Board |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M5x14` | 12.9 | 26 | **30** | $0.20 | $6.00 | Waist |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M6x20` | 12.9 | 2 | **4** | $0.28 | $1.12 | Waist |
| Socket Head Cap Screw (SHCS) | ISO 4762 | `M6x25` | 12.9 | 2 | **4** | $0.30 | $1.20 | Waist |
| Low-Head Socket Cap Screw | DIN 7984 | `M3x5` | A2-70 | 8 | **10** | $0.25 | $2.50 | Hands (2× gryp) |
| Low-Head Socket Cap Screw | DIN 7984 | `M3x6` | A2-70 | 1 | **3** | $0.25 | $0.75 | Head & Neck |
| Low-Head Socket Cap Screw | DIN 7984 | `M3x16` | A2-70 | 4 | **6** | $0.30 | $1.80 | Head & Neck |
| Low-Head Socket Cap Screw | DIN 7984 | `M4x6` | 12.9 | 12 | **14** | $0.35 | $4.90 | Hands (2× gryp) |
| Low-Head Socket Cap Screw | DIN 7984 | `M4x8` | 12.9 | 8 | **10** | $0.35 | $3.50 | Waist |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M2.5x16` | 10.9 | 8 | **10** | $0.18 | $1.80 | Hands (2× gryp) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M3x8` | 12.9 | 74 | **86** | $0.12 | $10.32 | Waist, Arms (Metal), Head & Neck |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M3x8` | A2-70 | 8 | **10** | $0.10 | $1.00 | Hands (2× gryp) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M3x10` | 12.9 | 5 | **7** | $0.13 | $0.91 | Head & Neck |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M3x10` | A2-70 | 10 | **12** | $0.10 | $1.20 | Chest Frame, Hands (2× gryp) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M3x12` | 12.9 | 20 | **23** | $0.14 | $3.22 | Arms (Metal), Head & Neck |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M3x14` | A2-70 | 8 | **10** | $0.12 | $1.20 | Hands (2× gryp) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M4x8` | 12.9 | 71 | **82** | $0.14 | $11.48 | Shins, Head & Neck |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M4x10` | 12.9 | 88 | **102** | $0.15 | $15.30 | Ankle Rods & Cranks, Chest Frame, Arms (Metal) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M4x12` | 12.9 | 60 | **69** | $0.16 | $11.04 | Thighs, Chest Frame |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M4x14` | 12.9 | 20 | **23** | $0.17 | $3.91 | Arms (Metal) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M4x16` | 12.9 | 14 | **17** | $0.18 | $3.06 | Waist, Chest Frame |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M4x20` | 12.9 | 12 | **14** | $0.20 | $2.80 | Arms (Metal) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M5x8` | 12.9 | 32 | **37** | $0.18 | $6.66 | Thighs |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M5x10` | 12.9 | 10 | **12** | $0.18 | $2.16 | Pelvis & Hips |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M5x12` | 12.9 | 28 | **33** | $0.20 | $6.60 | Thighs, Chest Frame |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M5x14` | 12.9 | 22 | **26** | $0.22 | $5.72 | Feet, Chest Frame |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M5x16` | 12.9 | 32 | **37** | $0.22 | $8.14 | Chest Frame, Arms (Metal) |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M6x16` | 12.9 | 16 | **19** | $0.28 | $5.32 | Feet |
| Flat Head Countersunk Screw (FHCS) | ISO 10642 | `M6x25` | 12.9 | 8 | **10** | $0.34 | $3.40 | Feet |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M3x4` | A2-70 | 2 | **4** | $0.12 | $0.48 | Head & Neck |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M3x5` | A2-70 | 2 | **4** | $0.12 | $0.48 | Chest Frame |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M3x8` | 12.9 | 72 | **83** | $0.14 | $11.62 | Pelvis & Hips |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M3x8` | A2-70 | 4 | **6** | $0.10 | $0.60 | nerv-pro Power Board |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M3x10` | 12.9 | 24 | **28** | $0.14 | $3.92 | Shins |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M3x10` | A2-70 | 6 | **8** | $0.10 | $0.80 | Hands (2× gryp) |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M4x8` | 12.9 | 20 | **23** | $0.14 | $3.22 | Pelvis & Hips |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M5x8` | 12.9 | 24 | **28** | $0.18 | $5.04 | Shins |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M5x12` | 12.9 | 24 | **28** | $0.20 | $5.60 | Shins |
| Button Head Cap Screw (BHCS) | ISO 7380 | `M6x12` | 12.9 | 4 | **6** | $0.24 | $1.44 | Feet |
| Set Screw | ISO 4028 (DIN 915) | `M2.5x4 dog-point` | 45H | 3 | **5** | $0.35 | $1.75 | Head & Neck |
| Set Screw | ISO 4026 (DIN 913) | `M2.5x6 flat-point` | 45H | 40 | **46** | $0.18 | $8.28 | Shins |
| Thread-Forming Screw (Plastics) | WN1412 (Delta PT pan) | `K20x6 (2.0x6 plastic pan)` | A2-70 | 8 | **10** | $0.20 | $2.00 | Head & Neck |
| Thread-Forming Screw (Plastics) | WN1412 (Delta PT pan) | `K30x8 (M3x8 plastic pan)` | A2-70 | 2 | **4** | $0.20 | $0.80 | Head & Neck |
| Thread-Forming Screw (Plastics) | WN1411 (Delta PT flat) | `K30x10 (M3x10 plastic flat)` | A2-70 | 2 | **4** | $0.22 | $0.88 | Body Covers |
| Thread-Forming Screw (Plastics) | WN1412 (Delta PT pan) | `K30x10 (M3x10 plastic pan)` | A2-70 | 8 | **10** | $0.20 | $2.00 | Body Covers, Arm Covers |
| Thread-Forming Screw (Plastics) | WN1412 (Delta PT pan) | `K30x12 (M3x12 plastic pan)` | A2-70 | 8 | **10** | $0.22 | $2.20 | Body Covers, Arm Covers |
| Thread-Forming Screw (Plastics) | WN1411 (Delta PT flat) | `K30x16 (M3x16 plastic flat)` | A2-70 | 4 | **6** | $0.24 | $1.44 | Leg Covers |
| Thread-Forming Screw (Plastics) | WN1412 (Delta PT pan) | `K30x16 (M3x16 plastic pan)` | A2-70 | 10 | **12** | $0.24 | $2.88 | Leg Covers, Arm Covers |
| Nut | ISO 4032 | `M3 hex nut` | A2-70 | 4 | **6** | $0.06 | $0.36 | Head & Neck |
| Nut | DIN 562 | `M3 thin square nut (5.5x1.8)` | A2-70 | 2 | **4** | $0.10 | $0.40 | Head & Neck |
| Nut | ISO 10511 (DIN 985) | `M4 nylon locknut` | A2-70 | 16 | **19** | $0.10 | $1.90 | Thighs, Chest Frame |
| Nut | ISO 4032 | `M5 hex nut` | A2-70 | 2 | **4** | $0.08 | $0.32 | nerv-pro Power Board |
| Nut | ISO 4035 (DIN 439) | `M6 thin jam nut` | A2-70 | 2 | **4** | $0.12 | $0.48 | Waist |
| Washer / Shim / Retaining Ring | DIN 9021 | `M3 fender washer (Ø9x0.8)` | A2-70 | 4 | **6** | $0.08 | $0.48 | Head & Neck |
| Washer / Shim / Retaining Ring | DIN 125 | `M3 flat washer (Ø7)` | A2-70 | 2 | **4** | $0.05 | $0.20 | Head & Neck |
| Washer / Shim / Retaining Ring | DIN 127 | `M5 split lock washer` | A2-70 | 2 | **4** | $0.08 | $0.32 | nerv-pro Power Board |
| Washer / Shim / Retaining Ring | DIN 125 | `M6 flat washer` | A2-70 | 4 | **6** | $0.08 | $0.48 | Feet |
| Washer / Shim / Retaining Ring | DIN 988 | `Ø3.2 x Ø7 shim ring (1.0/0.2)` | Steel | 8 | **10** | $0.20 | $2.00 | Hands (2× gryp) |
| Washer / Shim / Retaining Ring | DIN 471 | `Ø6 x 0.7 external circlip` | Spring steel | 8 | **10** | $0.18 | $1.80 | Ankle Rods & Cranks |
| Washer / Shim / Retaining Ring | DIN 988 | `Ø8.4 x Ø13 x 1.0 shim washer` | Steel | 2 | **4** | $0.25 | $1.00 | Ankle Rods & Cranks |
| Dowel / Spring Pin | ISO 8752 | `Ø2 x 16 spring pin` | Spring steel | 2 | **4** | $0.20 | $0.80 | Hands (2× gryp) |
| Dowel / Spring Pin | ISO 8734 | `Ø3 m6 x 6` | Hardened 60 HRC | 18 | **21** | $0.25 | $5.25 | Arms (Metal) |
| Dowel / Spring Pin | ISO 8734 | `Ø3 m6 x 8` | Hardened 60 HRC | 4 | **6** | $0.25 | $1.50 | Hands (2× gryp) |
| Dowel / Spring Pin | ISO 8734 | `Ø4 m6 x 8` | Hardened 60 HRC | 12 | **14** | $0.25 | $3.50 | Ankle Rods & Cranks |
| Dowel / Spring Pin | ISO 8734 | `Ø4 m6 x 10` | Hardened 60 HRC | 6 | **8** | $0.28 | $2.24 | Arms (Metal) |
| Dowel / Spring Pin | ISO 8734 | `Ø4 m6 x 14` | Hardened 60 HRC | 10 | **12** | $0.30 | $3.60 | Chest Frame, Arms (Metal) |
| Dowel / Spring Pin | ISO 8734 | `Ø4 m6 x 16` | Hardened 60 HRC | 6 | **8** | $0.32 | $2.56 | Arms (Metal) |
| Dowel / Spring Pin | ISO 8734 | `Ø4 m6 x 20` | Hardened 60 HRC | 12 | **14** | $0.35 | $4.90 | Arms (Metal) |
| Dowel / Spring Pin | ISO 8734 | `Ø4 m6 x 30` | Hardened 60 HRC | 2 | **4** | $0.45 | $1.80 | Chest Frame |
| Standoff / Spacer / Insert / Misc | Nylon 6/6 cable tie | `2.5 x 360 mm cable tie` | PA66 | 1 | **3** | $0.15 | $0.45 | Body Covers |
| Standoff / Spacer / Insert / Misc | Heat-set insert | `M2.5 x 3.7 brass insert (Ø4.0 hole)` | Brass | 4 | **6** | $0.25 | $1.50 | Head & Neck |
| Standoff / Spacer / Insert / Misc | Hex standoff (M-F) | `M3 x 5.0 brass standoff` | Brass | 4 | **6** | $0.65 | $3.90 | nerv-pro Power Board |
| Standoff / Spacer / Insert / Misc | Murphy & Read | `MCE02001 spring (Ø4.57x6.35)` | Stainless | 4 | **6** | $1.50 | $9.00 | Head & Neck |
| Standoff / Spacer / Insert / Misc | Round spacer | `Ø7 / Ø3.2 x 7.0 Al spacer` | 6061-T6 | 8 | **10** | $0.75 | $7.50 | Hands (2× gryp) |
| Standoff / Spacer / Insert / Misc | Conductive spacer | `Ø9.5 / Ø5.2 x 5.0 brass/Cu spacer` | C36000 Brass | 2 | **4** | $1.25 | $5.00 | nerv-pro Power Board |
| **Total** | | **89 unique SKUs** | | **1,299** | **1,574** | | **$295.12** | |

### Optional (Fab Deferred): Wireless Floor Charging Pad (`full/pad/` & `electronics/pad/`)

**Fab deferred (2026-12-28):** WPT floor pad & foot-RX PCB fabrication is deferred off the critical path until `rook full` walks reliably on wired rear `XT60E-F` charging (saves ~$1,110–$2,100+, 2 PCBs, and +0.9 kg unsprung foot mass; foot coil bay stays reserved). Tracked separately from the core wired-charge robot (see [pad/README.md](pad/README.md), [electronics/pad/README.md](../electronics/pad/README.md), and [electronics/pad/foot-rx/README.md](../electronics/pad/foot-rx/README.md)):

- **Bought PSUs:** `2 × Mean Well UHP-500-48` (`232 × 81 × 31 mm`, fanless conduction-cooled, 48 V / 500 W each = 1000 W total, DigiKey `1866-5081-ND`, ~$105 ea = **$210**).
- **Electronics & coils:** `1 × pad-tx` PCBA + `2 × foot-rx` PCBA + Litz wire (`500×0.071` TX / `400×0.071` RX) + `4 × TDK PC95` ferrite plates + IEC C14 / XT90 bench ports (**~$450 est.**).
- **Enclosure & fasteners:** 6061-T6 cold plate & deck frame, FR4/G10 top deck, EPDM/TPU guiding rims & floor grip (~$442 est.) + **32 fasteners (`41` w/ spares, ~$7.98)**: `8× M4×10 SHCS A2-70`, `16× M4×12 FHCS A2-70`, `4× M3×8 BHCS A2-70`, `4× M3×4 brass standoffs`.

## Pre-order Physical Measurement Gates

Before releasing metal fabrication or placing bulk orders:

1. **Motors (`RS04`, `RS03`, `RS06`, `RS00`, `RS05`, `EL05`):** Measure one real unit of each for exact thread depths, pin diameters/protrusions, and connector polarity (`XT90(2+2)` CAN_H/CAN_L).
2. **Stock aluminum tubes:** Measure real ID/OD of `5 × 1/8"` and `3.5 × 1/8"` 6061-T6 tubes before final-turning bearing rings and plugs (0.3 mm nominal motor clearance).
3. **Aurora `AM-M6T` / `MM-M6T` rod ends:** Measure physical head OD (`19.0 mm` nominal) and neck fillet before machining `lean-crank`.
4. **Amass `XT60E-F` & aluminum-housed brake resistors (`HS50 4R7 J` / `WH50 4R7 J`):** Measure physical `XT60E-F` flange depth before bending `plug-holder`; verify resistor mounting pitch (`39.7 × 21.4 mm` on `chest-floor` wings), pulse energy, and twisted-lead inductance ($\le 5\,\mu\text{H}$).
5. **High-flex robot wire (`CW5052-20` / `2671/20`):** Run a physical knee & shoulder hairpin flex-life bench test before locking harness cut lengths.
