# rook full: wires through the arm

**Laid out in numbers.** From the shoulder to the elbow it is also drawn, as one bundle with the arm hanging: `wires.loon`. **Its start at the first shoulder joint is out of date,** see "The first shoulder joint" below. Nothing is built or bent by hand yet. Every joint should be tried with real wire before metal is made.

**What runs through:** power as two pairs of AWG 20 side by side down to the elbow motor, one pair after it. One CAN pair. Each power wire at most 1.5 thick, very fine strands. Room was kept for one more thin twisted pair to the hand; it is not planned. In the first shoulder joint it is not laid out any more. The hand as designed now does not need it, and nobody has checked whether a pair this thin is good enough for a fast data line.

**Limit for CAN and the extra pair:** at most 1.8 mm thick, twisted. That is thinner than usual hook-up wire. The two wrist joints and the elbow leave no more.

| Joint | How the wire moves | Wire in the joint | Tightest bend, radius | Extra pair fits? |
| --- | --- | --- | --- | --- |
| Shoulder, first (120 each way assumed) | two hairpins on the upper half of the ring round the motor's axis: one power pair + CAN, one power pair | 160 each | **9** | no, not laid out |
| Shoulder, sideways (12 in to 145 up) | in between the rear leg and the arm's cover, then a hairpin round the pivot between bracket and rear arm plate, CAN on the inside of the turn | 165 | 10 power, 8.5 CAN | not checked again |
| Upper arm turn (150 each way) | hairpin below the motor ring, round the elbow plates | 185 | 14 | yes |
| Elbow (14 back to 125) | flat across the back of the motor | 90 to 110 | 15 | yes, up to 1.8 thick: 2.9 mm gap |
| Forearm turn (150 each way) | hairpin round the motor | 145 | 9.4 | yes |
| Wrist, side to side (30 each way) | flat across, on the body side, out through a slot beside the round knuckle | 66 to 70 | 17 | yes, up to 1.8 thick |
| Wrist, palm (70 each way) | flat behind a3, under the hand's rear cheek, out below through the open ring | 66 | 11 | yes, up to 1.8 thick |

The wrist angles are the approved ones.

**Why 9:** a robot wire of this size, found so far only in a shop's search result, may be bent to about 6 times its thickness when it moves all the time, 9 mm for 1.5. All radii are on the inside of the bend. CAN is thinner and may be bent tighter; its wire is not chosen. Nobody has confirmed the 6 times yet, and the second joint and the forearm are simple sums from the free ring, not a 3D check.

## The first shoulder joint

The old loop had 5.4 because 19 mm of depth were counted. With the real chest and covers there are 21: from the shoulder plate (y -71.3) into the collar of the shoulder's cover (y -50), between radius 52.4 (the bracket's corners) and 57 to 59 (the collar's wall).

- **Loop A,** one power pair + CAN, three wires on top of each other in radius. Held on the chest beside the plate's slot, on the arm at 150 degrees, just above the rear leg.
- **Loop B,** the other power pair. From the slot it lies still round the underside, radius 60 to 65, and is held at 324 degrees. On the arm it is held at the same place, just below the front leg, then crosses the bracket's base to the rear leg.
- Degrees seen along the axis, arm hanging: 0 front, 90 up. Both turns move half as far as the arm and stay 52 degrees apart.
- **Into the second joint:** both go flat, side by side, between the rear leg's inside face and the side of the arm's cover, on the upper half of the leg. Free at every angle of the second joint, but only **2.1 wide**: 0.2 to 0.3 of air on each side of a 1.5 wire. CAN has to be 1.5 or thinner here, or its two wires lie side by side.
- **The oval hole in the bracket's base is not used.** Only 1.5 is left between the shoulder plate and the base, no wire gets to the hole. It can stay.

**Checked in 3D** against the exported bracket, arm plates, covers and chest covers, first joint 120 each way in steps of 6, second joint 12 in to 145 up: 0.35 to the shoulder plate, 0.6 to the bracket, 2.8 to the chest's cover, 0.4 to the collar for the power pairs. The arm never comes near the loops.

**Before this works, the shoulder's cover has to change inside, nothing visible and no metal:** the bridges at both legs and the screw's bridge on top stand in the loops' way (y -57.9 to -49.6) and have to move toward the arm. CAN on the outside of loop A has only 0.06 to the collar near 20 degrees, there the wall has to be 0.4 thinner. Not drawn yet, and it is open whether the screw's bridge finds room there.

**Not checked here:** the clamps, the bend where loop B leaves its clamp, and what the wires do when they rub in the 1.6 seam between chest and shoulder.

**Checked:** the bundle's middle line with the arm hanging straight, from the second shoulder joint to the lock, against all exported parts and motors. It goes through everywhere. The tightest place is now beside a2 at the first wrist joint, 0.35 on each side.

**The wrist bent, calculated as an elastic line of fixed length:** side to side it works over the full 30 each way, at the palm over the full 70 each way. Both joints together change nothing, because the wires are held on the middle piece in between. **Where to hold the palm's wires:** on a3's rear face, 20.6 above the palm's axis and 19.6 toward the body, pointing 58 degrees outward from straight down. From there 66 mm run free to the hand's lock. a3 is 2.25 thicker on its outer half, the wires have to stay beside that step. Checked in 3D against the exported parts, 0, 15 and 30 side to side and 0, 35, 60 and 70 at the palm, both ways, for wires 1.8 thick: 0.35 mm of air or more on each side at the first joint. At the palm 0.45 to a3, 0.2 to the middle piece's wall, 0.17 at the edge of the hand's end. **Between the two joints** the wires go round the corner inside the middle piece: they leave the first joint 20 degrees to the rear of straight down, turn to the rear, and pass a slot in the wall behind the cheek. The flat bundle twists up to about 55 degrees on the way, that's what makes it fit: 0.26 of air for the bundle's full width, no bend sharper than 9.5, with the first joint at 30 both ways. All of this is calculated, try it with real wire before gluing or tying anything.

**Plugs in the wrist:** the small motors have two sockets, opposite each other, facing outward. With the plug pushed in it stands 5.8 out of the motor and the wires need about 5 more to turn. Straight up, down or sideways that hits a cover or an angle, in every quarter turn. So the screw holes on the motors' backs are turned in a2 and a3: the plug of the first wrist motor points up and to the rear, 120 degrees from the front, and passes a notch in a2's edge. The palm motor's points up toward the body, 125 degrees from outside. Checked with a block of 12.3 x 5.2 and 0.3 of air all round, wires' first bend included: the first motor's is clear, at the palm motor only the outermost corner of the bend, 10 mm out, touches the forearm cover, so its wires have to turn a little sooner there. **Open:** the maker's drawing of the plug can't be read online. 12.3 wide and 11.8 long are a shop's figures, 5.2 thick is the socket in the motor maker's 3D file. Measure a real one.

**Not checked:** the whole path with the joints bent (each joint was calculated by itself; only the piece past the second shoulder motor was swung through, it keeps 12 mm), the way inside the chest to the plate's slot, how the wires are held, and the plugs outside the wrist.

**The covers need seams for this:** a thin ring at the upper arm turn (about 115 mm below the shoulder) and one at the forearm turn (about 388 mm below), plus a slot in the elbow cover's rim on the body side where the wire crosses.
