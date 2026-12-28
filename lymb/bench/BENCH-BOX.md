# Universal Single-Port 48 V Arm Bench Box (`lymb mini` v2 & `lymb full`)

**Purpose:** Safe, low-cost, zero-`nerv`-dependency bench power, emergency stop, active regen clamp, and isolated CAN interface for bringing up **both** standalone `lymb mini` v2 (6-DoF) and `lymb full` (7-DoF) arms on a workbench.

**Out-of-pocket cost:** **`~$80–$150`** alongside Cam's already-owned adjustable bench PSU (verify ≥48 V / 10–15 A CC/CV; add `~$150–$250` only if current PSU is <48 V) and USB-CAN adapter (swap to isolated `~$25–$60` if current adapter is unisolated).

---

## Why NOT Use `nerv` on the Arm Bench

Reusing `nerv` for standalone arm bring-up creates five avoidable blockers:
1. **Cost & lead time:** `$1,100–$1,750` + multi-week overseas consignment delays before a single motor spins.
2. **Startup voltage & minimum load lockouts:** `nerv` refuses to start below 44 V and trips "nothing there" on single-motor bench tests drawing `<0.5 A`.
3. **Catastrophic dead-short penalty:** A single dead short violates TPS48111's 60 V/µs abs-max slew rate and forces replacing **all 5 TPS48111 chips + 2 FETs**.
4. **Manual pre-session ritual:** Requires a manual 15 V DMM `Q1` check before every session.
5. **Tight port limit:** 12.5 A port trip is too tight for `lymb full`'s RS03/RS06 shoulders yet too high to protect `mini`'s 20 AWG distal wrist wire without an inline 4 A fuse.

This bench box terminates in the **exact same `XT30(2+2)-M` pinout** (`1 = +48V, 2 = GND, 3 = CAN_L, 4 = CAN_H`) as `nerv-pro` ports `J13`/`J14`, so the finished arm harness plugs straight into the robot with zero rework once `nerv-pro` arrives.

---

## Wiring & Protection Architecture

```text
  [0-60 V, 10-15 A CC/CV Bench PSU]
        +48 V ──► [Schurter 0031.1622 Fuse] ──► [48 VDC >=30 A Contactor] ──┬──► Pin 1 (+48 V)  ──┐
                  (4A / 10A / 15A 400VDC)            ▲  coil via 22 mm      │                     │
                                                     │  IDEC E-stop (NC)    ▼                     │  Panel
                                                                   [Active 54 V Regen Dump]       │  XT30(2+2)-M
                                                                   WH100 6.8 Ω + CSD19532Q5B      │  Bulkhead
                                                                   driven by TLV1805 + SMDJ58A    │  (matches
        GND   ──────────────────────────────────────────────────────────────┴──► Pin 2 (GND)    ──┤  pedestal
                                                                                                  │  & nerv-pro)
  [Host / Orin Nano] ──USB──► [Isolated 1 Mbit/s USB-CAN] ──┬── CAN_L ─────────► Pin 3 (CAN_L)  ──┤
                              (Innomaker / CANable iso)     │   [SW: 120 Ω]                       │
                                                            └── CAN_H ─────────► Pin 4 (CAN_H)  ──┘
```

### Critical Safety Rule: Motor-Side Regen Clamp
When the 22 mm E-stop opens the DC contactor while a heavy arm is falling or braking, back-EMF has nowhere to return to the bench PSU. **The 54 V active regen dump MUST sit on the motor side of the contactor**:
- At `VBUS >= 54.0 V`, the `TLV1805` comparator switches on `CSD19532Q5B` (100 V N-MOSFET, shared SKU with `nerv-pro`) into the aluminum-housed `WH100 6.8 Ω` resistor, sinking up to `54 / 6.8 = 7.9 A` (`428 W` pulse) and keeping bus voltage safely below RobStride's **60 V absolute maximum**.
- An `SMDJ58A` TVS diode across motor-side `VBUS`–`GND` clamps microsecond inductive transients before the comparator responds.
- Always wire a **4 A Littelfuse `0251004`** inline fuse inside the `lymb mini` v2 forearm (17 mm bay on `a2-mini` between J4 and J6) to protect the 20 AWG ETFE distal wrist harness regardless of upstream fuse rating.

---

## Exact SKU-Locked BOM

| # | Function | Exact Part / SKU | Spec / Rating | Qty | Est. USD | Notes |
|---:|---|---|---|---:|---:|---|
| 1 | Latching E-stop | **IDEC `XW1E-BV402M-R`** | 22 mm panel mount, 2NC, push-lock turn-reset | 1 | $24 | Fits pedestal 22.3 mm bulkhead knockout directly |
| 2 | Main DC cutoff | **Albright `SW60` (48 V coil)** or **TE Kilovac `LEV100A4ANG`** (or **Anderson `SB50`** pull-break for minimal build) | 48 VDC, ≥30 A DC break rating | 1 | $28–$55 | Never use an AC-only relay at 48 VDC |
| 3 | Panel fuse holder | **Schurter `0031.1622` (FEC)** | 5×20 mm panel mount, finger-safe, 500 V / 16 A | 1 | $6 | Quick cartridge swap between bring-up stages |
| 4 | Fuse cartridges (400 VDC) | **Schurter `SHF` 5×20 mm 400 VDC**: `0001.2510` (**4 A**), `0001.2514` (**10 A**), `0001.2516` (**15 A**) | High-breaking DC cartridge fuses | 3× ea | $9 | **4 A:** J4–hand bring-up; **10 A:** `lymb mini`; **15 A:** `lymb full` |
| 5 | Regen dump resistor | **TT Electronics `WH100-6R8JI`** | 6.8 Ω, 100 W aluminum-housed wirewound | 1 | $11 | Bolt to aluminum box wall or base plate |
| 6 | Regen clamp FET + comp + TVS | **TI `CSD19532Q5B`** + **`TLV1805QDBVRQ1`** + **Littelfuse `SMDJ58A`** + 10 V Zener + trim divider | 54.0 V turn-on / 52.0 V release hysteresis | 1 set | $8 | Shared FET SKU with `nerv-pro`; build on small perfboard/mini PCB |
| 7 | Isolated USB-CAN | **Innomaker `USB2CAN-C`** (or **isolated CANable 2.0**, `ADM3055E`/`ISO1042`) | 1 Mbit/s SocketCAN, ≥2.5 kV galvanic isolation | 1 | $25–$55 | Skip if Cam's owned USB-CAN is verified galvanically isolated |
| 8 | Output bulkhead & termination | **Amass `XT30(2+2)-M` panel mount** + SPST toggle + 120 Ω 0.25 W resistor | 30 A power + 2 signal pins | 1 | $7 | Pinout: `1=+48V, 2=GND, 3=CAN_L, 4=CAN_H` |
| 9 | Enclosure + 12 AWG hookup wire + lugs | Die-cast aluminum box (`Hammond 1590DD` or similar) + 12 AWG silicone | Houses contactor, fuse, E-stop, regen clamp | 1 | $18 | Provides heatsink for `WH100` |
| **Total** | | | | | **`~$80–$150`** | Excludes owned 48 V CC/CV PSU & already-isolated USB-CAN |

---

## Pre-Power & Bring-Up Checklist (Every Session)

1. **Continuity & polarity check (power OFF):** Measure `XT30(2+2)` pins `1–2` resistance (`>1 kΩ`, never dead short); verify `CAN_H`/`CAN_L` bus resistance = **`60 Ω`** with both ends terminated (120 Ω bench switch ON + 120 Ω at distal wrist end).
2. **Verify active 54 V regen clamp (arm unplugged):** Ramp bench PSU slowly with `0.5 A` CC limit from 48 V → 54.5 V; confirm current rises cleanly into the `6.8 Ω` dump resistor right at `54.0 V ± 0.5 V`, then drops back to `~0 A` below `52.5 V`. Return PSU to **`48.0 V`**.
3. **Stage 1 power-up (`4 A` fuse + PSU `4.0 A` CC limit):**
   - Pull E-stop → verify `48.0 V` at bulkhead.
   - Connect `lymb mini` v2; verify all 6 motors (`RS02`, `RS06`, `4× RS00`) enumerate on SocketCAN at `1 Mbit/s` (~62% bus load @ 200 Hz).
   - **Mandatory software gate before enabling ANY motor (`ipse`):** Write and read back `limit_torque` (`0x700B`), `limit_spd` (`0x7017` ≤ 2.5 rad/s on J1/J2), and CAN watchdog timeout on every motor. **If any motor is silent or mismatches readback, enable NONE.**
4. **Stage 2 loaded testing:** Swap to **10 A** fuse (`lymb mini`) or **15 A** fuse (`lymb full`) only after zero-load joint range sweeps (`J1 ±180°`, `J2 -90..+90°`, `J3 ±150°`, `J4 -20..+120°`, `J6 ±30°`, `J7 ±70°`) pass cleanly at 4 A CC limit.
