# `nerv-fw`: Embedded Rust firmware for `nerv` and `nerv-pro`

Pure `#![no_std]` Embedded Rust firmware for the **`STM32H723VGT6`** (LQFP-100) spinal-cord power & safety controller boards of **rook mini** (`nerv`) and **rook full** (`nerv-pro`).

Every pin assignment, divider ratio, IMON scale, trip limit, and startup/fault rule is verified directly against [`../nerv/nerv.loon`](../nerv/nerv.loon), [`../nerv/STATUS.md`](../nerv/STATUS.md), [`../nerv/PEAKS.md`](../nerv/PEAKS.md), [`../nerv-pro/nerv-pro.loon`](../nerv-pro/nerv-pro.loon), and [`../nerv-pro/README.md`](../nerv-pro/README.md).

## Workspace layout

| Crate | Target | Purpose |
|---|---|---|
| [`crates/nerv-proto`](crates/nerv-proto) | `#![no_std]` (host + MCU) | USB v1 wire protocol (`HeadToNerv`, `NervToHead`, `ServiceCommand`), Castagnoli CRC32-C, USB 2.0 FS 64-byte bulk chunking/reassembly with ZLP, RobStride Classic CAN 2.0B codec, and Ipse `BodyState` (32-joint) projection helpers. |
| [`crates/nerv-core`](crates/nerv-core) | `#![no_std]` (host + MCU) | Deterministic, clock-injected safety FSM, startup & short-test sequencer, pre-enable motor setup/readback gate, 200 Hz current/regen limiter, continuous thermal/VBUS/brake/current monitors, dual CAN & USB watchdogs, and dual-slot CRC32-C EEPROM layout (`24AA02E48`). |
| [`firmware/nerv-stm32`](firmware/nerv-stm32) | `thumbv7em-none-eabihf` | STM32H723VGT6 Embassy firmware binary supporting both `nerv` and `nerv-pro` via Cargo features (`nerv` default, `nerv-pro`). |

## Board variants

| Property | `--features nerv` (rook mini) | `--features nerv-pro` (rook full) |
|---|---|---|
| Actuator ports & CAN buses | 4 (`FDCAN1–3` + `SPI1` `U18` `MCP2518FD`) | 5 (`FDCAN1–3` + `SPI1` `U18` & `U43` `MCP2518FD`) |
| Active body motors (32-slot wire) | 25 (`P1` 6, `P2` 6, `P3` 6 + neck 48 V, `P4` 7) | 31 (`P1` 7, `P2` 7, `P3` 7 + neck 48 V, `P4` 7, `P5` 3) |
| Brake channels | 1 (`BRK_OK` / `BRK_VS`) | 2 (`BRK_OK` / `BRK_VS` + `BRK2_OK` / `BRK2_VS`) |
| Port pre-charge | 150 ms ON / 20 ms OFF `PP_GO` pulse train, 78% lock, `PP_CLK` | Shared `LM5013` (`U39`) current source, 83% lock, 3 s/port timeout, `PP_CLK` |
| Thigh fans (`J8`, 48 V) | None | `U43` pin 9 (`GPIO0` = `FAN_ON`), configured output LOW at boot, gated by armed/dry/cool state, forced OFF on any motor stop |
| Total current cap (5 ms) | **28 A** (+ 15 A 1 s avg for `Q1`) | **80 A** (+ 35 A 1 s avg) |
| Per-leg moving average caps | 60 s RMS: 12 A warn / 15 A stop | **40 A / 0.45 s** & **50 A / 0.30 s** (+ 60 s RMS: 20 A warn / 25 A stop) |

## Non-negotiable safety contracts enforced

1. **Hardware STOP latch (`U4` `SN74AUP1G74`):** Arming requires observing a physical E-stop cycle (`STOP_CLR` LOW then HIGH since boot) followed by the local `BTN_PWR` (`PA15`) press. `HeadToNerv` contains **zero** arming bit; unknown flag bits and non-finite (`NaN`/`±Inf`) floats are rejected at wire decode.
2. **Startup sequence:** Battery `VIN >= 44 V`, residual `VBUS48 < 5 V` (catches stuck breaker FETs), board temp `<= 45 °C`, brake energy `< 20 kJ`, all `Px_NCH` reading "not charged" before pulsing -> breaker-open per-port 3-pulse short test (`min VBUS < 2 V` fails & locks) + 10 s `R10` cooldown + proof-off check (`VIN - VBUS <= 3 V`) -> main pre-charge + breaker close + brake self-test (`BRK_OK` high, `BRK_VS` in 10–16 V) + stuck-port silent check -> port capacitor pre-charge + `PP_CLK` latch -> motor setup gate.
3. **Motor setup & readback gate:** Before enabling any motor, every active motor must stop (Type 4), write & read back `limit_torque` (`0x700B`), `limit_spd` (`0x7017`), `canTimeout` (`0x7028` = 20 ms / 400 counts), and factory `damper` (`0x702A = 0`), and report its initial position. Any single mismatch or timeout enables **zero** motors.
4. **200 Hz (5 ms) real-time supervision:**
   - Pre-TX current scaling (`CURRENT_LIMITED` flag) and `> 51.5 V` regen-only scaling that preserves standing legs.
   - Expected-vs-measured port current over 0.5 s (`1 A + 40%`, with `+0.5 A` allowance on `J13`/`P3` for the neck motors) and `> 5 A` breaker-vs-ports sum mismatch (`BUS_CUT`).
   - Round-robin motor `VBUS` (`0x701C`) polling (1 motor/port every 5 ms): `> 3 V` drop for 4 consecutive readings (20 ms) or `> 20 W` slow contact drop for 1 s triggers `BUS_CUT`.
   - Dual watchdogs (`20 ms` soft-damp stop / `100 ms` port-off) on **both** CAN motors and Head USB, backed by STM32 `IWDG1` (`2.00 ms` nominal / `2.18 ms` max) and panic-handler direct-register `BUS_CUT`.
   - Hardware port trip (`Px_OFF` low): tripped port off immediately & locked in dual-copy CRC32-C `U27` EEPROM (persisted across reboots; dirty `"ports_on"` marker written before ports energize), 10 ms braking window for healthy ports (cut early if `VBUS48` drops `> 5 V`), then breaker open. Unlock requires motors off + USB `ServiceCommand::ClearPortLock` with both meter diode readings `>= 1500 mV`.

## Verified STM32H723VGT6 (LQFP-100) pinout

- **Clocks & Debug:** `PH0`/`PH1` 25 MHz HSE `Y1`, `PA13`/`PA14` SWD (`J6`), `BOOT0` 10 kΩ GND.
- **USB 2.0 FS (12 Mbit/s, 64 B bulk + ZLP):** `PA11` (`USB_DM`), `PA12` (`USB_DP`) -> USB-C `J3` via `U24` (`USBLC6-2SC6`).
- **CAN1–3 (on-chip FDCAN @ 1 Mbit/s):** `PD0`/`PD1` (`P1`), `PB5`/`PB6` (`P2`), `PD12`/`PD13` (`P3`), `PD15` (`CAN_STBY` active-high, driven LOW).
- **SPI1 (10 MHz):** `PA5` (`SCK`), `PA6` (`MISO`), `PD7` (`MOSI`); `PD5`/`PD4` (`U26` `ISM330DHCX` CS/INT); `PC12` (`U18` `P4` CS), `PD2` (wired-OR open-drain `CANX_INT`); [`nerv-pro`] `PD8` (`U43` `P5` CS, `U43.9` `GPIO0` = `FAN_ON`).
- **I2C1 (`U27` `24AA02E48`, `0x50`):** `PB8` (`SCL`), `PB9` (`SDA`).
- **ADC1 & ADC3 (12-bit, `VREFINT`-compensated, >= 1.6 µs sample time):** `PA1` `VBUS_ADM` (×18), `PA2` `VIN_ADM` (×18), `PA3` `HS_IMA`, `PC1` `BRK_OK`, `PB0` `BRK_VS` (×6), `PB1` `P1_IMA`, `PC2_C` `P2_IMA` (`ADC3_INP0` via `SYSCFG.PMCR.PC2SO`), `PC3_C` `P3_IMA` (`ADC3_INP1` via `PC3SO`), `PA0` `P4_IMA`; [`nerv-pro`] `PA7` `P5_IMA`, `PC4` `BRK2_OK`, `PC5` `BRK2_VS` (×6).
- **Power & Safety GPIO:** `PE8` `BUS_CUT`, `PD6` `HS_PCH`, `PC13` `HS_INPM`, `PE5` `PP_GO`, `PB2` `PP_CLK`, `PC8` `STOP_Q`, `PC9` `STOP_PRE`, `PA10` `STOP_CLR`, `PA15` `BTN_PWR`; `P1–P5` `ENM`/`NCH`/`OFF` on `PE2/PE4/PE7`, `PE6/PE9/PE13`, `PC0/PE10/PE11`, `PA4/PB11/PB12`, and [`nerv-pro`] `PE3/PE12/PE14` + `PE15` `CHG_PG`.

## Host integration (Ipse)

Add `nerv-proto` as a dependency on the Orin Nano host to share the exact wire codec:
- `nerv_proto::ipse::IpseBodySnapshot::from_telemetry(&tlm)` projects `NervToHead` directly into 32-slot `[f32; 32]` arrays (`q`, `dq`, `tau`, `temp_c`), IMU (`gyro`, `acc`), `bus_voltage_v`, and `board_temp_c` matching `ipse-pons::body::BodyState` (`MAX_JOINTS = 32`).
- `nerv_proto::ipse::head_command_from_joint_targets(...)` packs sparse `(joint_idx, q_des)` targets + safe-direction `head_flags` into `HeadToNerv`.

## Build & test

```bash
# 1. Host unit & safety-scenario tests (52 tests, zero hardware needed)
cd electronics/nerv-fw
cargo test
cargo clippy --all-targets -- -D warnings

# 2. Cross-compile STM32H723VGT6 firmware for nerv (rook mini)
cd firmware/nerv-stm32
cargo build --release --features nerv

# 3. Cross-compile STM32H723VGT6 firmware for nerv-pro (rook full)
cargo build --release --no-default-features --features nerv-pro
```

Measured release footprint (`nerv-pro`, `thumbv7em-none-eabihf`): **53.4 KB Flash** (`52,076 B` text + `1,288 B` data / 1024 KB) and **21.6 KB RAM** (`20,360 B` BSS + `1,288 B` data / 320 KB).
