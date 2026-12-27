# Wireless floor charging pad — mechanical enclosure (`full/pad`)

**Draft v3 (monolithic flat pad, zero hump, PSUs & TX PCB integrated underneath), parametric Loon MCAD. Nothing is ordered or printed.**

![Rook full wireless floor charging pad look render](pad-look.jpg)

- [`pad.loon`](pad.loon): complete parametric MCAD assembly (16 parts, all passing `vcad eval-json` with 0 failures).
- Electronics: [`electronics/pad/`](../../electronics/pad/) (pad TX PCB) and [`electronics/pad/foot-rx/`](../../electronics/pad/foot-rx/) (foot RX PCB).

## Dimensions & alignment (matched to `full/frame/foot.loon`)
World frame when rook full stands on the pad: `x` forward, `y` left, `z = 0` is the floor.

| Feature | Dimension | Notes |
|---|---|---|
| Overall floor footprint (360° ramp) | **824 mm wide × 768 mm deep** | `x = -298..+470 mm`, `y = -412..+412 mm`, smooth 96 mm corner radius |
| Total pad height (zero hump) | **38.0 mm flat top** | Both fanless 31 mm slim PSUs and the TX PCB sit completely **underneath** the standing deck — zero raised console or trip hazard anywhere on top |
| 360° integrated perimeter ramp | **10.8° front (192 mm run) / 11.9° sides & rear (174 mm run)** | Continuous 5-station loft from a **flush 1.2 mm non-slip rubber feather-edge** (`z = 0..1.5`) up to a soft rounded crest blending into the `z = 38.0` flat plateau |
| Flat standing plateau | `x = -120..+274 mm`, `y = -236..+236 mm`, **38.0 mm high** | Completely flat across both foot pockets, flush status LED bar, and camera fiducials |
| Foot pocket centers | **260 mm center-to-center** (`y = ±130 mm`) | Matches rook full's standing stance (`full/WIRELESS.md`) |
| TX coil centers | **`x = 61.25 mm, y = ±130.0 mm`** | Exact match to foot coil cavity center in `full/frame/foot.loon` |
| Guiding rims | **5.0 mm high** (`z = 38..43 mm`), 70A EPDM/TPU rubber | 30° sloped inner lead-in captures **±12 mm** landing error and settles sole within **±3 mm** (better than ±10 mm coil spec); touches rubber sole only |
| Camera fiducials | **3 × 40 × 40 mm** AprilTag-style targets at `x = +246 mm`, `y = -180, 0, +180 mm` | Kept **flat on the horizontal upper plateau** ahead of the rims (clear of toes and rims) for distortion-free camera pose estimation and out of the sloped walk-on scuff zone |
| Status LED & AC inlet | Flush LED strip inlaid at `x = -110, z = 38.0`; IEC C14 + XT90 bench port tucked underneath rear ramp | Zero top-surface protrusion; power cord exits flat along the floor through a recessed rear underside channel |

## Under-deck packaging & coil stack (zero load on PSUs or brittle ferrite)
1. **Base grip (`z = 0.0..1.5 mm`):** 1.5 mm non-slip rubber floor sheet & perimeter feather-edge lip.
2. **Baseplate / heatsink (`z = 1.0..4.5 mm`):** 3.5 mm 6061-T6 aluminum cold plate (`468 × 390 mm` inside the core) conduction-cooling both PSUs and the TX PCB.
3. **Under-deck electronics bays (`z = 4.5..35.5 mm`, framed by structural 6061-T6 aluminum skeleton `deck-frame` carrying rook full's 70 kg load):**
   - **2 × Mean Well UHP-500-48** (`232 × 81 × 31 mm` each, fanless conduction-cooled, 500 W / 10.4 A @ 48 V each = **1000 W total**, 1 per foot channel, ~$105 each / ~$210 pair — 10 mm slimmer and ~$56 cheaper than a single 41 mm UHP-1000-48!):
     - Rear PSU under heels (`x = -98..-17, y = -116..+116`), 9 mm clear of both TX coil pockets.
     - Front PSU under toes (`x = +140..+221, y = -116..+116`), 10 mm clear of both TX coil pockets.
   - **Dual-channel TX PCB (`140 × 95 × 18 mm`):** dead center between the two coils (`x = -6..+134, y = -47.5..+47.5, z = 6.5..24.5`), 13.5 mm clear of both coil pockets with ultra-short symmetric Litz runs left and right.
4. **TX coil pockets (`z = 29.5..35.5 mm`, recessed into the top of `deck-frame`):**
   - 3.0 mm TDK PC95 ferrite plate (`Ø134 mm`, `z = 29.5..32.5 mm`, stress-free silicone bonded).
   - 2.5 mm TX Litz spiral (`OD 126 / ID 54 mm`, 10T, `z = 32.5..35.0 mm`).
   - 0.5 mm air/Kapton clearance below the 2.5 mm G10/FR4/polycarbonate top sheet (`z = 35.5..38.0 mm`).
5. **Total coil-to-coil gap:** 3.0 mm (pad TX top to deck surface) + 3.0 mm (sole tread gap) + 3.0 mm (TPU sole skin) + 1.5 mm (foot coil cover) = **10.5 mm** (10.0 mm under 70 kg load) — unchanged and centered in `full/WIRELESS.md`'s 9–11 mm spec.

## Verification
```bash
VCAD_LOON_PATH=. vcad eval-json full/pad/pad.loon
# parts_total: 16, parts_ok: 16, parts_failed: 0
```
