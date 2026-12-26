# jlc-order

Parts list and placement list for JLCPCB. Both boards' `order.sh` run it. It orders and uploads nothing.

```
node shared/jlc-order/order.ts NAME NAME.parts.json NAME.kicad_pcb pos.csv OUT
```

**KiCad's angles don't fit JLC.** JLC counts a part's turn from its own drawing of it, and looks at the bottom from below. With KiCad's own list many chips, and most parts on the bottom, would show up turned wrong.

So for each part number the tool lays JLC's drawing over our pads, pad by pad, and takes the turn and middle that fit. Then it reads the finished file back: every pad of ours needs its JLC pad on it.

- `drawings.json`: the pads of JLC's drawings, from its public library. `node shared/jlc-order/fetch.ts BOARD.parts.json` adds new part numbers.
- `names.json`, by hand:
  - `pads`: where JLC numbers the pads differently
  - `like`: no drawing, so taken like another part in the same package
  - `either`: no drawing and no stand-in, fits either way round
  - `stripe`: diodes whose cathode JLC doesn't name, looked at by hand
- **Diodes:** our pad 1 is the cathode. If JLC's drawing says another pad, the tool stops. SS510C is such a case, by number it would sit backwards.
- `hand` in a board's parts file: fitted by hand, so in neither list.

**What it doesn't check:** whether JLC's drawing is right, and which point JLC takes as the middle of a part. So look at the preview after the upload, first at the parts the tool names.
