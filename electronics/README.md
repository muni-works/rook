# electronics

**Before each session:** tick [`../PRE_SESSION.md`](../PRE_SESSION.md). [`SERVICE_CHECKS.md`](SERVICE_CHECKS.md) has two checks for faults that nothing else finds. **Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](BEFORE_FIRST_SESSION.md).

| board | what it is |
|---|---|
| [`nerv/`](nerv) | **Superseded (2026-12-28) — DO NOT ORDER.** Replaced by `nerv-pro` via the Mini DNP BOM variant ([`README.md`](nerv/README.md), [`STATUS.md`](nerv/STATUS.md)). |
| [`nerv-pro/`](nerv-pro) | **Routed on 6 layers, nothing ordered.** Single fleet power board SKU for both `rook full` and `rook mini` (Mini DNP BOM variant; Cam approved 2026-12-28). |
| [`pad/`](pad) | **Pre-fab verified in repo; fab deferred off v1 critical path (2026-12-28).** 600 W dual-foot wireless charging pad (`pad-tx`) and foot receiver (`foot-rx`); deferred until `rook full` walks on wired rear `XT60E-F`. |
| [`stop-cable/`](stop-cable) | **Plan only, nothing drawn.** Stop button on a 5 m cable for the person at the overhead support ([`PLAN.md`](stop-cable/PLAN.md)). |
| [`panel/`](panel) | **Plan only, nothing drawn.** Power button, light, sounder and chest fan on the robot's back ([`PLAN.md`](panel/PLAN.md)). |
| [`brake/`](brake) | **On paper, nothing built.** Small brake channel for nerv, the load box and the 60 V test for the motors. |
| [`brand/`](brand) | The Muni logo as SVG and KiCad footprints, for board art. |

**Anything on the mini's 48 V: which net can reach which voltage is in [`BUS_VOLTAGE.md`](BUS_VOLTAGE.md).** Each board states its net and links there.

`nerv-pro` builds from its own folder: `nerv-pro/build.sh` (which runs `drc.sh`), then `nerv-pro/order.sh`. `pad` builds with `pad/build.sh` and `pad/foot-rx/build.sh`. What each needs is at the top of the file.
