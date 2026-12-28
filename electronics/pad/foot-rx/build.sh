#!/bin/bash
# foot-rx: Loon -> KiCad schematic and board, then all checks (polarity, nets, pads, copper, ERC, DRC, metal, via, thin).
# Follows electronics/nerv-pro/build.sh conventions.
#   VCAD       vcad program
#   KICAD_LIB  folder with symbols/ and footprints/ out of the kicad/kicad:10.0.9 image
#   OUT        where the files go (default: a new temporary folder). Nothing in the repo is changed
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD; pad=$here/..; nerv=$here/../../nerv; nervpro=$here/../../nerv-pro; shared=$here/../../../shared
VCAD=${VCAD:-vcad}; : "${KICAD_LIB:?folder with the KiCad 10.0.9 symbols/ and footprints/}"
OUT=${OUT:-$(mktemp -d)}; mkdir -p "$OUT/fp" "$OUT/sym" "$OUT/sch"
ln -sfn "$KICAD_LIB"/footprints/*.pretty "$nerv/nerv.pretty" "$nervpro/nerv-pro.pretty" "$OUT/fp/"
ln -sfn "$KICAD_LIB"/symbols/*.kicad_sym "$nerv/lib/nerv.kicad_sym" "$pad/lib/pad.kicad_sym" "$OUT/sym/"
export VCAD_KICAD_SYMBOLS=$OUT/sym VCAD_KICAD_FOOTPRINTS=$OUT/fp
for f in foot-rx.vcad foot-rx.kicad_pcb sch/foot-rx.kicad_sch; do
  "$VCAD" export foot-rx.loon "$OUT/$f" --no-cache | tail -n 1
done

echo "== diodes and polarised parts"
node "$shared/polarity-check/polarity.ts" "$OUT/foot-rx.vcad" > "$OUT/polarity.txt" 2>&1 || true
grep -m1 'parts:' "$OUT/polarity.txt"; grep -q ' 0 backwards, 0 on the wrong symbol' "$OUT/polarity.txt"
echo "== every pin has its net on the board"
node "$shared/net-check/nets.ts" "$OUT/foot-rx.vcad" "$OUT/foot-rx.kicad_pcb" --read foot-rx.nets.read.json | tail -n 5
echo "== every pad is the one of its footprint"
node "$shared/pad-check/pads.ts" "$OUT/foot-rx.kicad_pcb" --footprints "$nerv" --footprints "$nervpro" --footprints "$KICAD_LIB/footprints" --loon "$OUT/foot-rx.vcad" > "$OUT/pads.txt" || true
grep "^Findings: 0 wrong" "$OUT/pads.txt"
echo "== KiCad 10.0.9: electrical rules"
cp foot-rx.kicad_pro "$OUT/sch/"
docker run --rm -u "$(id -u)" -e HOME=/tmp -m 4g -v "$OUT/sch:/w" kicad/kicad:10.0.9 \
  kicad-cli sch erc --severity-error --exit-code-violations -o /w/erc.rpt /w/foot-rx.kicad_sch | grep Found
echo "== KiCad 10.0.9: design rules + metal/via/thin checks (drc.sh)"
./drc.sh "$OUT/foot-rx.kicad_pcb" "$OUT/drc"
echo "== hand-laid copper kept and no via on foreign copper"
node "$shared/copper-check/copper.ts" "$OUT/foot-rx.vcad" "$OUT/drc/real/foot-rx.kicad_pcb" | tail -n 6
echo "ok. Files in $OUT"
