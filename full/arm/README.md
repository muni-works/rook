# rook full: arm metal

**Do not make. Not released.** Calculated only, nothing has been built or measured on a real motor.

![metal of the whole arm](arm.jpg)

Parts list with rough prices: [PARTS.md](PARTS.md). Loon is the source. Run with `VCAD_LOON_PATH` set to the repo root. `arm.loon` shows the whole arm with plain motors, `upper_arm.loon` the shoulder and upper arm alone. All arm covers are drawn, see [Covers](#covers).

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
| Forearm angles a1 to a4 | `forearm.loon` | 1 each | 7075, milled | 229 g |

1.05 kg per arm without screws. The goal was at most 1.8 kg. Left and right use the same parts. Only the two elbow plates differ: same cut, countersunk from the other side.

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
| a2, forearm motor to wrist (0.5, 0.4, 0.33 mm) (3) | sideways, bending, twisting, 14 N·m each | 1.6, 2.0, 2.9 |
| a3, between the wrist motors (0.45, 0.375, 0.33, 0.28 mm; bending and twisting without the 0.33) (2) | sideways, bending, twisting, 14 N·m each | ≥1.65 (was 1.49), 2.0, 2.1 |
| a4, wrist to hand lock (0.375, 0.3, 0.25 mm; twisting and sideways the first) | bending, twisting, sideways, 14 N·m each | 1.9, 3.1, 8.8 |

**Bearing pin and bush, by hand:** about 870 N, 6 MPa on the plastic bush and 6 MPa bending in the journal. Far below what either can take.

**The arm plates were redrawn too.** The first version fell to 1.2 on a 0.67 mm grid, at the sharp inside bend beside the upper-arm motor. Now that bend is rounded and the strip is 38 mm wide there instead of about 30. Sideways, grid by grid from coarse to fine: 1.94, 1.78, 1.93, 1.94, 1.65, 1.60. Air to the motor: 0.5 mm. All countersinks in this folder are now drawn as real 90 degree cones. They used to be flat steps, and a shop would have cut them that way. The other parts were calculated again with the cones. The elbow box has its new numbers in the table: twisting gives 2.67, 1.54, 2.16 and 1.87 from coarse to fine, the 1.54 is a single cell. The other parts stayed the same or got slightly better, and the table keeps their older numbers.

**(2) a3 and a4 are new for the calmer wrist.** The second wrist joint sits 4 mm lower and the hand 8.5 mm further out than before: palm joint 488.5 and the hand's lock 527.0 below the middle of the shoulder. a3's corner is cut round so that it disappears under both round knuckles of the covers. Its original sideways number was one single cell on the slanted edge of that corner jumping 1.98, 1.55, **1.49**, 1.67 from coarse to fine. The inner corner web and fillet (`a3-bev` R7.5 → R8.5 extended to z −444.5, `a3-fill` y 19.0 → 18.2) now thicken that slanted corner section by **+0.71 to +0.96 mm** (+18–27% section modulus, lifting the sideways margin from 1.49 to **≥ 1.65** at 14 N·m) while keeping **≥ 0.55 mm** clearance on all added metal to `mid-shell` / `mid-lid` / `fore` / `end` across the full ±70° pitch × ±30° yaw envelope (`--strict-brep` STEP clean, 0 warnings; shared 1:1 with `lymb full` and `lymb mini` v2). Bending gave 2.20, 2.36, 2.00, twisting 2.78, 2.28, 2.10. a4, bending: 2.28, 1.96, 1.89. Its round head carries nothing, it fills the opening in the end cover's cheek. **Load there:** with 3 kg in the hand and the arm level the first wrist joint needs about 7 N·m, the palm joint about 5. The motor gives 14 for a short time and 3.6 to 5 all the time, so the wrist can't hold 3 kg level for long.

**(3) a2 and a3 were changed for the motor plugs:** the screws into the motors' backs are turned, and a2 has a notch in its edge for the plug. The notch costs strength: sideways 1.59, 1.65, 1.64 from coarse to fine, about 1.9 with a shorter one that the plug didn't clear. a3 also has a 1 mm bevel at its lower edge for the wires. All numbers here belong to the final files.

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
| Wrist, first | 80 each way, touches at about 90 | 2 mm or more |
| Wrist, second | 90 each way, touches at about 100 | 2 mm or more |

**Under the approved covers,** shoulder from 12 inward to 145 out: the bracket keeps 1.6 to its own cover and 1.1 to the arm's cover, the arm's metal 4.6 to the shoulder cover. The arm plates have 1.7 and 1.8 under theirs. Where the axis passes through, the arm cover needs a hole of 22 radius, and its rear side stays open under the cap for the wires. Neither is seen from outside.

The arm rests 7 degrees out. Against the body shapes of 2026-12-26 the straight arm swings 10 to 16 degrees inward, and the palm reaches about 17 cm past the middle with the elbow bent. Not checked again with the newest head and neck.

## Open

- **Elbow covers:** the shape is approved: a soft hollow in the front of the upper arm, so the elbow bends the full 120 degrees with 2 mm or more between the covers. It is in `../look`.
- **Wires:** see [WIRES.md](WIRES.md). By the numbers they fit through every joint. Drawn from the shoulder to the elbow (`wires.loon`), nothing tried with real wire.
- The motor sizes come from the maker's drawings. Measure a real one first.

## Covers

![elbow cover, closed and pulled apart](cover/elbow.jpg)

![shoulder and top covers, the exported parts](cover/shoulder.jpg)

![forearm and wrist covers, the exported parts, straight and bent, without the hand](cover/wrist.jpg)

**Drawings, do not print yet.** In `cover/`, from the top down:

| File | Pieces |
| --- | --- |
| `shoulder.loon` | front half, rear half: the collar and the two round caps |
| `top.loon` | upper arm above the ring seam: shell, lid |
| `upper.loon` | upper arm below the ring seam: shell, lid |
| `elbow.loon` | shell, lid, strip over the top |
| `wrist.loon` | forearm: shell, lid. Middle piece: shell, lid. End at the hand: one piece. |

- Shoulder, upper arm and elbow are drawn for the left arm, the right one is the mirror image. **Everything in `wrist.loon` is the same part on both arms,** turned 180 degrees like the metal a1 to a4.
- Wall 1.8 mm, 1.25 where the wires and the corner of a3 pass inside the middle piece. All pieces of one arm together about 430 cm³ of plastic.
- **Screws, for plastic:** 3 M3x16 (upper arm 1, elbow 2), 3 M3x12 (forearm 2, middle 1), 3 M3x10 (top 2, shoulder 1). All on the side facing the body. The middle lid's rear edge snaps in, a3 leaves no room for a second screw there. The shoulder's sits inside the collar and is reached from the armpit with the arm raised.
- **Putting it on:** the forearm shell before a3 is screwed on, the middle shell before a4 is. Then the middle lid, then the forearm's lid. The end goes on from below before the hand's lock is screwed to a4 and snaps over the edge of a4's floor. The top shell comes from outside and a little from above, its lower sides spring open by up to 9.5 mm each. The shoulder halves come last, from front and rear.
- **The button hole** in the end, 4.6 mm, faces the body. A straight 4 mm pin goes 4.5 mm in and presses the lock's release button all the way, on both arms.
- **Room for the wires:** at the first wrist joint they leave the round knuckle through a slot beside its flat end, 3.1 mm wide with rounded edges, out of sight while the wrist is straight. At the palm the knuckle is an open ring at the rear, and the hand's end has a second, flat cheek that lies over it. The wires swing in the 2.7 mm between that cheek and a3, the full 70 degrees each way, see [WIRES.md](WIRES.md). For this the hand's end is about 2 mm fuller at the rear, everywhere else it stays as slim as before. A thin wall right behind the wires keeps the wrist closed to the eye. Beside the cheek the knuckle's face runs out smoothly toward the bottom, 1.6 deep over 14 mm: the wires pass there with the palm at 70. The cheek's upper corners are rounded, its foot flares into the hand's end.
- **The chest needs a round opening** of at least 53 mm radius around the first shoulder axis: the bracket turns there, and a finger of the shoulder's cover reaches 5 mm in, inside that circle.
- The elbow motor's body belongs to the upper arm and turns inside the elbow cover, so that cover only touches a1 and the forearm motor.
- The wires have to lie flat, side by side, in the elbow's 3 mm slot. A round bundle doesn't fit.
- **Checked on the exported files:** every piece closed and in one body, no overlap with metal, motors or each other. Shoulder from 12 inward to 145 out: 0.5 mm or more. Wrist 30 side to side and 70 at the palm: 0.88 mm or more between the covers, 0.5 or more to metal and motors that turn past them. With both joints turned together the hand's end keeps 2 mm or more from the forearm.
- **Motor plugs in the wrist:** both fit, pointing diagonally, see [WIRES.md](WIRES.md).
- **The wrist's shape:** at each joint the side with the motor ends in one full round knuckle, the other side reaches past it with a round cheek. The soft edges are made of seven fine steps, 0.2 to 0.9 mm each: sand them, or they show. **The innermost step is the big one, 0.9 mm:** sand it most, or draw it finer later. The rear cheek gets thin toward its two straight edges, about 0.5 mm there.
- **The covers are made from the STL only,** not from STEP: the skins have too many faces for an exact one. `skin/` holds the approved shape as rings and slices, written by `skins.sh`.
- **a3 and the middle cover are screwed to the same motor and don't move against each other.** One small pad inside the cover rests on a3 on purpose, drawn with 0.1 mm. Everywhere else there is 0.3 mm or more.
