# Wireless floor charging pad — mechanical enclosure (`full/pad`)

**Draft v1, parametric Loon MCAD. Nothing is ordered or printed.**

![Rook full wireless floor charging pad look render](pad-look.jpg)

- [`pad.loon`](pad.loon): complete parametric MCAD assembly (15 parts, all passing `vcad eval-json` with 0 failures).
- Electronics: [`electronics/pad/`](../../electronics/pad/) (pad TX PCB) and [`electronics/pad/foot-rx/`](../../electronics/pad/foot-rx/) (foot RX PCB).

## Dimensions & alignment (matched to `full/frame/foot.loon`)
World frame when rook full stands on the pad: `x` forward, `y` left, `z = 0` is the floor.

| Feature | Dimension | Notes |
|---|---|---|
| Overall footprint | **490 mm wide × 535 mm deep** | `x = -250..+285 mm`, `y = -245..+245 mm` |
| Standing deck height | **18.0 mm** | Low step-up; beveled perimeter; 6 non-slip rubber feet (`z = 0..2`) |
| Foot pocket centers | **260 mm center-to-center** (`y = ±130 mm`) | Matches rook full's standing stance (`full/WIRELESS.md`) |
| TX coil centers | **`x = 61.25 mm, y = ±130.0 mm`** | Exact match to foot coil cavity center in `full/frame/foot.loon` |
| Guiding rims | **5.0 mm high** (`z = 18..23 mm`), 70A EPDM/TPU rubber | 30° sloped inner lead-in captures **±12 mm** landing error and settles sole within **±3 mm** (better than ±10 mm coil spec); touches rubber sole only |
| Camera fiducials | **3 × 40 × 40 mm** AprilTag-style targets at `x = +248 mm`, `y = -182, 0, +182 mm` | Flush on front deck with white quiet zones, clear of toes (`x = +199 mm`) and rims (`x = +223 mm`) |
| Rear power console | `x = -250..-110 mm`, **54 mm high** (behind heels) | Houses fanless Mean Well UHP-1000-48 (`240 × 115 × 41`) + dual-channel TX PCB (`140 × 95`), IEC C14 AC inlet, covered XT90 48 V bench-test port, and front status LED diffuser bar |

## Coil-to-coil vertical stack (zero load on brittle ferrite)
1. **Baseplate / heatsink (`z = 2..6 mm`):** 4 mm 6061-T6 aluminum plate (`486 × 526 mm`) carrying rook full's 70 kg weight and serving as Mean Well UHP-1000-48's conduction cold plate (exceeds Mean Well's `450 × 450 × 3 mm` spec).
2. **TX coil pocket (`z = 6.5..15.5 mm`):** Ø138 mm recessed pockets in structural deck frame (`deck-frame`).
   - 3.0 mm TDK PC95 ferrite plate (`Ø134 mm`, `z = 9.5..12.5 mm`, stress-free silicone bonded).
   - 2.5 mm TX Litz spiral (`OD 126 / ID 54 mm`, `z = 12.5..15.0 mm`).
   - 0.5 mm air/Kapton clearance below top sheet so foot load never compresses the coil or ferrite.
3. **Top non-conductive deck plate (`z = 15.5..18.0 mm`):** 2.5 mm G10/FR4/polycarbonate composite over the coils, supported around each pocket perimeter by the aluminum deck frame.
4. **Total coil-to-coil gap:** 3.0 mm (pad TX top to deck surface) + 3.0 mm (sole tread gap) + 3.0 mm (TPU sole skin) + 1.5 mm (foot coil cover) = **10.5 mm** (10.0 mm with 0.5 mm sole compression under 70 kg) — centered in `full/WIRELESS.md`'s 9–11 mm spec.

## Verification
```bash
VCAD_LOON_PATH=. vcad eval-json full/pad/pad.loon
# parts_total: 15, parts_ok: 15, parts_failed: 0
```
