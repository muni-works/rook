# writes skin/*.loon again from the approved shape. Run from the repo root, takes about two minutes
set -e
cargo build --release --manifest-path full/look/Cargo.toml --bin arm_rings --bin shoulder_rings
# piece, mm under the skin, file
printf '%s\n' "low 0 low_out" "low 1.8 low_in" "low 1.6 low_t16" "lip 3.2 low_lip" \
  "elbow 0 elbow_out" "elbow 1.8 elbow_in" "elbow 1.2 elbow_t12" "elbow 1.6 elbow_t16" "elbow 2.2 elbow_t22" "elbow 3.6 elbow_t36" "elbow 3.75 elbow_t375" "elbow 4.95 elbow_t495" \
  "wrist 0 wrist_out" "wrist 0.2 wrist_020" "wrist 0.38 wrist_038" "wrist 0.6 wrist_060" "wrist 0.88 wrist_088" "wrist 1.2 wrist_120" "wrist 1.25 wrist_125" "wrist 2.1 wrist_210" "wrist 5 wrist_500" "wrist 1.8 wrist_in" "wrist 1.6 wrist_t16" |
  xargs -P 6 -L 1 bash -c 'n=${2^^}; full/look/target/release/arm_rings "$0" "$1" 96 "full/arm/cover/skin/$2.loon" "${n/_/-}"'
# the shoulder: strip, half, mm under the skin, file
{ for i in "0 out" "1.8 in"; do set -- $i; echo "top 0 $1 top_$2"; for s in mid over under; do echo "$s 1 $1 front_${s}_$2"; echo "$s -1 $1 rear_${s}_$2"; done; done; } |
  xargs -P 2 -L 1 bash -c 'n=${3^^}; full/look/target/release/shoulder_rings "$0" "$1" "$2" "full/arm/cover/skin/$3.loon" "${n//_/-}"'
node full/arm/cover/tongues.ts
node full/arm/cover/cuts.ts
