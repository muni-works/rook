# writes skin/*.loon again from the approved shape. Run from the repo root, takes about two minutes
set -e
cargo build --release --manifest-path full/look/Cargo.toml --bin leg_rings --bin foot_rings
mkdir -p full/leg/cover/skin
B=${CARGO_TARGET_DIR:-full/look/target}/release/leg_rings F=${CARGO_TARGET_DIR:-full/look/target}/release/foot_rings
# piece, mm under the skin, file, name. Twenty-one files, six at a time
{ for p in thigh:THIGH shin:SHIN; do n=${p%:*} N=${p#*:}
    printf '%s\n' "$n 0 out $N-OUT" "$n 0.2 020 $N-020" "$n 0.38 038 $N-038" "$n 0.6 060 $N-060" "$n 0.88 088 $N-088" "$n 1.2 120 $N-120" "$n 2.1 210 $N-210" "$n 1.8 in $N-IN" "$n 1.6 t16 $N-T16"
  done; echo "thigh 1.25 125 THIGH-125"; echo "shin 3.9 t39 SHIN-T39"; echo "shin 5.3 t53 SHIN-T53"; } | xargs -P 6 -L 1 bash -c "$B"' skin "$0" "$1" 120 "full/leg/cover/skin/$0_$2.loon" "$3"'
$B cuts full/leg/cover/skin/cuts.loon
node full/leg/cover/tongues.ts
for k in out in open sleeve; do $F $k full/leg/cover/skin/foot_$k.loon; done
