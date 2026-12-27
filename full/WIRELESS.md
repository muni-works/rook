# Charging through the feet, on paper
Cam, 2026-12-27: "wireless charging through to feet if we can swing it". A check, not a design. No part is chosen.

**Changed the same day:** rook full gets a plug and a charger outside, no USB-C and no charger inside. So the coils would need their own charge control in the robot. What is said about USB-C below is out of date.

**Yes, with compromises: about 300 W per foot, both feet on a floor plate, a full charge in about 3 hours.** It costs about 0.45 kg per foot and about 6 minutes of walking per charge. The coil has to go into the foot while the foot is being drawn, later it won't fit.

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

Without what the robot uses meanwhile. The computer and idle motors take about 100 W. **It should sit, or hang in its support, with its feet on the plate:** standing on bent knees costs extra power. At 300 W and 90 % about 15 W stay in each foot as heat (half the loss, a guess), and rubber and plastic hold heat well.

## The cable
- **Rectifier in the foot,** so only DC goes up. 300 W at 44 V is 7 A, 500 W is 11 A.
- Two wires of 2.1 mm² per foot, 2.8 across each. Foot to battery 1.45 m: 1.2 W lost at 7 A, 3 W at 11 A, 81 g.
- Way: ankle, shin between the sheets, behind the knee, through the hip, waist. Knee, hip and waist already have motor wires, so there it's two more wires, in the waist four, where the room beside the turn motor is only about 4 mm. **The ankle is new:** nothing crosses it so far, and the loop has to follow the whole ankle range, up to 45 degrees toes-up and down.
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
1. Cam said yes to the bay on 2026-12-27. The foot is drawn with a flat one 112 across and 8 high between heel and toes, the outside as approved.
2. A floor plate with two coils and marks or a rim for the feet, within about 10 mm. Not started.
3. One coil pair measured first: power, heat in the sole, effect of the ankle's metal.
4. A charging circuit that takes USB-C and both feet. Not chosen yet.
