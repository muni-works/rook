# Charging through the feet, on paper
Cam, 2026-12-27: "wireless charging through to feet if we can swing it". A check, not a design. No part is chosen.

**Changed the same day:** rook full gets a plug and a charger outside, no USB-C and no charger inside. So the coils would need their own charge control in the robot. What is said about USB-C below is out of date.

**Yes, with compromises: about 300 W per foot, both feet on a floor plate, a full charge in about 3 hours.** It costs about 0.45 kg per foot and about 6 minutes of walking per charge. The coil has to go into the foot while the foot is being drawn, later it won't fit.

## First version: rook stands on a floor pad
Cam, 2026-12-27: "Standing will be a good first version". The chair comes later. On paper, nothing measured. The plug on the back stays.

**It works if rook stands with its knees almost straight: 345 Wh, that's 30 minutes of slow walking, are back in about 45 minutes. But the hips cool slower than the battery fills.**

![Foot cut in the middle, on the pad](look/floor-pad.jpg)
*Green: coil in the foot, coil in the pad. Between them the rubber sole.*

Both feet evenly loaded, weight 50 mm in front of the ankles, that's about the middle of the feet. From the walking simulation's standing mode ([`walk/standing.ts`](walk/standing.ts)), +-30 % like the walk:

| | Knees bent 38 degrees, as in the walk | Knees bent 7 degrees |
|---|---:|---:|
| Each knee motor (4) | 16 N.m, 19 W | 2 N.m, under 1 W |
| Each ankle motor (4) | 3 W | 3 W |
| Each hip motor (6) | under 1 W | under 1 W |
| All leg motors | 90 W | **13 W** |
| Computer, idle motors | 100 W, guess | 100 W, guess |
| Arms hanging, chest upright | 20 W, guess | 20 W, guess |
| **Standing, total** | **210 W** | **135 W** |
| Left for the battery, of 600 W | 390 W | 465 W |
| **345 Wh are back after** | **53 min** | **45 min** |
| If the 600 W are counted at the pad, 10 % lost on the way | 63 min | 51 min |
| Knee motors after 30 minutes of walking, 72 degrees | **go on warming, to 84** | cool to 57 |

- **7 degrees, not 0:** the simulation's knee ends at 2, and a little bend leaves room for balancing. With the weight right over the ankles, the bent knees would take 122 W instead of 90.
- Standing still, one of a motor's three windings can get up to twice its share of the heat. At 7 degrees that doesn't matter.
- **The hips decide the next walk.** After 30 minutes of walking they are at about 77 degrees, after 45 minutes on the pad still at about 63. The next walk then takes only about 6 minutes to 75 again, after 2 hours of standing 11. Same estimate as for the hips' heat path. **For 30 minutes of walking in every round it takes a fan,** see "Can rook walk and charge all day?" in [SIZE.md](SIZE.md).
- 600 W is still a guess, 300 W per foot. Near a full battery the current drops, so it takes longer there.

**How the feet have to stand:** both flat, side by side, 260 between their middles, as they hang. Each coil within about 10 mm of the pad's, to be measured. Turning a foot doesn't matter for a round coil. **My pick for guiding:** marks on the pad that the cameras find, and a low sloped rim round each foot's place, 5 high, so that the foot slides the last 10 to 20 mm in as it's set down. Rubber, touches only the sole. How exactly rook steps isn't known yet, so the slope's width is a guess.

| | Can be bought | We'd have to design |
|---|---|---|
| Pad | mains supply with 48 V, about 700 W; ferrite tiles, stranded coil wire | two coils, their driver, the plate with rims and marks, detecting a foot before it switches on |
| Foot, each | ferrite, wire, power parts | flat coil 112 x 8, rectifier |
| In the robot | the battery's own protection | charge control for 12 cells, 50.4 V, and a signal to the pad for how much |

No finished set found whose coil and box both fit. **One coil pair is enough for a first try:** on a table with the foot's metal above it, for power, heat, gap and offset. On the robot one pair gives 300 W, that's about 2 hours for 345 Wh.

**The chair later, is there room in the back?** Not behind today's cover. The bought 1 kW coil, 160 across and 19 high, lacks 21.5 mm between chest frame and cover, 44 mm behind the pelvis. A flat one of our own, 112 x 8, lacks 5 mm in the back. **But sitting on any chair with the feet on the same pad works without a new coil.**

## What fits in a sole
| | Per foot | From |
|---|---|---|
| Foot outside | 275 long, 123 wide, 67 high | drawing |
| Coil | flat, 110 across, under the middle of the foot | width less 6 mm of wall and rim per side |
| Height | 8 mm: wire 2.5, ferrite 3, aluminum 1, cover 1.5 | estimate |
| Weight | about 0.45 kg: ferrite 0.13, copper 0.08, aluminum 0.03, holder 0.06, rectifier and capacitors 0.08, cable 0.08 | sum, the last four are guesses |
| Coil to floor coil | 9 to 11 mm: cover 1.5, rubber sole 6, floor plate's cover 2 to 3 | assumed |

- **No weight on the coil.** Ferrite is brittle. Heel and toes carry, the coil sits between them behind a stiff cover.
- **Metal:** the ankle and its rods are right above. The ferrite faces up, the aluminum over it keeps the field off them. No steel screws inside the coil or within about 15 mm of its edge (a guess, to be measured).

## Power others get
| What | Power | Coil on board | Gap, mm | Efficiency |
|---|---:|---|---|---|
| [Module for transport robots, 48 V](https://psu.deltaww.com/en/products/wireless-charging-system/MOOVair%2001%2048V) | 1,000 W | 160 across, 19 high, plus a box 168 x 82 x 28, together 1.5 kg | 0 to 20, up to 20 sideways | up to 93 %, wall to battery |
| [Reference design, 24 V](https://www.microchip.com/en-us/tools-resources/reference-designs/300w-wireless-power-transfer-reference-design), search result only, page not read | 300 W | not stated | 5 to 10 | over 90 % |
| [Small coil, example circuit](https://www.we-online.com/components/media/o122593v410%20ANP070d_Proprietary%20wireless%20power%20transfer%20solution%20for%20high%20performance.pdf) | 100 W | 53 x 53 x 6.5 | 6 | over 90 % |
| [Research, coils in the soles](https://www.all-about-industries.com/97-percent-efficiency-humanoid-charges-inductively-through-the-feet-a-157ad678c0dc87b88bef263523c5e16b/) | 3,600 W per coil | about 120 across | not stated | 97 %, floor to the robot's DC side |

The 1 kW module is too wide and too heavy for the foot. The research shows our size of coil isn't the limit, but it isn't for sale. 300 W is what a coil between the small one and the module should give with ordinary parts. No product found that fits as it is.

## Time for 1.73 kWh
| | Into the battery | Full charge |
|---|---:|---:|
| USB-C, one port | 240 W at most | 7 to 8 hours |
| USB-C, two ports | 480 W at most | about 4 |
| **Feet, 300 W each** | **600 W** | **about 3** |
| Feet, 500 W each, if heat allows | 1,000 W | about 2 |

Without what the robot uses meanwhile. The computer and idle motors take about 100 W. Standing costs a little more, see above. At 300 W and 90 % about 15 W stay in each foot as heat (half the loss, a guess), and rubber and plastic hold heat well.

## The cable
- **Rectifier in the foot,** so only DC goes up. 300 W at 44 V is 7 A, 500 W is 11 A.
- Two wires of 2.1 mm² per foot, 2.8 across each. Foot to battery 1.45 m: 1.2 W lost at 7 A, 3 W at 11 A, 81 g.
- **At most 7 A per foot, so 300 W, with the knee's thin wires.** There each pole is two wires of 0.5 mm². With 7 A they get about 15 degrees warmer, 43 if one of the two breaks. With 11 A it would be 37 and 105, too much. By hand.
- Way: ankle, shin between the sheets, [the loop at the knee](SIZE.md#wires-through-the-knee), through the hip, waist. Knee, hip and waist already have motor wires, so there it's two more wires, in the waist four, where the room beside the turn motor is only about 4 mm. **The ankle is new:** nothing crosses it so far, and the loop has to follow the whole ankle range, up to 45 degrees toes-up and down.
- **Own two wires per foot, all the way.** They go into the same charging circuit as USB-C, on the battery's own charging connection. Nothing flows backwards through nerv pro's leg ports.

## What the weight costs in walking
Walking simulation with heavier feet, 8 runs each, scaled to 70 kg. No shoves tried. N.m, average:

| 0.4 m/s | Forward/back | Turn | Sideways | Knee | Heat in the leg motors |
|---|---:|---:|---:|---:|---:|
| as it is | 28 | 18 | 29 | 53 | |
| 0.5 kg more per foot | 30 | 19 | 32 | 53 | about +10 % |
| 1.5 kg more per foot | 32 | 21 | 35 | 52 | about +20 % |

All runs stayed up. With 0.5 kg that's about 40 W of 690, or 6 to 7 minutes less out of 2 hours. At 0.55 m/s it's about +4 %.

## Conditions
1. The bay is firm, Cam, 2026-12-27. The foot is drawn with room 112 across and 9 high between heel and toes, for a coil of 8, the outside as approved.
2. A floor pad with two coils, marks and a low rim, see above. Not started.
3. One coil pair measured first: power, heat in the sole, effect of the ankle's metal.
4. Charge control in the robot for both feet, 50.4 V. Not chosen yet.
