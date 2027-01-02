#!/bin/sh
# Usage: matrix.sh <mirakc> <importer> <out directory> <rounds> <config>...
set -u
here=$(dirname "$(readlink -f "$0")")
mirakc=$1 importer=$2 out=$3 rounds=$4
shift 4
mkdir -p "$out"
for round in $(seq "$rounds"); do
    for config in "$@"; do
        python3 "$here/load.py" "$mirakc" "$importer" "$config" --seed "$round" \
            > "$out/$config-$round.json" 2> "$out/$config-$round.err"
        echo "$(date -u +%T) $config round $round exit $?"
    done
done
