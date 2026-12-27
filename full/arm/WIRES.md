# rook full: wires through the arm

**Laid out in numbers.** From the shoulder to the elbow it is also drawn, as one bundle with the arm hanging: `wires.loon`. Nothing is built or bent by hand yet. Every joint should be tried with real wire before metal is made.

**What runs through:** power as two pairs of AWG 20 side by side down to the elbow motor, one pair after it. One CAN pair. Room is kept for one more thin twisted pair to the hand; it is not planned, only checked. The hand as designed now does not need it, and nobody has checked whether a pair this thin is good enough for a fast data line.

**Limit for CAN and the extra pair:** at most 1.8 mm thick, twisted. That is thinner than usual hook-up wire. The two wrist joints and the elbow leave no more.

| Joint | How the wire moves | Wire in the joint | Tightest bend, radius | Extra pair fits? |
| --- | --- | --- | --- | --- |
| Shoulder, first (120 each way assumed) | hairpin round the motor's axis, power on one half of the circle, CAN on the other | 155 | **5.4** power, 7.2 CAN | yes, lies beside CAN: 3.6 of 5.5 mm |
| Shoulder, sideways (12 in to 145 up) | up through an oval hole in the bracket's base, then a hairpin round the pivot between bracket and rear arm plate, fixed leg inside, moving leg outside | 165 | 8 | yes, second layer: 8.5 mm gap |
| Upper arm turn (150 each way) | hairpin below the motor ring, round the elbow plates | 185 | 14 | yes |
| Elbow (14 back to 125) | flat across the back of the motor | 90 to 110 | 15 | yes, up to 1.8 thick: 2.9 mm gap |
| Forearm turn (150 each way) | hairpin round the motor | 145 | 9 | yes |
| Wrist, side to side (30 each way) | flat across, on the body side, out through a slot beside the round knuckle | 66 to 70 | 17 | yes, up to 1.8 thick |
| Wrist, palm (70 each way) | flat behind a3, under the hand's rear cheek, out below through the open ring | 66 | 11 | yes, up to 1.8 thick |

The wrist angles are the approved ones.

**Open: the two shoulder loops are too tight.** A robot wire of this size with very fine strands, found so far only in a shop's search result, may be bent to about 9 mm radius when it moves all the time. The first shoulder joint has 5.4, the second 8, the forearm turn just 9. The wires would probably break early there. Ordinary AWG 20 is worse. The loops have to be laid out again before a wire is chosen.

**Checked:** the bundle's middle line with the arm hanging straight, from the second shoulder joint to the lock, against all exported parts and motors. It goes through everywhere. The tightest place is now beside a2 at the first wrist joint, 0.35 on each side.

**The wrist bent, calculated as an elastic line of fixed length:** side to side it works over the full 30 each way, at the palm over the full 70 each way. Both joints together change nothing, because the wires are held on the middle piece in between. **Where to hold the palm's wires:** on a3's rear face, 20.6 above the palm's axis and 19.6 toward the body, pointing 58 degrees outward from straight down. From there 66 mm run free to the hand's lock. a3 is 2.25 thicker on its outer half, the wires have to stay beside that step. Checked in 3D against the exported parts, 0, 15 and 30 side to side and 0, 35, 60 and 70 at the palm, both ways, for wires 1.8 thick: 0.35 mm of air or more on each side at the first joint. At the palm 0.45 to a3, 0.2 to the middle piece's wall, 0.17 at the edge of the hand's end. **Between the two joints** the wires go round the corner inside the middle piece: they leave the first joint 20 degrees to the rear of straight down, turn to the rear, and pass a slot in the wall behind the cheek. The flat bundle twists up to about 55 degrees on the way, that's what makes it fit: 0.26 of air for the bundle's full width, no bend sharper than 9.5, with the first joint at 30 both ways. All of this is calculated, try it with real wire before gluing or tying anything.

**Plugs in the wrist:** the small motors have two sockets, opposite each other, facing outward. With the plug pushed in it stands 5.8 out of the motor and the wires need about 5 more to turn. Straight up, down or sideways that hits a cover or an angle, in every quarter turn. So the screw holes on the motors' backs are turned in a2 and a3: the plug of the first wrist motor points up and to the rear, 120 degrees from the front, and passes a notch in a2's edge. The palm motor's points up toward the body, 125 degrees from outside. Checked with a block of 12.3 x 5.2 and 0.3 of air all round, wires' first bend included: the first motor's is clear, at the palm motor only the outermost corner of the bend, 10 mm out, touches the forearm cover, so its wires have to turn a little sooner there. **Open:** the maker's drawing of the plug can't be read online. 12.3 wide and 11.8 long are a shop's figures, 5.2 thick is the socket in the motor maker's 3D file. Measure a real one.

**Not checked:** the whole path with the joints bent (each joint was calculated by itself; only the piece past the second shoulder motor was swung through, it keeps 12 mm), the path from the chest to the first joint, how the wires are held, and the plugs outside the wrist.

**The covers need seams for this:** a thin ring at the upper arm turn (about 115 mm below the shoulder) and one at the forearm turn (about 388 mm below), plus a slot in the elbow cover's rim on the body side where the wire crosses.
