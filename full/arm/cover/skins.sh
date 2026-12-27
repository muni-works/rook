# writes skin/*.loon again from the approved shape. Run from the repo root
set -e
cargo build --release --manifest-path full/look/Cargo.toml --bin arm_rings
# piece, mm under the skin, file
printf '%s\n' "low 0 low_out" "low 1.8 low_in" "low 1.6 low_t16" "lip 3.2 low_lip" \
  "elbow 0 elbow_out" "elbow 1.8 elbow_in" "elbow 1.2 elbow_t12" "elbow 1.6 elbow_t16" "elbow 2.2 elbow_t22" "elbow 3.6 elbow_t36" "elbow 3.75 elbow_t375" "elbow 4.95 elbow_t495" |
  xargs -P 6 -L 1 bash -c 'n=${2^^}; full/look/target/release/arm_rings "$0" "$1" 96 "full/arm/cover/skin/$2.loon" "${n/_/-}"'
node full/arm/cover/tongues.ts
