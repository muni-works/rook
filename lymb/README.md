# `lymb` v2 — Standalone Plain Arms (`lymb mini` v2 & `lymb full`)

Standalone 6-DoF (`lymb mini` v2) and 7-DoF (`lymb full`) robotic desk arms built on **Path B** — translating every structural, cover, fastener, and wire-routing breakthrough from `full/arm/` into a 100% L/R-symmetric platform with maximum part sharing across `rook full`, `lymb full`, `lymb mini` v2, and `rook mini` v2.

**Status:** Parametric CAD verified (`vcad eval-json`, `vcad export --strict-brep`, PrusaSlicer STL manifold audit, 6-joint collision sweep). **Nothing ordered yet** — start with the Week-0 zero-dollar motor caliper sheet in [BUILD-FIRST.md](BUILD-FIRST.md).

---

## Directory Map

| Path | Contents |
|---|---|
| [BUILD-FIRST.md](BUILD-FIRST.md) | Complete Path B `lymb mini` v2 BOM (`~$1,830–$2,550`), consolidated ~10-SKU 12.9 fastener table (zero cut screws), Week-0 caliper sheet (`2× RS00 + 1× EL05`), 1:1 printable wire mock-up guide, and 4–5 week execution plan to first `ipse` closed-loop motion |
| [bench/BENCH-BOX.md](bench/BENCH-BOX.md) | Universal single-port 48 V arm bench safety/CAN box (`~$80–$150`): SKU-locked BOM, wiring schematic, active 54 V regen dump, 4/10/15 A DC fuses, isolated USB-CAN, and `XT30(2+2)-M` pinout matching `nerv-pro` |
| [mini/lib.loon](mini/lib.loon) | Shared Loon CAD primitives (`slab`, `bar`, `flat`, `arc`, `rrect`, real 90° countersink cones) |
| [mini/frame.loon](mini/frame.loon) | Complete Path B 6-DoF `lymb mini` v2 7075-T651 metal frame (17 solids, `701 g` total, 100% L/R symmetric, imports `full/arm/forearm.loon` `a3` & `a4` 1:1) |
| [mini/cover.loon](mini/cover.loon) | Smooth 24-station Hermite M3 inner-lid covers (8 custom + 3 shared `full/arm/cover/wrist.loon` calm wrist covers, zero 7-step sanding facets) |
| [mini/desk-base.loon](mini/desk-base.loon) | Flat laser-cut 6061-T6 horizontal J1 `RS02` bench pedestal (`180 × 180 × 10 mm`, 2× C-clamp wings, 4× M8 bench pattern, 22 mm E-stop + `XT30(2+2)-M` bulkhead, `~$45` SendCutSend) |
| [mini/assembly.loon](mini/assembly.loon) | Complete posed 6-DoF `lymb mini` v2 on its desk pedestal (with all 6 motors, 17 metal parts, 11 covers, and `arm-rs00-lathe` `chuk`) |
| [full/desk-base.loon](full/desk-base.loon) | Heavy-duty flat laser-cut bench pedestal (`220 × 220 × 12 mm` 6061 base + bolted 10 mm 7075 gusseted J1 `RS03` mount + E-stop/`XT30(2+2)-M` bulkhead) |
| [full/assembly.loon](full/assembly.loon) | Complete posed 7-DoF `lymb full` on its desk pedestal reusing **100% of `full/arm`'s 19 metal parts + 14 covers** from J1 outward |

---

## Fleet Architecture & 1:1 Part Sharing

| Attribute | `lymb mini` v2 (Path B — Build First) | `lymb full` (7-DoF Standalone) |
|---|---|---|
| **DoF & Motor Stack** | **6-DoF:** `RS02` (J1) → `RS06` (J2) → `RS00` (J3) → `RS00` (J4) → `RS00` (J6) → `RS00` (J7) | **7-DoF:** `RS03` (J1) → `RS03` (J2) → `RS06` (J3) → `RS06` (J4) → `RS00` (J5) → `RS00` (J6) → `RS00` (J7) |
| **Reach (`J2 → chuk lock`)** | `349.5 mm` (`175 mm` upper, `174.5 mm` forearm+wrist) | `527.0 mm` (`291 mm` upper, `236 mm` forearm+wrist) |
| **Continuous Straight-Out Hold** | **+0.53 kg w/ `gryp` (+0.98 kg bare)** — `RS06` at J2 kills the 1-min thermal cliff | **≥ 1.27 kg** (shoulder `RS03` 13 N·m hold) |
| **Shared Metal w/ `rook full`** | **`a3`** (w/ +0.71..0.96 mm thickened slanted corner, SF ≥ 1.65), **`a4`**, **`arm-rs00-lathe` `chuk`**, **`PAP2010` bush** | **100% of `full/arm`'s 19 metal parts** from J1 output outward |
| **Shared Covers w/ `rook full`** | **`mid-shell`, `mid-lid`, `end`** (calm 2-DoF wrist w/ rear cheek & 4.6 mm pinhole release) | **100% of `full/arm`'s 14 printed covers** |
| **L/R Symmetry** | **100% symmetric** — serves standalone `lymb mini` AND `rook mini` v2 humanoid | 17/19 metal & all wrist covers identical L/R |
| **Eliminated Complexity** | Zero mechanical stop blocks, zero 42CrMo4 steel, zero 3003-O crush arcs, zero bent sheet, zero cut screws, zero 7-step sanding facets | Zero folded sheet, zero cut screws, thickened `a3` slanted corner |
| **Wire Protection** | `R ≥ 9 mm` rolling loops + **17 mm bay on `a2-mini` for inline 4 A Littelfuse `0251004`** after J4 | `R ≥ 9 mm` rolling loops (see `full/arm/WIRES.md`) |
| **Desk Pedestal** | `180 × 180 × 10 mm` 6061-T6 + 8 mm gussets (`~$45` laser) | `220 × 220 × 12 mm` 6061-T6 + 10 mm 7075 gussets |
| **Bench Power / CAN** | Shared `48 V` universal bench box ([BENCH-BOX.md](bench/BENCH-BOX.md), `10 A` fuse) | Same bench box (`15 A` fuse, same `XT30(2+2)-M` bulkhead) |

---

## Reproducible Verification Commands

Run from repo root with `VCAD_LOON_PATH=$PWD`:

```bash
VCAD=/home/cam/fanout/main-builds/main-4d699c353/vcad
PS=/home/cam/fanout/tools/prusaslicer-2.8.1/squashfs-root/AppRun

# 1. Exact strict-BRep STEP export (0 errors, 0 warnings) on all metal assemblies
VCAD_LOON_PATH=$PWD $VCAD export --strict-brep full/arm/forearm.loon     /tmp/forearm.step
VCAD_LOON_PATH=$PWD $VCAD export --strict-brep lymb/mini/frame.loon      /tmp/mini_frame.step
VCAD_LOON_PATH=$PWD $VCAD export --strict-brep lymb/mini/desk-base.loon  /tmp/mini_desk_base.step
VCAD_LOON_PATH=$PWD $VCAD export --strict-brep lymb/full/desk-base.loon  /tmp/full_desk_base.step

# 2. Full BOM audit remains 100% green untouched
node full/bom_audit.ts

# 3. Evaluate posed assemblies & smooth covers
VCAD_LOON_PATH=$PWD $VCAD eval-json lymb/mini/cover.loon
VCAD_LOON_PATH=$PWD $VCAD eval-json lymb/mini/assembly.loon
VCAD_LOON_PATH=$PWD $VCAD eval-json lymb/full/assembly.loon
```
