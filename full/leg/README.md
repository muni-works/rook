# rook full: leg covers

**Drawings, do not print yet.** Nothing has been printed or tried on real parts. The metal is in [`full/frame/`](../frame).

![leg covers closed from outside and from inside, and pulled apart](cover/legs.jpg)

The pieces are drawn for the left leg, the right one is the mirror image. Run with `VCAD_LOON_PATH` set to the repo root.

| File in `cover/` | Pieces | Plastic, one leg |
| --- | --- | --- |
| `thigh.loon` | shell with the knee's outer disc, lid with the inner one | 185 + 116 cm³ |
| `shin.loon` | shell with the round knee, lid | 185 + 51 cm³ |
| `foot.loon` | shoe: rear, front | 38 + 79 cm³ |
| `sleeve.loon` | soft sleeve round the ankle | 32 cm³ |
| `foot-sole` in [`frame/foot.loon`](../frame/foot.loon) | soft sole, 6 thick | 97 cm³ |

- **One thin line in front and one behind,** near the inner edge of the leg. Nothing to be seen from outside. The shin's line curves away under the knee's inner disc, so its lid comes off alone: the ankle motors are behind it.
- **Wall 1.8,** 1.2 beside the ankle rods and in the sleeve's groove, 2.4 in the shoe.
- **Screws, for plastic:** one M3x16 each for thigh and shin, two for the shoe. The thigh's sits under the hip's cover, the shin's low on the inner side, the shoe's under the sole.
- **Air for the motors** comes in at the hip's seam, as wide as in the approved picture. It leaves at the knee's seams and through the 1.6 gap between sleeve and shoe, about 5.5 cm². No slot was added. In the thigh nothing stands in the way between z 605 and 635, where the fan sits.

## Putting it on

1. Shin shell from outside over the knee tube, before the knee's side plates and the thigh.
2. Sleeve like a sock over the ankle, its bead into the groove in the shell's lower edge.
3. Shin lid from the other leg's side, 7 too low, then up. Two hooks catch behind the shell. One screw.
4. Thigh shell from outside, 6 forward of its place, back in line for the last 12. Lid 5 too high, then down. One screw, then the hip's cover over it.
5. Shoe's rear piece from behind with its front end 6 degrees up: the two heel lips go under the pad, then swing it down.
6. Shoe's front piece from above, 10 ahead of its place, then push it back. Two screws from below through the foot plate, x 20, y 43.5 each side.
7. Sole last, six M4. It covers the screws and the lips.

## Checked by calculation

| | Smallest air, mm |
| --- | --- |
| Thigh to the hip's bracket, leg 25 in to 38 out | 0.78 |
| Thigh to the turning knee tube | 0.70 |
| Shin cover to thigh cover, knee 0 to 110 | 0.64 |
| Shin cover to the thigh's metal, knee 0 to 110 | 1.0 |
| Ankle rods to the shin cover, foot's whole range | 1.1 |
| Ankle rods to the sleeve | 3.7 |
| Shoe, rear to front | 0.20 |
| Shoe to the front block | 0.40 |
| Shoe to shin cover and shin's metal, foot's whole range | over 3 |

- Where a cover sits on metal it has 0.2 of air: thigh tube, knee tube, foot plate.
- **The sleeve bends.** Tilted more than about 15 degrees the foot pushes against its lower end, and a gap opens on the other side between sleeve and shoe. With both directions together the shoe touches it earlier: about 0.6 deep at toes 10 down and 10 sideways, 2 or more at the ends. That soft filament stands this over many steps is not shown.
- **Upper half of the knee tube:** nothing touches it over 90 mm of width, there's room for gel, 2.0 to 2.8. The shell slides over it sideways when it goes on.
- **Open:** the wires across the knee. Between side plate and disc there is an empty ring, about 4.5 deep. No opening into the shin has been cut yet.
- The soft edges of thigh and shin are made of seven fine steps, 0.2 to 0.9: sand them, or they show.

`skin/` holds the approved shape as rings, written by `skins.sh`. The shoe's shape is the mini's, 1.66 times as large. The covers are made from STL only.
