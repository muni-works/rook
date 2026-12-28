# nerv (8-layer power board) — Superseded

**Superseded on 2026-12-28 — DO NOT ORDER.**

Cam approved standardizing both `rook full` and `rook mini` onto the single 6-layer [`nerv-pro`](../nerv-pro) PCB SKU via a **Mini DNP BOM variant** (see [`nerv-pro/README.md`](../nerv-pro/README.md#mini-dnp-bom-variant)):

- **Physical fit:** `nerv-pro` (`110 × 100 × 31 mm`, 6 layers) fits inside `rook mini`'s `112 × 105 × 38 mm` chest bay.
- **Zero consigned parts:** eliminates the 8-layer `nerv` (`90 × 75 mm`) spin and its 5 consigned overseas parts, plus its 14 pulse pre-charge resistors (replaced by the single on-board `LM5013` current-source pre-charger).
- **On-board 16.8 V head supply:** eliminates the `$8.16` external 48 V → 16.8 V mini head buck and removes the `J2` 48 V (mini) vs 16.8 V (full) cross-plug hazard.

The files in this directory (`STATUS.md`, `PEAKS.md`, `SPEC.md`, `ORDER.md`, `nerv.loon`, and simulation files) are kept as the historical design and simulation record.
