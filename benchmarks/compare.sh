#!/bin/sh
# Alternates two builds of the extension on one engine and file, and prints
# the median of the per-run medians for each, plus the output hash of each.
# usage: benchmarks/compare.sh <before.so> <after.so> <engine> <file> [runs] [rounds]
set -eu
before=$1 after=$2 engine=$3 file=$4 runs=${5:-9} rounds=${6:-5}
dir=$(dirname "$0")
jit="-d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=64M"
tmp=$(mktemp -d)
i=0
while [ "$i" -lt "$rounds" ]; do
    php $jit -d extension="$before" "$dir/bench.php" "$engine" "$file" "$runs" >> "$tmp/before"
    php $jit -d extension="$after" "$dir/bench.php" "$engine" "$file" "$runs" >> "$tmp/after"
    i=$((i + 1))
done
for side in before after; do
    printf '%s: %s ms, output %s\n' "$side" \
        "$(cut -d' ' -f1 "$tmp/$side" | sort -g | sed -n "$(( (rounds + 1) / 2 ))p")" \
        "$(cut -d' ' -f2 "$tmp/$side" | sort -u | tr '\n' ' ')"
done
rm -r "$tmp"
