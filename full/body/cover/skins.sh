# writes skin/*.loon again from the approved shape. Run from the repo root, about a minute
set -e
cargo build --release --manifest-path full/look/Cargo.toml --bin torso_rings
# piece, mm under the skin, points per ring, file
printf '%s\n' "chest 0 160 chest_out" "chest 1.8 160 chest_in" "chest 1.3 120 chest_t13" "chest 1.6 120 chest_t16" "chest 2 120 chest_t20" "chest 3.4 120 chest_t34" "waist 0.8 120 waist_out" "waist 1.8 120 waist_in" "pelvis 0 144 pelvis_out" "pelvis 1.8 144 pelvis_in" "pelvis 1.6 96 pelvis_t16" "hip 0 160 hip_out" "hip 1.8 160 hip_in" "hip 1.3 96 hip_t13" "hip 1.6 96 hip_t16" "hip 2 96 hip_t20" "hip 3.4 96 hip_t34" "ball 0 0 ball" "blunt 0.8 300 blunt" "waist 2.5 120 waist_t25" "groin 0 0 groin" "collar 2.8 120 collar_out" "collar 5.3 120 collar_in" |
  xargs -P 6 -L 1 bash -c 'n=${3^^}; full/look/target/release/torso_rings "$0" "$1" "$2" "full/body/cover/skin/$3.loon" "${n//_/-}"'
