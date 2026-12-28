# rook full: size, motors, weight

**Layout. No part is drawn yet and nothing is measured.** The mini's joints enlarged 1.664 times, then legs 48 mm longer and shoulders 40 mm further in on each side. Sums: [`size.ts`](size.ts). Motor positions: [`size_motors.loon`](size_motors.loon).

| | |
|---|---|
| Height | 1.82 m |
| Weight with battery | goal 70 kg, the list adds up to 68, likely 63 to 74 |
| Joints | 31: 6 per leg, 7 per arm, 3 waist, 2 neck |
| Width | 53.5 cm at the shoulders, 61 with the arms hanging, 40 at the hips |

![Front, three-quarter and side](look/look.jpg)

The outer shape is in [`look/`](look/): shapes, the check that every motor fits, and the pictures. It's a look, not a part. The two widths once compared: [`size.jpg`](size.jpg).

## Lengths, mm
| Above the floor | | From joint to joint | |
|---|---:|---|---:|
| Top of the head | 1,820 | Upper arm | 291 |
| Chest's top edge | 1,565 | Forearm, elbow to the lock for the hand | 236 |
| Shoulder | 1,427 | Thigh, hip to knee | 482 |
| Hip, forward/back axis | 928 | Shin, knee to ankle | 387 |
| Hip, turn and sideways axes cross | 780 | Between the legs' middles | 260 |
| Knee | 447 | Hips, outside | 408 |
| Ankle | 60 | Arms hanging, outside | 608 |

## Hip: the turn motor sits above the sideways motor
Order from the pelvis down: forward/back, turn, sideways. The mini has forward/back, sideways, turn. That takes the turn motor out of the thigh, which gets 110 x 107 mm in the middle instead of 128 x 128.

**In the walking simulation it costs nothing.** Mini scaled to 70 kg, straight walk set to 0.8 m/s, which really made about 0.55, same 24 shoves for both ([`hip-order.ts`](../mini/walk/new-legs/hip-order.ts)). N.m, mini's order / this one, runs that stayed up:

| | Average (rms) | 99 % of the time under | Highest, motors held to 120 |
|---|---:|---:|---:|
| Forward/back | 41 / 40 | 101 / 99 | 120 / 120 |
| Sideways | 35 / 35 | 87 / 86 | 120 / 120 |
| Turn | 24 / 23 | 64 / 62 | 120 / 120 |
| Tipping on the forward/back motor | 35 / 29 | 89 / 75 | 126 / 146 |
| Still up | 16 of 24 / 16 of 24 | | |

With 24 other shoves 14 / 20 stayed up, and tipping reached 134 / 195 once. Not simulated: toes turned out. By hand that puts up to 55 on average on the sideways motor.

**Longer legs** add about 6 % to the knee and 1.5 N.m to the forward/back motor, on average. With the knee at its real limit of 240 it averages 60 N.m, 99 % of the time under 134, and 33 of 48 shoves stay up (35 with the shorter legs).

**The forward/back motor runs at its rating (35 to 40 with good cooling).** Its heat has to go into the frame.

**A bearing of our own carries the tipping,** because RobStride gives no limit. One at each of the three hip joints: an ordinary ball bearing, 61816-2RS, 80 x 100 x 10 mm, sealed. Force and tipping together, at the simulation's hardest moments:

| Joint | Tipping, N.m | Margin at 11.2 kN | at 13.3 kN | Tips by, degrees |
|---|---:|---:|---:|---:|
| Forward/back | 195 | 1.5 | **1.8** | 0.14 to 0.16 |
| Turn | 170 | 2.2 | **2.6** | 0.14 to 0.16 |
| Sideways | 203 | 1.8 | **2.1** | 0.15 to 0.16 |

Sellers state 11.2 to 15 kN static for the same size, so buy one that says 13.3 or more. **Resolved (2026-12-27):** **NSK `6816DDU`** ($C_{0r} = 14.5\text{ kN}$, $C_r = 13.9\text{ kN}$, 80 × 100 × 10 mm) or **Schaeffler FAG `61816-2RSR-Y`** ($C_{0r} = 13.8\text{ kN}$, $C_r = 13.2\text{ kN}$) both clear the 13.3 kN gate; **avoid SKF `61816-2RS1`**, whose datasheet $C_0$ is only 11.2–13.2 kN. By calculation, with stiff rings and an estimated ball size.

**The motor drives through five spring steel sheets,** 0.2 mm each, held inside at radius 23 and outside at 31. They bend with the tipping, 120 to 135 MPa typical and 186 at most, and carry the full 120 N.m with 36 MPa. 3 N.m of tipping still reach the motor. **Sideways push isn't kept from it:** 1.1 to 4.7 kN, depending on how stiff the motor's own bearing is. Nobody has stated that.

![Hip metal](look/hip.jpg)
Left hip, drawn in [`frame/hip.loon`](frame/hip.loon). **Draft, not for making.**

| Part | Per robot | Made from | Weight each | Margin, goal 1.5 |
|---|---:|---|---:|---:|
| Pelvis tube, both forward/back motors inside | 1 | stock tube 5 x 1/8 inch, 6061 | 410 g | 2.0 with its rings |
| Pelvis bearing ring | 2 | 6061, turned and drilled (identical L/R) | 100 g | see pelvis tube |
| Hip arm | 2 | 7075, milled (100% symmetric, rotated 180° Z) | 390 g | 1.6, [all grids](#margins-on-every-grid) |
| Monolithic `hip-bracket` (barrel + front ring + turn hub) | 2 | 7075-T651, milled monolithic (100% L/R symmetric; replaces old bracket-tube + bracket-hub + 2× ring, fixes unfastened hub joint, -4 parts, -20 M4 screws) | 395 g | ≥ 1.5 (was 1.5 in 6061) |
| Drive sheets, 5 per joint | 30 | spring steel 0.2, laser cut | 8 g | see above |

Margins are from the exported parts, at the hardest moments of both walks below, shoves included, calculated as if everything that touches were joined solidly. The hip arm on four grids down to 0.8 mm, the others on 1.5 or finer: 2 mm, used before, made them look up to twice as good.

The hip arm's inner corner beside the turn motor is round with 3 mm now, before it was sharp and gave 1.8. The motor's own edge is sharp, so the round sits in a 1.5 mm deep groove around it. In both parts' files the round is drawn as short straight pieces or small steps: the shop has to be told that it is a radius of 3.

**Screws** are listed at the top of each drawing in [`frame/`](frame/), with lengths and how deep they sit. The bearing's inner ring is glued onto its hub, that keeps the hub from sliding out.

**A mistake found while listing them:** the drive sheets had their nine inner holes evenly spaced, the RS04 has them in threes. Corrected. A spacer below and a washer above the sheets were missing too.

**Hips and knees have no end stops of their own.** The motors' software limits hold the range, as at the waist. The knee's metal meets at about 120 degrees, 10 past its range.

**Wires past the forward/back joint, on paper:** out of the pelvis on top, through the seam between the covers. There the ring from 56 to 70 round the axis is free all the way round, measured on the exported parts. Then down to a tie on the hip arm's roof, a little in front of the axis. Over the whole swing the wire needs only 20 to 30 mm of slack, and the room above the arm is empty for it.

**Turn joint, on paper:** down the outer rear of the turn motor, 64 to 68 from its axis, then to the middle of the sideways motor's back. For 45 degrees each way, an assumption, the wire needs about 25 mm of slack. Behind the sideways motor there's plenty of room.

**Sideways joint, on paper:** the tie on the motor's back sits right on the joint's axis. So the wires only bend there and need no slack. From there straight down into the thigh tube and through the slots beside the fan.

**Open:** the tube's real inside (the motor has 0.3 mm of air).

### Heat out of the hip motors
**Thin paste, no pads.** Each motor's front is screwed flat onto its ring or the hip arm, the ring sits in the tube. With paste on these faces the forward/back motor is only 2 to 4 degrees warmer than its ring, dry 6 to 13. The motors come out as before.

Minutes until the first motor's housing is at 75 degrees, from 25, calculated by [`heat/pelvis.ts`](heat/pelvis.ts), nothing measured: dry 27 at 0.4 m/s and 10 at 0.55, **with paste 29 and 12.**

- **The metal isn't what holds the heat back, the cover is.** In front of and behind the tube there are only 3 to 5 mm of air.
- **An air way is kept free:** a slot in the tube's bottom, 40 x 24, right below the cable opening. Air can pass between the two motors' backs, 9 cm2. By itself it changes nothing.
- The tube with the slot: 2.60 on the 1.5 mm grid, 2.23 on the 1.0 one, without it 2.63 and 2.29. The weakest place stays the cable opening on top, not the slot. Finer grids weren't run with the slot.

### Can rook walk and charge all day?
Goal: 30 minutes of slow walking, 45 on the pad with nearly straight knees, again and again, no motor housing over 75 degrees. **Only with a fan.** Calculated by [`heat/cycle.ts`](heat/cycle.ts) until the days repeat, nothing measured. Hottest housing, degrees:

| | Room | Forward/back | Turn | Sideways | Knee | Over 75 |
|---|---:|---:|---:|---:|---:|---|
| 1. Metal behind, closed cover | 25 | 100 | 93 | 94 | 91 | in the second walk |
| | 30 | 105 | 98 | 99 | 96 | after 28 minutes |
| 2. Gel from the metal to the cover, no fan | 25 | 87 | 80 | 81 | 82 | in the second walk |
| | 30 | 92 | 85 | 86 | 87 | after 29 minutes |
| **3. Gel and a fan in each thigh, 3 l/s** | 25 | **61** | 57 | 61 | **67** | never |
| | 30 | **66** | 62 | 66 | **72** | never |
| 3 without gel, 3 l/s | 25 | 64 | 60 | 65 | 70 | never |
| | 30 | 69 | 65 | 70 | 75 | just at it |

- **Why gel isn't enough:** a leg makes about 260 W while walking, about 105 averaged over the round. That has to leave through the cover's outside, and still air takes only about 10 W per m² and degree there. Even if all the metal had the same temperature, 2 would reach 76 at 25 degrees, 81 at 30. An aluminum cover would hardly change that.
- **Without a fan** a round of 75 minutes allows about 17 minutes of walking closed and 22 with gel, at 25 degrees. At 30 it's 15 and 19.
- **The fan does the work, the gel gives 3 degrees more.** The knee is the hottest then, not the hip.
- **How sure:** if the air takes heat only 60 % as well, 3 stays under 75 (69 and 74). **If the motors need 15 % more torque than simulated, 3 reaches 80 at 25 degrees and 85 at 30.** The simulation is good for +-30 %. So the real walk's heat has to be measured before anyone counts on all day.

**Where the air goes:**

![Blue: air in. Red: air out. Right: left leg cut in the middle, the fan's place yellow](look/vents.jpg)

- **In** at the seams at waist and hips, 2 to 3 mm wide as they are. Past the hip motors, down the thigh tube to the fan, past the knee motors, **out** at the knee's seams and above the ankle. **No new slot, no wider seam.**
- **The way is there** in the drawn metal: 11 cm² at the narrowest beside the turn motor, about 5 at the knee. Cables aren't counted. 3 l/s need roughly 30 Pa, my estimate.
- **The fan's place** is the one kept free in the thigh tube, 82 round and 40 long. One fan per leg, two in all, a few watts each. It needs a ring of foam between tube and cover, or the air runs in a circle. It would be heard.
- A fan in the chest can't do this, the waist's turn motor closes the way down.

**Rain:** the seams aren't tight today either, but a fan pulls drops and dust in at waist and hips, right above the motors. So in rain the fan stays off, and rook has the 22 minutes of version 2. A fine mesh behind the seams helps against splashes and dust, not against rain, and costs air. **Blowing the other way** would keep the hips dry and draw in dirt from the floor instead.

**Cam picked 3 on 2026-12-27.**

**Where the gel goes,** soft, between metal and cover. It sticks to the metal, the cover comes off without the motors:

| Place | Size, mm | Gap |
|---|---|---|
| Pelvis tube, front and rear, between the cover's ribs | 56 x 33 each | 3.4 to 5.3 front, 4.5 to 6.6 rear |
| Knee tube, over the top from front to rear | 90 wide, 160 along the curve | 2.0 to 2.8 |

The sides stay free for the air. None on the thigh tube: the fan's air cools it.

**The leg goes 38 degrees out** without an opening to be seen while standing. For that the ball between hip and thigh has a radius of 71.5, the hips are 6 mm wider per side right above the seam, and the seam runs lower on the outside. Turned out by more than about 25 degrees, the opening's edge shows. The thigh's cover may be only 1.8 mm thick beside the bracket.

**Bearings with those loads:** about 2.1 forward/back, 1.8 turn, 2.2 sideways. The turn joint tips by up to 225 N.m, more than the 170 above. The hip arm's inner corners are its weakest place and get rounder next.

## Walk and heat
**Default walk: 0.4 m/s, with a straighter standing knee. 0.55 m/s for short stretches, with the old walk's settings.** Both in [`walk/walk.json`](walk/walk.json), printed by [`walk/table.ts`](walk/table.ts). At 0.4 the body is 2 cm higher than in the old walk, steps are 10 % longer and slower. After a shove both take quick short steps for 1.5 seconds.

| | 0.4, old walk | **0.4, default** | **0.55, old walk, used** | From |
|---|---:|---:|---:|---|
| Standing knee bent, degrees | 45 | 38 | 44 | simulation |
| Forward/back, average N.m | 34 | **28** | **42** | simulation |
| Sideways | 30 | **29** | **30** | simulation |
| Turn | 23 | **18** | **26** | simulation |
| Knee, both motors together | 71 | **53** | **73** | simulation |
| Falls without a shove, runs of 7 seconds | 0 of 32 | 1 of 56 | 0 of 32 | simulation |
| Still up after a shove | 78 of 96 | 68 of 96 | 79 of 96 | simulation |
| Heat, both forward/back motors together, W | 163 | **111** | **249** | torque x maker's figures |
| Minutes to 75 degrees, no heat lost | 11 | **14** | **8** | estimate |
| Minutes, metal behind and a plain cover | 14 | **28** | **10** | estimate |
| Minutes, with a small fan and vents | 19 to 26 | **60 or more** | **12 to 15** | estimate |

- Minutes count from 25 degrees to the first motor's housing at 75. With heat loss that's the knee at 0.4 before, the forward/back pair in the others.
- **The heat paths are estimates, nothing is measured:** 2,300 J per degree for two motors in their tube, 1,050 for the sideways motor, 700 to 1,300 for the metal behind at 1.2 to 3 W per degree, 0.5 W per degree through the cover, 1.2 to 2 W per degree with a fan.
- **The price of the straighter knee:** it catches fewer shoves. At 0.55 m/s that was 60 of 96 for only 2 minutes more, so the old walk stays there.
- Not drawn: fan and vents, see "Can rook walk and charge all day?" No belt.

## Thigh, knee and shin metal

![Leg metal](look/thigh.jpg)
Left leg, drawn in [`frame/thigh.loon`](frame/thigh.loon) and [`frame/shin.loon`](frame/shin.loon). **Draft, not for making.** Both knee motors and both ankle motors sit in the shin. The thigh holds the knee motors' outputs with two side plates.

| Part | Per robot | Made from | Weight each | Margin, goal 1.5 |
|---|---:|---|---:|---:|
| Thigh head, in front of the sideways motor | 2 | 7075, milled | 660 g | 2.2 |
| Thigh tube | 2 | stock tube 3.5 x 1/8 inch, 6061, sawn straight, 163 long | 380 g | 2.3 |
| Fork block, tube to side plates | 2 | 7075, milled | 320 g | 1.8 |
| Fork side plates (`fork-plate-out` 2×, `fork-plate-in` 2×, chiral) | 4 | 7075 sheet, 3.2 mm, laser cut (2× out + 2× in) | 60 g | 1.9 |
| Disc between motor and side plate (`knee-disc`) | 4 | 7075-T6 sheet, 4.0 mm, flat laser cut (nested w/ `shin-sheet`/`knee-plate`, zero lathe work) | 15 g | not judged alone |
| Knee tube, both knee motors inside | 2 | the pelvis's tube, 112 long | 370 g | 1.7 |
| Knee plate (`knee-plate`, 100% flip-invariant, 1 SKU) | 4 | 7075 sheet, 4 mm, laser cut, edge drilled (9°/27° clocked) | 50 g | 3.0 |
| Shin block, knee tube to shin sheets | 2 | 7075, milled | 380 g | 2.1 |
| Shin sheets, knee to ankle | 2 of each | 7075 sheet, 4 mm, laser cut | 210 g | 1.5 |
| Box between the sheets, low | 2 | 7075, milled, 96 long | 210 g | 1.5 |

Both legs from the thigh head to the ankle: 6.0 kg without screws. The margin above is the lowest of all grids.

### Margins on every grid
Thigh and knee parts with all their screw holes and the wires' notch. The knee's set screws themselves are by hand only.

| Grid, mm | 1.5 | 1.2 | 1.0 | 0.8 |
|---|---:|---:|---:|---:|
| Hip arm | 2.10 | 2.24 | **1.59** | 1.94 |
| Hip bracket with its ring | 2.09 | 2.11 | 2.12 | **1.50** |
| Thigh head | 3.25 | 3.04 | 3.17 | **2.17** |
| Thigh tube | 2.68 | **2.25** | 2.48 | 2.39 |
| Fork block | 1.94 | 2.01 | 1.93 | **1.78** |
| Side plates | 2.36 | **1.94** | 1.95 | 2.17 |
| Knee tube | 2.16 | 1.90 | **1.70** | 1.76 |
| Knee plates | 7.77 | **3.00** | 4.44 | 4.89 |
| Shin block | 3.19 | 3.01 | 2.33 | **2.11** |
| Shin sheets and box: ankle to the lower motor | 1.85 | 1.91 | 1.86 | **1.76** |
| beside the box's top | 1.84 | **1.54** | 1.59 | 1.60 |
| round the lower motor | 2.78 | 2.39 | 2.29 | **2.28** |
| round the upper motor | 2.17 | 2.12 | **1.70** | 1.85 |

From the exported parts at the hardest moments of both walks, shoves included, each alloy with its own yield (7075: 435, 6061: 240). Below the thigh tube the parts touch only round their screws. The last 1 mm beside a clamped face or a screw's rim is left out: there the number belongs to the calculation, not to the part. If the two ankle motors carried nothing at all, the lowest spot, beside the box's top, would have 1.49.

- **Two parts were changed because of the finer grids:** the shin block holds the knee tube further round, with 12 screws instead of 10 (the tube had fallen to 1.36). The shin sheets are 1 mm wider at the rear beside the box's top (1.48 before).
- **Countersinks are drawn as true 90 degree cones:** the knee tube's twelve M4 from the inside, 8.4 across at the inner face, the thigh tube's eight M5 from the outside.

- **No front or rear plate on the shin.** Closing it was tried: front, rear, both, and all round. Not needed once the sheets keep their full width past both motors.
- **For that the ankle rods are bent outward** and pass outside the sheets, see [ankle rods](#ankle-rods-and-cranks).
- **The side plates are 3.2 mm, not 4.** With 4 the thigh's cover would have 0.6 mm left at one spot.
- **Each ankle motor has 6 of its 8 screws.** The other holes would weaken the sheets' edges or be in the rods' way.
- **Ankle motors 16 mm lower,** the rods' lower joints at ankle height, 33 behind the ankle, 19 and 20 to the side. Cranks are 19 mm and sit partly inside the sheets' motor holes. The rods' gearing is 1.7:1. The foot goes from 30 toes up to 25 toes down, 20 to each side, less when both come together: see [the foot](#foot-and-ankle-metal).
- Over the whole bend of 0 to 110 the metal keeps at least 2 mm to the other half's cover. Between the side plates and the knee tube are 0.5 mm.
- **Fan in the thigh tube,** Cam's decision, blows down to the knee: 60 x 60 x 25, in a printed TPU holder (50 g) that is pressed into the tube at z 602 to 632, no hole in the tube. It goes in from above before the thigh's head and comes out the same way. The cables pass in two slots of 34 x 9 beside it, the rest of the slots is closed with foam. A ring of soft foam, 20 high, glued round the tube, closes the 2.6 to 13.5 mm to the cover. About 11 m³/h at 30 Pa are needed. The fan is picked, see [covers](#covers-of-chest-waist-pelvis-and-hips). Hole spacing of 50 and corners of 5 are the usual sizes, not measured.

**The head has to be milled.** Between the sideways motor and the thigh's cover are only 28 mm. The thigh tube itself, cut open there, had a margin of 0.3.

- **Knee motors in their tube:** ten headless M2.5 screws per end, through the tube into the knee plate's edge. They carry the turning force, about 200 N each. There's no room for heads: 2 mm to the tube's end, 0.5 to the side plate. Pushes sideways hardly load them, because the fork clamps both motors from outside.
- **Side plates:** all heads sunk flush, the outside is only 3.5 mm away. So each uses 6 of the motor's 9 screws, the heads of all nine would touch. By friction they hold about 180 N.m, the motor gives 120.

### Wires through the knee
**On paper, nothing bent by hand yet.** Both knee motors sit in the shin, so their wires cross the knee too.

- **A hairpin loop on each side,** in the empty ring between side plate and outer disc, r 35 to 63 from the axis. One end is held on the thigh in front of the side plate, the other moves with the shin. Bending by 110 degrees moves the loop's turn by about 70.
- **Down into the shin** through a notch in the knee tube's end, 10 wide, low in front. There the wires go side by side, one deep: past the tube they have only 3 of room, |y| 50 to 53 from the leg's middle.
- **Per side:** plus and minus for the motors, plus and minus for the charging coil, AWG 20 each, two deep in two rows. The CAN pair lies in a third row on one side. Per leg that is 1.0 mm² for each pole.
- **Bends:** 13.0 and 11.5 radius, 10.0 in the third row. The ring is about 3.7 deep at its tightest, with the disc's thinner wall. The wires need 3.0.
- **The wire must be a robot wire with strands of 0.05.** 1.5 thick at most, made for a moving bend of 6 times its thickness. Ordinary AWG 20 has strands up to 0.2, they would stretch by about 0.9 % at every step and likely break early.
- **Warmth and voltage** are fine: about 6 degrees and 0.07 V while walking slowly, 0.6 V at 40 A.

**Open:** how many steps the wire lasts, its data sheet, and that nobody notices when one of two parallel wires breaks.

### Wires at waist and ankle
**On paper, calculated, not drawn and not tried.**

- **Down the chest:** in front of the lean motors there's a free shaft on each side, 20 to 25 deep and 45 wide, from under the battery to the waist.
- **Waist:** tied on the front crossbar above and beside the turn motor below. Turn and lean together change the way by up to 57 mm. The wires take that up as an S, half of it in the shaft, half round the waist between z 1066 and 1125, in front of the rods. They pass inside the sleeve and must not get between a rod and its crank.
- **Ankle:** only the two coil wires cross it, in front. They change by about 32 mm over the foot's whole range and take that up sideways. In front of the shin's metal there's 20 of depth and about 70 of width inside the sleeve.

**Open:** try both loops with real wire. How the wires stay clear of the lean rods isn't checked in motion.

### Ankle rods and cranks
Drawn in [`frame/ankle-rods.loon`](frame/ankle-rods.loon). **Draft, not for making.**

| Part, per leg | From | Weight | Price each for 2 / 100, my guess |
|---|---|---:|---:|
| Upper rod, 259 long | S700MC sheet, 7, laser cut, one bend | 110 g | 35 / 10 |
| Lower rod, 169 long | the same, 6 | 57 g | 30 / 9 |
| Crank, 2 | 7075, milled | 16 g | 70 / 18 |
| Crank pin, 2, and rod pin, 2 | 42CrMo4, turned | 11 g | 25 / 5 |
| Plain ball bearing, 2 GE 6 above, 2 GE 6 FW below | bought | 4, 8 g | |

- **Flat strips instead of round rods with screwed ends.** No thread, no locknut, nothing that can come loose. The upper joints tilt by only 0.4 degrees over the whole range, so the crank's flat face beside the eye keeps the rod from twisting, 3 degrees at most.
- **Least air over the ankle's whole range,** rods twisted as far as the crank lets them: 0.68 upper rod to shin sheet, 0.79 lower one, 2.5 to the approved outside, 3.4 to the sheets' screw heads. One upper and one lower rod fit both legs, turned round.
- **Strength by hand** at the motor's full 36 N.m, 1.9 kN, bent shape and buckling included: 2.0 upper, 2.4 lower. The round one had 1.6.
- **The lower joints need a wide bearing.** Official Schaeffler INA datasheet for **[GE6-FW](https://medias.schaeffler.com/en/product/rotary/plain-bearings/spherical-plain-bearings/radial-spherical-plain-bearings/ge6-fw/p/347144)** (ISO 12240-1 Series G, 6 × 16 × 9 mm, $C = 5\text{ mm}$, $d_K = 13\text{ mm}$, $C_r = 5.85\text{ kN}$, $C_{0r} = 14.6\text{ kN}$) confirms **$\alpha = 21^\circ$** (not 22°). To keep max twisted tilt strictly inside 21°, `ankle-rods.loon` now steps the crank's outer twist-stop ring (`r = 6..9 mm`) proud by +0.335 mm (0.165 mm nominal gap to the rod eye, keeping `r < 6 mm` recessed at `BALL - 3.0` for the upper `GE6-UK` inner ring; exact B-rep STEP verified) and mills the upper eyes parallel to the crank at standing (1.1° upper, 1.9° lower) plus lower eyes 1.3° / 0.12°: max upper tilt drops to 0.59° (min air +0.072 mm, zero binding), max rod twist drops from 3.00° to **1.05°**, and max lower `GE6-FW` tilt at full twist stays **≤ 20.89°** (20.75° upper, 20.89° lower) across the entire approved ankle range. Both rods stay left/right symmetric.
- **The length can't be adjusted.** The ankle's zero is set in software.
- The foot's rear block now has M8 threads for the rod pins, before M5 which was too weak for a pin standing out 9 mm.

## Foot and ankle metal
![Foot without its cover, from above and from below. Orange: the coil's place](look/foot.jpg)

Left leg, drawn in [`frame/foot.loon`](frame/foot.loon), all parts fit right too. **Draft, not for making.** The outside, the shin and the walk stay as they are.

| Part, per leg | From | Weight | Price each for 2 / 100, my guess |
|---|---|---:|---:|
| Foot plate | 7075 sheet, 7, laser cut | 466 g | 45 / 15 |
| Heel pad, toe pad | 7075 sheet, 9, laser cut | 153, 110 g | 30 / 9, 25 / 8 |
| Front block, rear block | 7075, milled | 222, 130 g | 160 / 45, 140 / 40 |
| Cross | 42CrMo4, turned and milled | 140 g | 150 / 40 |
| Pin, 14 x 59.2 | 42CrMo4, turned | 67 g | 40 / 10 |
| Sole, ribbed, 6 thick | TPU, printed | 116 g | 15 / 8 |
| **All** | | **1.40 kg** | |

- **Joint:** the pin sits in the shin sheets, the cross turns on it for toes up and down. Its two stubs carry the blocks for tilting sideways. Bought sleeves with a flange, no ball bearings.
- **Range:** 30 toes up, 26 down, 20 sideways, then metal meets metal, at 31, 26 and 21. The rods' limits are narrower at both together:

| Toes up | Sideways, each way |
|---:|---|
| 30 | none |
| 25 | 10 |
| 20 | 15 |
| from 15 up to 15 down | 20 |
| 20 down | 15 |
| 25 down | 10 |

Straight lines in between. The software has to limit both together. At 30 up the rods are up to 0.7 too short for 5 sideways. At 25 down with 20 sideways they would hit the shin's sheets by up to 1.4.

- **Both walks fit into that.** The simulated ankle could go 45 up, and the crouched walks used up to 45 even without shoves. With the ankle stopped at 25 up and 10 sideways both walks stay up as often as before: 34 and 41 of 48 hard shoves, before 34 and 37. They lean on the stop often, so the walking program has to keep the ankle off it.

- **Least air over that range:** 0.16 between rear block and shin box at 25 down, 0.31 between front block and shin box at 30 up, 0.35 between front block and shin sheets at 20 sideways. Rods to the sheets, see [ankle rods](#ankle-rods-and-cranks). Metal to the foot's outside at least 3.9.
- **Rods' lower joints** tilt up to 20.7 degrees with their pins tipped 8 down, see [ankle rods](#ankle-rods-and-cranks).
- **Coil's place:** 112 across, 9 high, for a coil of 8, open to the sole. The sole there is a skin 3 thick, 3 above the floor. The two wires go up through a hole of 9 in the plate, over the front block and up the shin's front, with a loop at the ankle.
- **Sole:** ribs across under heel and toes. Six M4 from below, comes off for a new one.

**Strength,** yield over highest stress, at the hardest steps of both walks, shoves included, all parts together, joined only round their screws. Goal 1.5.

| | 1.5 mm | 1.2 | 1.0 | 0.8 |
|---|---:|---:|---:|---:|
| Foot plate | 3.05 | 1.84 | 2.42 | 2.10 |
| Heel pad | 2.86 | 3.17 | 2.69 | 4.83 |
| Toe pad | 3.68 | 2.59 | 4.99 | 4.88 |
| Front block | 3.02 | 2.38 | 2.53 | 1.99 |
| Rear block | 3.16 | 2.62 | 2.45 | 2.03 |

- The last 1 mm beside the screws' pressed circles is left out, as in the other parts. In the foot plate it reaches 1640 MPa on the finest grid, 480 on the one before. That is where the calculation ties the parts together, so it says little about the real plate.
- With a plate of 6 the hole for the wires fell to 1.46 on the finest grid. So the plate is 7 and the pads 9 instead of 10.
- By hand: cross's stubs 2.2, pin 2.6, against 650 MPa.

- **Two M3 holes for the shoe** at x 20, 43.5 to each side, countersunk from below.

**Open:** the sole's grip and wear.

## Knee: two RS04 on one axis
**Decided: (b).** 
Standing on one leg with the knee at 90 degrees needs **193 N.m** (182 before the legs got longer; the table and figures below still have 182), hip straight over the ankle. It's more than the 167 scaled from older legs, because the mini's thigh is longer than its shin.

| | Peak at 90 degrees | All the time, walking | Fastest, no load | Weight | Width | Moving parts besides motors |
|---|---:|---:|---:|---:|---:|---|
| One RS04, direct | 120, **too weak** | 29 to 40 | 20.9 rad/s | 1.4 kg | 52 mm | none |
| (a) RS04 with rods | 240 | **29 to 40** | 19.8 | 2.2 kg | about 85 | crank, rod, 2 rod ends, knee bearings |
| **(b) two RS04** | **240** | **57 to 80** | **20.9** | **3.0 kg** | 104 | **none** |
| (c) RS04 with 2:1 belt | 228 | 54 to 76 | 10.5 | 2.7 kg | about 100 | 2 pulleys, belt, tensioner, bearings |

- **Rods can't hold 2:1 over a knee.** For 108 degrees of knee the motor would have to turn 216, and a rod locks up before 180. The best rods found give 2.1:1 in a deep squat but only about 1:1 between 20 and 40 degrees, where the robot walks. Kept over the whole range, 1.27:1 is the most.
- **Walking needs 38 N.m on average at the knee, 53 at a quicker pace.** With one RS04 or with rods that's at or over its limit. With two it isn't.
- (b) costs 0.8 kg more per knee than (a), 1.6 kg in all, and one more motor per leg. It fits the enlarged cover: 151 mm outside, about 133 needed.
- Weight and width of (a) and (c) beyond the motor are guesses.

**Hip forward/back: one RS04, direct.** It needs about 109 N.m in the same squat and up to its full 120 when shoved. That's tight. Two motors per side don't fit into the pelvis: 111 mm each side, 100 there. Rods can't: the hip swings 145 degrees. A 2:1 belt would do, for about 1.3 kg more per side. First step if the hip turns out too weak.

**Speed is enough.** In the mini's walking simulation, shoved, the knee reaches what would be 7.8 rad/s here. An RS04 still gives about 95 N.m at 13.6 rad/s. Holding every joint to about 6 rad/s didn't make it fall more often: 16 of 24 shoves ended upright, against 15 without the limit.

## Motors and torque, N.m
| Joint | Motor | Needed on average, 0.4 / 0.55 m/s | It gives all the time | Needed at most | Peak |
|---|---|---:|---:|---:|---:|
| Hip forward/back | RS04 | 28 / **42** | 29 to 40 | **120** | 120 |
| Hip sideways | RS04 | 29 / 30 | 29 to 40 | 105 | 120 |
| Hip turn | RS04 | 18 / 26 | 29 to 40 | 73 | 120 |
| Knee | 2 x RS04 | 53 / 73 | 57 to 80 | 182 | 240 |
| Ankle, both motors, rods about 1.7:1 | 2 x RS06 | 25 / 16 | 28 to 38 | 128 | 125 |
| Waist lean, both motors through rods, 0.41:1 at 30 degrees | 2 x RS04 | 56 at 30 degrees | 24 to 33 | 56 at 30 degrees | 98 |
| Waist turn | RS03 | small | 13 to 20 | 37 | 60 |
| Shoulder, 2 per arm | RS03 | 18, arm level | 13 to 20 | 36 with 3 kg | 60 |
| Upper arm turn, elbow | RS06 | 5 | 8 to 11 | 15 with 3 kg | 36 |
| Forearm turn, 2 wrist joints | RS00 | 1.6 | 3.6 to 5 | 7 with 3 kg, palm joint 5 | 14 |

- "All the time" is the maker's figure, standing still to turning, on a large metal plate. A real mount gives less. **An RS04 holds its full 120 only for 1 to 3 seconds.**
- Leg figures are the mini's simulation, scaled by weight and height, +-30 %. The rest is by hand. **Holding the chest 30 degrees forward takes 64 per motor, more than it gives all the time: only for a while.** Deeper bending comes from the hips. The simulated knee and hip were cut off at 120.
- **Hip sideways is the one to watch.** Recordings of another small robot, scaled the same way, gave up to 60 there on average instead of 30. Standing on one leg takes 77.

- **Arm lengths, from the middle of the shoulder:** first wrist joint 426.5, palm joint 488.5, the hand's lock 527. The load in the hand counts 90 further out. **The first wrist joint can't hold 3 kg with the arm level all the time, only for a while.** An earlier version said 3.6 there, it left out the way from the joint to the lock.
- The walking simulation has each arm as a plain rod without wrist or lock. The hand sitting 8.5 further out moves the arm's weight by about 2 mm, so it wasn't run again.

## Do the motors fit?
![Motors inside the outer shape](look/look-motors.jpg)

Every motor and the battery keep at least 5 mm to the outside, the lower ankle motor 4.5, 3 in the arms, room for a 2.5 mm cover included. Not checked: brackets, raised arms. Chest and waist are checked closer below.

- **Moved from the enlarged positions, no joint moved except the hip turn:** waist lean motors 49 mm forward, ankle motors 10 and 23 mm back and 16 mm down, upper arm motor 85 instead of 132 mm from the shoulder. The first shoulder motor stays where it was, its face is now 77.3 mm from the shoulder's middle.
- **The battery is a new block,** 140 x 124 x 227 mm, 3 layers of 32 cells, between the shoulder motors. The old block ran into them, that was a mistake in the first layout.
- Hand and forearm clear the hips by 26 mm when the arm swings.
- **Waist lean** works like the mini's ankle: a cross joint in the waist, its middle at z 1090, two RS04 low in the chest, two rods. It needs no extra height, but takes the lowest 12 cm of the chest. It weighs about 3.7 kg, the two motors included (metal guessed).
- The waist cover is a stretch fabric sleeve that gives way when the chest leans, see [covers](#covers-of-chest-waist-pelvis-and-hips).

### Chest and waist, everything at once
Boxes and cylinders in the approved outside, standing. Not real parts: screws, rod ends and cables' plugs are not in it, except the legs' plugs on nerv pro. Air in mm.

| | Place, x y z | Closest |
|---|---|---|
| Waist turn RS03 | 0, 0, 1021 | hip motors 4.4, outside 5.0 |
| Two waist lean RS04, held by their rear rings, outputs outward | -27.5, +-28.1, 1194.9 | battery 5.6, each other 4.0, outside 6.9 |
| Battery, 140 x 124 x 227 | -10, 0, 1374 | shoulder motors 4.7, outside 7.4 |
| nerv pro, 110 left to right x 100 x 31 high | -6, 0, 1504 | battery 1.0, outside 7.1 |
| Heat pad and plate on it, together at most 5.5 | up to z 1525 | outside 3.2 at the corners: **round them** |
| Shoulder motor plates, 6 | at the motors' faces | outside 7.6 |
| Brake resistors, two per side, one above the other | -10, +-71.5, 1315 | 2 all round, off the battery |
| Place for a fan, 60 x 60 x 25 | 53, 0, 1202 | frame 1.5 all round |
| Collar, round 80, free for the head's lock | from z 1525 up | |

Outside means the cover's outer face, 2.5 of it is the cover.

- **Lean range: 30 forward, 15 back, 20 to each side, as an oval,** for example 21 forward together with 14 sideways. With real rod ends the full corners don't clear. An earlier version here allowed them, it was checked with thin rods only.
- Rods 9 mm round steel, 111.6 between the joints, with M6 threads inside both ends (1.5 of wall, about 55 MPa at the hardest push). Locknut at the lower end only: at the upper one it would touch the lean motor, so that thread is glued. Cranks 62.1. Upper joints at 32.5, +-64.4, 1178.7, lower ones at 30.2, +-28.1, 1073.2. Leverage at the worst place 0.41 forward, 0.44 sideways. Holding the chest 30 forward takes about 68 per motor.
- **A frame of flat, bolted sheet has room:** 3 mm in front (x 68) and behind (x -85), from the lean motors up to the shoulder plates. See below.
- **The legs' wires are tight at one spot.** There is a way 14 mm wide down to the waist, then only 3.7 to 4.2 beside and behind the waist turn motor, for wires about 3.5 thick. The waist cover has to be about 1.2 thick there on the inside, that leaves about 2 of air at the sides. The motor holder's fingers are in front and behind, so the wires pass at the sides. Wires flat side by side, the loop for turning above the motor.

### Waist, the metal
Drawing: [frame/waist.loon](frame/waist.loon), from the pelvis tube up to the yoke between the lean motors. The yoke has a foot 28 wide on the stop plate, above it 18.4 between the two plates of the chest frame.

- **Stops:** a flat plate on the chest meets posts on the hub. They touch at 99 to 105 % of the oval, in every direction. Up to there the least air is 0.8 (rod to lean motor), 0.6 at the rod ends' own seats. The lean motors' plugs and cables have to stay off the rods' side.
- **Room to the outside,** cover included: 4.1 at the saddles, 2.2 in front of the motor holder, where the cover is 1.2 thick. The rest has more than 5.
- **The motor holder is one turned and milled part,** not bent straps: the straps' upper screws, M3, would each have to hold about 3 kN, and the bearing's seat has to run true to the motor.
- **The saddles' faces are round behind the holder's fingers,** 0.15 of air before the screws pull them together. Flat ones, as drawn before, overlapped the fingers by 2.2 mm.
- **The lower rod ends must swivel 17 degrees,** a rod end does 13 on a full seat. So they sit on a small stepped steel washer.

Strength, yield over highest stress, on four grids. Loads: both lean motors at their limit (105 forward or 108 sideways, half of each together), 60 turning, 880 N down, 300 N level. Against the stops: 2.8 kN in front and behind, 4.4 at the side, 2.2 at the corners. Goal 1.5.

| | 1.5 mm | 1.2 | 1.0 | 0.8 |
|---|---:|---:|---:|---:|
| Saddle | 7.62 | 6.68 | 7.14 | 6.50 |
| Pelvis tube, 6061, at the saddles' screws | 2.63 | 2.27 | 2.29 | 2.56 |
| Motor holder | 2.55 | 2.02 | 2.05 | 1.90 |
| Hub, rods and cross | 3.84 | 3.53 | 3.54 | 3.34 |
| Hub, against the stops | 2.24 | 2.23 | 1.94 | 1.86 |
| Yoke | 6.75 | 6.07 | 5.99 | 5.11 |
| Stop plate, 10 thick | 3.55 | 3.25 | 3.21 | 3.74 |
| Crank | 2.28 | 1.58 | 1.55 | 1.53 |

The last millimetre beside a screw's pressed circle is left out. Falls and hits are not in it. The tube also carries the hardest moment of one hip over to the other one, both highest stresses added.

The hub's stops once more with finer grids, only the piece round each post. The posts have a cutter's radius of 4 to 5 mm at the foot, drawn. The last grids agree within 15 %:

| | 0.8 mm | 0.6 | 0.5 | 0.4 |
|---|---:|---:|---:|---:|
| Front post | 3.85 | 2.82 | 3.06 | 3.28 |
| Rear post | 3.23 | 2.20 | 2.37 | 2.05 |
| Ear, sideways | 1.82 | 1.86 | 1.75 | 1.74 |
| Rear corner post | 2.95 | 2.62 | 2.73 | 2.52 |

The stop plate too, 10 thick. The yoke's block presses on it like an elastic bed that can't pull. A bed twice as stiff changes the lowest number by under 10 %:

| | 0.8 mm | 0.6 | 0.5 |
|---|---:|---:|---:|
| Side | 3.74 | 3.19 | 3.21 |
| Rear corner | 4.51 | 4.04 | 3.66 |
| Front corner | 8.88 | 6.07 | 6.46 |
| Front | 6.75 | 4.82 | 4.65 |
| Rear | 5.46 | 4.88 | 4.73 |

**The cross by hand.** Four pins of 10, bending 98 mm3 each, 5.4 from the shoulder to the sleeve's middle. 42CrMo4 hardened and tempered, yield 650.

| | On one pin | Bending | Margin |
|---|---:|---:|---:|
| Hard push: both rods 1.93 kN, 880 N down, 300 level, 60 turning | 2.99 kN | 16.1 N.m, 164 MPa | 4.0 |
| On the side stop with 4.4 kN, 300 up, 300 level, 60 turning | 3.39 kN | 18.3 N.m, 187 MPa | 3.5 |

The sleeves get 34 MPa at most.

**Drive sheets:** lower than at the hip, 60 instead of 120 N.m turning and 138 instead of 195 tipping. Keeper and clamp are like the hip's.

**The bearing's keeper by hand,** when rook hangs in its support and the legs pull. Legs and pelvis are about 35 kg, taken three times: 1 kN on eight M2.5, 130 N each. The hardest lean tips with 107 N.m on top, 510 N more on the hardest loaded one. The keeper reaches in over the bearing like a lever, so the screw itself gets about twice that, 1.25 kN. An 8.8 screw holds 2.2 kN, **1.7 times that.** The keeper bends with 114 MPa, stainless sheet takes about 200.

Its screws sit at 33, 78, 123 and 168 degrees on both sides, none in front. The metal round them is 1.05 at the keeper, 0.88 at the motor holder, where it only surrounds the thread.

The hub's two front horns turn 0.7 above the keeper. Before, their corners reached 0.5 into it.

About 1.15 kg without motor, bearing and screws. Price each for 2 pieces and for 100, my guess, no shop asked: hub 350 / 90 dollars, motor holder 300 / 80, yoke 150 / 40, saddle 120 / 30, crank 100 / 25. The plate, keeper and drive sheets are laser cut.

**The waist turns 45 degrees to each side,** like the mini's. The turn motor's software limit does that, for the cable loop. No stop in the metal.

**Every turning joint was checked through its whole range,** metal against metal, least air in mm: hub to keeper 0.54, saddles to the motor holder's fingers 0.15, clamp to motor holder 0.40, cross to hub and yoke 0.40, a rod end's neck of 10 to hub 0.60 and to crank 0.15 over the whole oval, hip arm to its ring 0.60, thigh head to the bracket's tube 0.54, knee tube to the side plates 0.50. The waist was turned all the way round. The lean stop touches only at its end. Without cables and screws' heads. **The rod ends' necks may be 10 thick only from 9 mm off the ball's middle outward.** If they are that thick at 8 mm already, they touch the crank. **Resolved (2026-12-27):** **Aurora Bearing `AM-M6T`** (alloy steel motorsport PTFE-lined male M6×1.0, $B = 9.0\text{ mm}$, $H = 7.0\text{ mm}$, $D = 19.0\text{ mm}$, $C_0 = 17.72\text{ kN}$; commercial alternative **`MM-M6T`** $C_0 = 7.3\text{ kN}$) has a Ø6.0 mm male shank transitioning directly out of the 19 mm head (`r = 9.5 mm`) — well under the Ø10 mm neck limit from 9 mm outward — and clears `lean-crank`'s Ø20.0 mm eye pocket by 0.5 mm radially (`waist-hub` Ø22.3 mm pocket by 1.65 mm). Standard DIN ISO 12240-4 Series K rod ends (`GAKR6-PW`, `FLURO GAXSW 6`) have $d_2 = 20\text{ mm}$, which leaves 0.0 mm radial air in `lean-crank` without opening the pocket; measure the bought `AM-M6T` / `MM-M6T` samples before cutting the cranks.

**Open:** the cover that gives way, cables.

### Chest, the metal
Drawing: [frame/chest.loon](frame/chest.loon), picture: [look/chest-layout.jpg](look/chest-layout.jpg). Flat parts and bars, nothing bent. One part is turned, the neck's riser.

| Part | Pieces | From | Grams each |
|---|---:|---|---:|
| Lean motors' plates | 2 | 7075, 6 | 131 |
| Beam between them | 1 | 7075 bar 18.4 x 23 | 109 |
| Crossbars at its ends | 2 | 7075 bar 10 x 23 | 70 |
| Floor under the battery (w/ integral brake-resistor heatsink wings) | 1 | 7075, 3 (direct M4 mount for 4× brake resistors, back-to-back pair per side) | ~185 |
| Front sheet, back sheet | 1 + 1 | 7075, 3 | 361, 280 |
| Shoulder plates | 2 | 7075, 6 | 138 |
| Shoulder to front, shoulder to back | 2 + 2 | 7075, cut outlines | 39, 54 |
| Rails beside the battery | 2 | 6061 bar 10 x 12 | 45 |
| nerv pro's plate | 1 | 6061, 4 | 150 |
| Its ties to front and back sheet | 2 + 2 | 7075, cut outlines | 24, 37 |
| Neck's riser | 1 | 6061, turned, 62 across, 31.5 high | 157 |
| **All** *(2× `resistor-plate`, 4× `resistor-block`, 4× Al spacers deleted: -10 parts, -12 M4 screws, -94 g)* | **22** | | **2.3 kg** |

- **Room to the outside,** cover included: 3.0 at the closest, shoulder to front sheet. nerv pro's plate has 1.5 to nerv pro, the battery at least 1.0 all round.
- **Battery:** stands on 1 mm of insulation, its case is screwed to the rails from the sides with four M4. It comes out forward, after the cover and the front sheet.
- **Neck:** the mini's lock (`arm-chest-lathe`, 6 x M4 on a 24 circle) sits on the riser, its rest face at the height of the neck's foot. **Open:** its button has to be reached from outside at the collar.
- **Heat of the lean motors:** paste between motor and plate, then beam, crossbars, front and back sheet. Not calculated yet with the covers on.
- **Assembly:** yoke between the plates first, then both motors, their rear screws from between the plates with a hex key, 18 wide, open at the top and in front. Then beam, crossbars, floor. The beam's screws and pins are outside the motors' rims.
- **Left and right:** lean motors' plates, shoulder plates and the ties to the back sheet are mirrored, each side has its own file. All others fit both sides, the crossbars front and back too.
- **Metal round holes:** at least 2.0 between every countersink and the part's edge. Less in two places: 1.9 at the upper front screw of each shoulder plate, there the cover is only 0.6 away, and 1.9 at the stop plate's cut-out. Between two countersinks 0.9 at the lean motors' plates, 1.4 at the crossbars, 1.3 at the shoulder plates. Checked with [frame/edges.ts](frame/edges.ts) on the exported files.
- **Cable ways,** widest bundle: arms 6 thick through the 20 x 10 opening, legs 15, head 18, waist 10, resistors 10, charging plug to the battery's top 10. Behind the battery's top edge there is only 2 in the middle, so its leads leave at the rear corners.
- **Kept free:** the fan's place. The charger stays outside the robot.
- **Feet:** [charging through the soles, on paper](WIRELESS.md).

**Strength,** yield over highest stress. All parts together, joined only round their screws, on three grids lined up with the 3 mm sheets. Goal 1.5.
- **Waist:** both lean motors at their limit (105 forward or 108 sideways, half of each together), 60 turning, 880 N down, 300 N level.
- **Arms:** both shoulder motors' full 60 N.m, 43 across it, 100 N level, 150 N up or down, all at the shoulder plates. That doesn't depend on the arm's length.

| | Waist, 1.5 mm | 1.0 | 0.75 | Arms, 1.5 mm | 1.0 | 0.75 |
|---|---:|---:|---:|---:|---:|---:|
| Lean motors' plates | 2.20 | 2.06 | 2.16 | 3.83 | 3.38 | 3.16 |
| Beam between them | 3.90 | 3.51 | 2.89 | 3.67 | 3.67 | 2.69 |
| Front crossbar | 4.40 | 4.26 | 3.93 | 4.16 | 3.92 | 3.42 |
| Rear crossbar | 5.72 | 4.99 | 3.39 | 4.38 | 3.78 | 2.72 |
| Floor | 6.75 | 5.92 | 6.31 | 5.72 | 4.92 | 5.15 |
| Front sheet | 4.34 | 3.73 | 3.62 | 3.57 | 3.27 | 3.27 |
| Back sheet | 3.79 | 3.43 | 3.32 | 3.65 | 3.52 | 3.42 |
| Shoulder plates | 4.95 | 4.61 | 4.84 | 2.43 | 2.03 | 1.74 |
| Shoulder to front | 9.33 | 7.95 | 9.00 | 3.40 | 3.75 | 3.61 |
| Shoulder to back | 4.99 | 4.81 | 3.74 | 5.03 | 4.20 | 3.72 |
| Rails | 7.35 | 5.70 | 6.73 | 4.32 | 3.39 | 3.69 |
| nerv pro's plate | 17.82 | 13.23 | 12.42 | 6.19 | 5.10 | 5.27 |
| Its ties and the riser | 16.57 | 10.92 | 11.39 | 5.93 | 4.37 | 4.28 |

- **Do the screws hold by friction alone?** Friction 0.15, clamped with 5.5 kN per M4 and 9 kN per M5. The least share of the hardest push that friction holds, over all grids and loads:

| Joint | Screws | Friction holds | Pins |
|---|---|---:|---|
| Beam to front crossbar | 4 M4 | 0.38 | two 4 x 14 |
| Beam to rear crossbar | 4 M4 | 0.41 | two 4 x 14 |
| Lean motor's plate to beam | 5 M4 | 0.54 | two 4 x 30 |
| Yoke to lean motor's plate | 5 M5 | 1.28 | none |
| Floor to beam | 4 M5 | 1.08 | none |
| Floor to crossbars | 4 M4 | 1.37 | none |
| Crossbars to front and back sheet | 6 M4 | 1.81 | none |
| Shoulder plate to its two braces | 2 M5 | 1.69 | none |
| Shoulder braces to front and back sheet | 4 M4 | 1.10 | none |

- **So the beam has pins:** two at each end, 4 x 14, and two right through it and both lean motors' plates, 4 x 30, hardened. If friction did nothing, the hardest loaded pin gets 4.9 kN, about 387 MPa of shear. The metal round it gets 170 MPa of 435.
- The four M5 per end drawn before could not hold either, 0.74, and their countersinks almost touched each other. They are M4 now and only clamp. The floor's four screws into the beam are M5 instead of M4.
- In the waist's calculation the arms are held fast, so the joints at the shoulder plates get more there than in the robot, 1.11. They are judged by the arms' loads. With M5 instead of M4 friction alone holds 1.69 there, before it was 1.02.
- All numbers are new, with the final shape.
- The last millimetre beside each screw's pressed circle is left out, there the number belongs to the calculation.
- **The lean motors' housings: open.** They are in the calculation as plain aluminum rings, 60 outside, 47.5 inside, 15 deep. These stand-ins reach 358 MPa at the hardest push on the waist, right at a screw: 1.59, 1.15, 0.67 against 6061 on the three grids. RobStride's [manual](https://cdn.shopify.com/s/files/1/0673/6848/5000/files/ROBSTRIDE_04_User_Manual.pdf?v=1775299646) gives neither the housing's material nor an allowed load on housing, output or flange. On our side all ten rear screws are already in use, and a wider seat wouldn't help much, because the peak is at the screws. Holding each motor at its front too would take most of the load off, that would be a new part. Cam decided to leave it for the first build and accept the unknown.
- Falls, hits and the heat aren't in it.

**The neck,** with 63 N level at the head's middle, 60 N up or down and the neck motors' 5.5 N.m:

| | 1.5 mm | 1.0 | 0.75 |
|---|---:|---:|---:|
| Lowest margin, nerv pro's plate | 7.66 | 7.12 | 5.97 |
| Wobble forward, Hz | 26 | 25 | 24 |
| Wobble sideways, Hz | 36 | 36 | 35 |
| Turning, Hz | 130 | 128 | 129 |

Goal 15 Hz. With 2 kg moving at the head's middle, more than the 1.5 kg assumed for the head. The neck's own softness isn't in it, only the chest up to the lock. The push moves the head's middle 1.8 mm forward or 0.8 sideways.

## Covers of chest, waist, pelvis and hips
![Closed from front and behind, and the pieces apart](look/torso-covers.jpg)

Printed, PETG or ASA in the robot's color, 1.8 mm wall. Files in [`body/cover/`](body/cover/), the outside comes straight from the approved shape. **Not measured yet, nothing may be printed.** Snap forces, the fabric and its folds are guesses until a real part exists.

| Piece | cm³ | Held by | Least air to metal, mm |
|---|---:|---|---:|
| Chest front, rear | 263, 279 | four snap tongues per side, two M3x12 under the neck's edge | 1.6 |
| Cap of the charging plug | 1 | snaps in, fingernail notch | 0.2 to the shell |
| Waist: ring below, collar above in two halves | 31, 13, 18 | cable tie on the waist cage, collar round the chest's yoke with two M3x10 | 0.2 ring, 0.3 collar |
| Pelvis front, rear | 63, 63 | ribs on the tube, two hooks each, two M3x10 from below | 0.3 at ribs and hooks |
| Hip, each side: cap, inner piece, carrier (`carrier` 2× identical, rotated 180° Z) | 123, 25, 32 | carrier with four M4x16 on the turn motor's rear, the rest snaps on | 1.0, ledges 0.4 |

Together about 1.4 kg in PETG.

- **Order:** pelvis with the legs off, then waist ring, sleeve and collar, hips, chest last. The seams at waist and hips stay open, the thigh fans draw their air there.
- **Waist sleeve:** stretch fabric in the robot's color, needs to stretch by at least 100 % along its length. A cord in each hem, below in the ring, above in the collar. 95 to 103 mm long standing, 65 to 145 with full lean and turn. At the very end of lean and turn together it touches the lean rods lightly.
- **Charging plug:** Amass `XT60E-F` between the shoulders at z 1537, behind a flush 26 x 16 cap, on a bent 2 mm holder on nerv pro's plate. Lower down, nerv pro's battery plug is in the way. **Datasheet verified (2026-12-27):** Amass `XT60E-F` flange is 34.0 × 15.8 mm with **25.0 mm center-to-center M3 mounting holes**, matching `chest.loon`'s `plug-holder` (`±12.5 mm`, 17.6 mm cutout). Still check a physical sample for exact flange depth before bending.
- **Neck lock:** a 3.4 mm pinhole on the back, 3 below the neck's seam, pressed with a 2.5 mm hex key. For that lock, turn motor and stop screw sit turned round by 180 degrees, and the cable coil's moving end is tied on the other side of the neck.
- **Hip:** the turn motor's cable has to leave forward or backward. The lower edge over the thigh ends 0.7 to 0.8 thick, 0.4 at the thinnest spot, before it ran out to a knife edge. In a picture the seam looks the same.
- **Waist ring:** 1.7 thick in front and behind, 1.0 at the sides, where the legs' wires pass inside.
- **Open:** the lean motors' plugs have only about 14 mm to the chest's cover, the cable's bend there isn't checked.

**Fan in each thigh:** Orion OD6025-48HBIP68, 60 x 60 x 25, 28 to 60 V, 5.3 W, 42 m³/h free, IP68. Two of them, $26 each ([RS](https://us.rs-online.com/product/orion-fans/od6025-48hbip68/71732509/), 2026-12-27). It runs straight from nerv pro's switched 48 V output, so there's no 12 V supply.

## Weight, kg
| | | Range | From |
|---|---:|---:|---|
| 12 RS04: hips 6, knees 4, waist 2 | 17.0 | | maker |
| 5 RS03, 8 RS06, 6 RS00 | 11.2 | | maker |
| Metal frame, legs and body | 12.0 | 7.5 to 17 | estimate |
| Metal frame, both arms | 3.6 | 2 to 5.5 | estimate |
| Screws, rod ends, bearings | 1.5 | 1 to 2.2 | guess |
| Battery with case | 7.8 | 7.3 to 8.6 | estimate |
| Head with 2 neck motors, neck | 2.6 | 1.9 to 3.4 | estimate |
| 2 hands at 0.7, with their locks | 1.7 | 1.2 to 2.5 | given, guess |
| Covers and soles | 7.6 | 5.6 to 9.3 | scaled from the mini, 2.5 mm walls |
| Power board, converters, sensors | 1.5 | 0.9 to 2.2 | guess |
| Wiring | 1.6 | 1 to 2.5 | guess |
| **Total** | **68.1** | **63 to 74 likely** | |

**The frame decides.** For 70 kg it may weigh 17.5 kg, arms included. The mini's frame enlarged with metal of the same thickness would be about 22.6, and the robot about 75.

## Battery
Slow walking takes about **690 W**: 410 heat in the leg motors, 80 motion, 100 computer and idle motors, 100 arms and waist. The last two are guesses.

**96 cells of 21 x 70 mm, 5 Ah, 12 in series: 1.73 kWh, about 2 hours.** 1.6 hours if it draws 30 % more. Only about 1 hour if the legs need as much torque as in those recordings.
