#!/bin/bash
# nerv pro: order files out of the board KiCad 10.0.9 has checked and refilled. Never from vcad. Orders nothing.
#   order.sh BUILD_OUT OUT    BUILD_OUT is the folder build.sh wrote (its OUT)
set -euo pipefail
cd "$(dirname "$0")"
build=$(realpath "$1"); in=$build/drc/real; mkdir -p "$2"; out=$(realpath "$2")
# drc.sh writes this only after a clean check, and only for exactly these files
[ "$(cat "$build/nerv-pro.kicad_pcb" nerv-pro.kicad_pro nerv-pro.kicad_dru | sha256sum)" = "$(cat "$in/../checked.sha256" 2>/dev/null)" ] || { echo "FAILED: no clean DRC of this board with these rules in $1"; exit 1; }
mkdir -p "$out/gerbers"; cp "$in/nerv-pro.kicad_pcb" "$out/nerv-pro.kicad_pcb"
docker run --rm -u "$(id -u)" -e HOME=/tmp -v "$out:/w" kicad/kicad:10.0.9 sh -ec '
  cd /w
  kicad-cli pcb export gerbers --subtract-soldermask -l F.Cu,In1.Cu,In2.Cu,In3.Cu,In4.Cu,B.Cu,F.Paste,B.Paste,F.SilkS,B.SilkS,F.Mask,B.Mask,Edge.Cuts -o gerbers/ nerv-pro.kicad_pcb
  kicad-cli pcb export drill --drill-origin absolute --excellon-separate-th -o gerbers/ nerv-pro.kicad_pcb
  kicad-cli pcb export pos --format csv --units mm --side both -o pos.csv nerv-pro.kicad_pcb' > "$out/log.txt" 2>&1 || { tail "$out/log.txt"; exit 1; }
node ../nerv/silk.ts "$out/nerv-pro.kicad_pcb" nerv-pro.silk.json
node ../../shared/jlc-order/order.ts nerv-pro nerv-pro.parts.json "$out/nerv-pro.kicad_pcb" "$out/pos.csv" "$out"
[ "$(ls "$out/gerbers" | wc -l)" = 16 ] || { echo "FAILED: 16 files expected in gerbers/"; exit 1; }
rm -f "$out/nerv-pro_gerbers.zip"; (cd "$out/gerbers" && zip -q -X "$out/nerv-pro_gerbers.zip" ./*)
cp "$in/../checked.sha256" "$out/"
echo "ok: $out"
