# rook full: parts list, whole robot

**A list, not an order.** Nothing here is released to be made or bought. Every metal part is a draft until its exported file and the real motors are measured.

Prices are single pieces without shipping and tax, read 2026-12-27 unless noted. **my guess** = no shop asked. **open** = nothing chosen or no price found.

## What has a price

| What | Dollars |
|---|---:|
| 31 joint motors, one shop that shows all four types in stock | 9,174 |
| Two thigh fans | 52 |
| Feet, metal and soles, my guess for 2 of each | 1,210 |
| Ankle rods, cranks, pins, my guess for 2 of each | 610 |
| Waist, milled parts, my guess for 2 of each | 1,240 |

**No honest total yet.** Missing: metal of hips, legs, chest and arms, the battery, the boards, the head, the hands and all small parts.

## Motors

| Motor | Where | Pieces | In stock | All |
|---|---|---:|---:|---:|
| RS04 | hips 6, knees 4, waist lean 2 | 12 | [$330](https://www.roboticscenter.ai/store/product/robstride-04) | 3,960 |
| RS03 | waist turn 1, shoulders 4 | 5 | [$306](https://www.roboticscenter.ai/store/product/robstride-03/), 2026-12-26 | 1,530 |
| RS06 | ankles 4, upper arm turn 2, elbows 2 | 8 | [$312](https://www.roboticscenter.ai/store/product/robstride-06), 2026-12-26 | 2,496 |
| RS00 | forearm turn 2, wrists 4 | 6 | [$198](https://www.roboticscenter.ai/store/product/robstride-00), 2026-12-26 | 1,188 |
| **Joints** | | **31** | | **9,174** |

The neck's two joints are not in the 31 pieces above, their motors are listed with the [head](head/README.md). The hands' motors are in the [hand's list](hand/BOM.md).

## Metal

Pieces per robot. Materials, sizes and screws with their lengths stand at the top of each drawing.

| Where | Parts | Drawing |
|---|---|---|
| Pelvis and hips | pelvis tube 1, ring 4, hip arm 2, bracket tube 2, bracket hub 2, drive sheet 30, spacer 6, washer 6 | [hip.loon](frame/hip.loon) |
| Thighs | tube 2, head 2, fork block 2, side plate 4, knee disc 4 | [thigh.loon](frame/thigh.loon) |
| Shins | knee tube 2, knee plate 4, shin block 2, shin sheets 2 + 2, box 2 | [shin.loon](frame/shin.loon) |
| Ankles | upper rod 2, lower rod 2, crank 4, crank pin 4, rod pin 4 | [ankle-rods.loon](frame/ankle-rods.loon) |
| Feet | foot plate 2, heel pad 2, toe pad 2, front block 2, rear block 2, cross 2, pin 2 | [foot.loon](frame/foot.loon) |
| Waist | saddle 2, motor holder 1, keeper 1, hub 1, clamp 1, spacer 1, drive sheet 5, cross 1, yoke 1, stop plate 1, washer 2, crank 2, rod 2 | [waist.loon](frame/waist.loon) |
| Chest | 28 pieces and the plug's holder | [chest.loon](frame/chest.loon), [table](SIZE.md#chest-the-metal) |
| Arms | see the arm's own list | [arm/PARTS.md](arm/PARTS.md) |

## Bearings and joints, bought

| What | Where | Pieces | Price |
|---|---|---:|---|
| Ball bearing 61816-2RS, 80 x 100 x 10, at least 13.3 kN static | hips 6, waist turn 1 | 7 | [£118 without tax](https://uk.rs-online.com/web/p/ball-bearings/2076988), search result. Its static load isn't checked |
| Plain ball bearing GE 6, 6 x 14 x 6, maintenance-free | ankle rods, above | 4 | open |
| Plain ball bearing GE 6 FW, 6 x 16 x 9. **Check the data sheet before ordering:** ball 13, tilt 21, and 22 when a rod is fully twisted | ankle rods, below | 4 | open |
| Flanged sleeve 14/16, 17 long | ankle cross | 4 | open |
| Flanged sleeve 12/14, 15 and 12 long | ankle blocks | 2 + 2 | open |
| Sleeve 10 x 12 x 10 | waist cross | 4 | open |
| Rod end M6, outside thread | waist rods | 4 | open |
| Hardened pins 4 m6, 14 and 30 long | chest beam | 4 + 2 | open |

## Covers, printed

| Where | Plastic, both sides | From |
|---|---:|---|
| Chest, waist, pelvis, hips | about 1.4 kg PETG or ASA | [SIZE.md](SIZE.md#covers-of-chest-waist-pelvis-and-hips) |
| Legs and feet | in the leg covers' own list, not merged yet | `full/leg/` |
| Arms | about 0.9 kg ASA | [arm/PARTS.md](arm/PARTS.md#covers) |
| Soles, fan holders | 0.33 kg TPU | [foot.loon](frame/foot.loon), [thigh.loon](frame/thigh.loon) |
| Waist sleeve | stretch fabric, open | |

## Electrics

| What | Pieces | State |
|---|---:|---|
| Battery, 12 in series, 1.73 kWh, 140 x 124 x 227 | 1 | pack open, not picked |
| Charger, 50.4 V, outside the robot | 1 | open |
| Power board, [nerv pro](../electronics/nerv-pro/) | 1 | own board |
| Charging plug XT60E-F and its mate | 1 | open |
| Thigh fan, Orion OD6025-48HBIP68 | 2 | [$26](https://us.rs-online.com/product/orion-fans/od6025-48hbip68/71732509/) |
| Fans' plug, Molex DuraClik 502351-0200 with contacts | 1 | open |
| Brake resistors on the chest frame, two per side as drawn | 4 | open, nerv pro's notes speak of one per channel |
| Wires and motor plugs | | open, all ways are on paper only, the wire at the knee has to be a robot wire, see [SIZE.md](SIZE.md#wires-through-the-knee) |
| Head with computer, cameras and its own battery | 1 | [head/](head/README.md) |
| Hands | 2 | [hand/BOM.md](hand/BOM.md) |

## Still to choose

Battery pack, charger, bearings with their stated load, wires, fabric, gel and heat paste, and a count of all screws by size.
