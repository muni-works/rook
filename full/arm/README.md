# rook full: arm metal

**Do not make. Not released.** Calculated only, nothing has been built or measured on a real motor.

![metal of the whole arm](arm.jpg)

Parts list with rough prices: [PARTS.md](PARTS.md). Loon is the source. Run with `VCAD_LOON_PATH` set to the repo root. `arm.loon` shows the whole arm with plain motors, `upper_arm.loon` the shoulder and upper arm alone. The covers from the shoulder to the elbow are drawn, see [Covers](#covers).

| Part | File | Per arm | Made from | Weight, all |
| --- | --- | --- | --- | --- |
| Shoulder bracket | `shoulder_bracket.loon` | 1 | 7075, milled | 183 g |
| Arm plates: front, rear | `arm_plates.loon` | 1 each | 7075, milled | 135 g |
| Elbow plates: leg, back | `elbow_leg.loon` | 1 each | 7075 sheet 6 and 4 mm, flat | 204 g |
| Upper end block | `small_parts.loon` | 1 | 7075, 8 mm, holes in the edge | 27 g |
| Lower end block | `small_parts.loon` | 1 | 7075, 24 mm, holes in the edge | 90 g |
| Motor ring | `small_parts.loon` | 1 | 7075, 8 mm, holes in the edge | 85 g |
| Spacers, 5 kinds | `small_parts.loon` | 6 | 7075 sheet, 3, 5 and 6 mm | 85 g |
| Bearing pin | `small_parts.loon` | 1 | 7075, turned | 21 g |
| Forearm angles a1 to a4 | `forearm.loon` | 1 each | 7075, milled | 210 g |

1.03 kg per arm without screws. The goal was at most 1.8 kg. Left and right use the same parts. Only the two elbow plates differ: same cut, countersunk from the other side.

**Why nothing is folded.** Aluminum that folds well is soft. Folded side plates and a folded elbow part were drawn first and failed in the calculation (0.3, the goal is 1.5), because the folds sat right beside the motors. Flat 7075 plates screwed to the edges of solid blocks hold.

**Why eight parts aren't sheet.** The bracket's legs end flush in the round shoulder, so they can only be 5 mm thick beside the motor: folded sheet reaches 0.46 there. The two arm plates step 13 mm outward within 25 mm of height, too sharp for a fold in strong aluminum. The pin is the round journal the arm turns on. The four angles each carry their load on one side only and start 1 mm beside a round motor, so there is no room for a fold radius or a screwed corner.

## Strength

Peak stress in the exported part against yield: 480 MPa, everything is 7075 now. Goal 1.5. Every part was calculated on finer grids until the number stopped moving, and only with grids that fit the plate thickness. The lowest one counts. The last 1 mm beside a clamped face, or beside the rim where a screw presses two parts together, is left out everywhere: it shows the calculation, not the part. Grid in brackets.

| Part | Load | Safety |
| --- | --- | --- |
| Shoulder bracket (1.0, 0.71, 0.5 mm) | second shoulder motor's full 60 N·m and the arm's weight, worst direction | 2.2 |
| | 60 N·m round the first axis | 12 |
| | arm forward and level, 3 kg in the hand | 8.7 |
| Arm plates, both together (1.0, 0.8, 0.67, 0.5, 0.4, 0.33 mm) | sideways, 51 N·m | 1.6 |
| (1.0, 0.8, 0.67, 0.5 mm) | the same with the push reversed | 2.2 |
| | twist, 36 N·m | 3.3 |
| | forward, 51 N·m | 6.0 |
| Elbow box (1.0, 0.8, 0.67, 0.5 mm) (1) | arm level to the side, 3 kg | 1.7 |
| (1.0, 0.67 mm) | the same with the push reversed | 3.0 |
| | elbow motor's full 36 N·m | 4.8 |
| | 3 kg sideways at the hand, forearm turned 90 degrees | 3.0 |
| (1.0, 0.8, 0.67, 0.5 mm) | upper-arm motor's full 36 N·m, twisting | 1.5 |
| a1, elbow to forearm motor (0.5, 0.4 mm) | lowest of 5: full motor torques and 3 kg from every side, sideways and twisting also on the finer grid | 2.5 |
| a2, forearm motor to wrist (0.5, 0.4 mm) | lowest of 3, 14 N·m each | 2.6 |
| a3, between the wrist motors (0.5, 0.375 mm) | bending, twisting, sideways | 1.6, 1.7, 1.9 |
| a4, wrist to hand lock (0.5, 0.4 mm) | lowest of 3, 14 N·m each | 1.8 |

**Bearing pin and bush, by hand:** about 870 N, 6 MPa on the plastic bush and 6 MPa bending in the journal. Far below what either can take.

**The arm plates were redrawn too.** The first version fell to 1.2 on a 0.67 mm grid, at the sharp inside bend beside the upper-arm motor. Now that bend is rounded and the strip is 38 mm wide there instead of about 30. Sideways, grid by grid from coarse to fine: 1.94, 1.78, 1.93, 1.94, 1.65, 1.60. Air to the motor: 0.5 mm. All countersinks in this folder are now drawn as real 90 degree cones. They used to be flat steps, and a shop would have cut them that way. The other parts were calculated again with the cones. The elbow box has its new numbers in the table: twisting gives 2.67, 1.54, 2.16 and 1.87 from coarse to fine, the 1.54 is a single cell. The other parts stayed the same or got slightly better, and the table keeps their older numbers.

**a3 and a4 were redrawn.** On finer grids the first versions fell to 1.2 (a3, bending) and 1.6 (a4, still falling). Both had sharp inner corners. Now those are rounded, 7.5 and 4 mm, and a3's pocket round the second wrist motor is 0.6 wider with a beveled edge. Outside nothing changed. Both motors have 0.5 mm air or more, and over the whole wrist range the angles stay 2.9 mm apart.

The elbow motor hangs on one plate only, so a sideways load at the hand with the forearm turned 90 degrees twists that plate. It is in the table.

**(1) Plates held at their screws only,** not glued to the blocks: each screw presses plate and block together in a circle of 5.2 mm radius (M4) or 6 mm (M5). The first version had 1.0 and 0.8 at the front corner of a lower block that was only 8 mm tall. Now that block is 24 mm tall with four M5 per side, and the outer plate is 6 mm instead of 5. The rim of that circle is a perfectly sharp edge in the calculation, there the number gets worse with every finer grid (1.36, 1.06, 0.94) and says nothing about the metal. So the last 1 mm beside the rim is left out, like beside a clamp.

## Screws and threads

By hand, 12.9 screws, friction 0.15 between dry clean faces, thread strength of the softer side. Taken as given: motor outputs steel, motor housings 6061. The maker doesn't say, so measure or ask before anything is built.

| Joint | Threads | Holds the turning load |
| --- | --- | --- |
| Motor outputs, M4 or M3 plus 3 pins | 2.0 or more | friction 1.4 or more, pins alone 5.6 or more |
| Motor faces, 8 screws | 1.6 or more | friction 4.5 or more |
| Backs of the small motors, 4x M3, 3.5 mm deep | 1.5, tighten to at most 1.5 N·m | friction 2.3 |
| Pin flange | 1.7 | friction 4.6 |
| Hand lock, 6x M3 in a4 | 2.5 | friction 3.0 |
| Arm plates to ring, 2x M5 each | above 1.5 | arm level with 3 kg: friction 1.07. Full motor torque: slips, then the screws carry it, 3.6 |
| Elbow plates to the upper block, 2x M4 each | 3.8 | full twist: friction 0.75, slips, then the screws carry it, 4.6 |
| Elbow plates to the lower block, 4x M5 each | above 1.5 | full twist: friction 2.5 |

## Fit

Measured between the exported parts and plain motor shapes, points 1 mm apart, metal only. Standing still, nothing overlaps.

| Joint | Free range | Closest there |
| --- | --- | --- |
| Shoulder, sideways, as approved | 12 inward to 145 up | 4 mm or more, except side by side at the pivot |
| Upper arm turn | 150 each way | 1.5 mm |
| Elbow | 20 back to 130 bent | 1.1 mm |
| Wrist, first | 90 each way, touches at about 100 | 1.1 mm |
| Wrist, second | 80 each way, touches at about 90 | 1.1 mm |

**Under the approved covers,** shoulder from 12 inward to 145 out: the bracket keeps 1.6 to its own cover and 1.1 to the arm's cover, the arm's metal 4.6 to the shoulder cover. The arm plates have 1.7 and 1.8 under theirs. Where the axis passes through, the arm cover needs a hole of 22 radius, and its rear side stays open under the cap for the wires. Neither is seen from outside.

The arm rests 7 degrees out. Against the body shapes of 2026-12-26 the straight arm swings 10 to 16 degrees inward, and the palm reaches about 17 cm past the middle with the elbow bent. Not checked again with the newest head and neck.

## Open

- **Elbow covers:** the shape is approved: a soft hollow in the front of the upper arm, so the elbow bends the full 120 degrees with 2 mm or more between the covers. It is in `../look`.
- **Wires:** see [WIRES.md](WIRES.md). By the numbers they fit through every joint. Drawn from the shoulder to the elbow (`wires.loon`), nothing tried with real wire.
- **Wrist cover:** version C is agreed (palm 70 degrees each way, 30 side to side), but not drawn as parts yet.
- The motor sizes come from the maker's drawings. Measure a real one first.

## Covers

![elbow cover, closed and pulled apart](cover/elbow.jpg)

![shoulder and top covers, the exported parts](cover/shoulder.jpg)

**Drawings, do not print yet.** In `cover/`, from the top down. Still missing: forearm and wrist.

| File | Pieces |
| --- | --- |
| `shoulder.loon` | front half, rear half: the collar and the two round caps |
| `top.loon` | upper arm above the ring seam: shell, lid |
| `upper.loon` | upper arm below the ring seam: shell, lid |
| `elbow.loon` | shell, lid, strip over the top |

- Drawn for the left arm, the right one is the mirror image. Wall 1.8 mm. All nine pieces together about 312 cm³ of plastic.
- **Screws, for plastic:** 3 M3x16 (upper arm 1, elbow 2), 3 M3x10 (top 2, shoulder 1). All on the side facing the body. The shoulder's sits inside the collar and is reached from the armpit with the arm raised.
- **Putting it on:** the top shell comes from outside and a little from above, its lower sides spring open by up to 9.5 mm each. The shoulder halves come last, from front and rear.
- **The chest needs a round opening** of at least 53 mm radius around the first shoulder axis: the bracket turns there, and a finger of the shoulder's cover reaches 5 mm in, inside that circle.
- **Checked on the exported files:** every piece closed and in one body, no overlap with metal, motors or each other. Shoulder from 12 inward to 145 out: 0.5 mm or more.
- The elbow motor's body belongs to the upper arm and turns inside the elbow cover, so that cover only touches a1 and the forearm motor.
- The wires have to lie flat, side by side, in the elbow's 3 mm slot. A round bundle doesn't fit.
- `skin/` holds the approved shape as rings and slices, written by `skins.sh`. The skins have too many faces for an exact STEP, so these pieces go out as STL.
