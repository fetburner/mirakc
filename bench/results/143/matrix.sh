#!/bin/sh
# Usage: matrix.sh <out directory> <memory limit or none> <runs> <configuration>...
# The binaries are $BIN/mirakc-143-{main,d3,d11a}.  The configurations are main, d3, d11a4,
# d11a2 and d11a1, and with the suffix +mmap for MALLOC_MMAP_THRESHOLD_=131072.
set -u
here=$(dirname "$(readlink -f "$0")")
out=$1 limit=$2 runs=$3
shift 3
mkdir -p "$out"
for run in $(seq "$runs"); do
    for config in "$@"; do
        name=${config%+mmap}
        storage=sqlite arch= importer= mmap=
        case $name in
            main) binary=$BIN/mirakc-143-main storage=json ;;
            d3) binary=$BIN/mirakc-143-d3 ;;
            d11a4) binary=$BIN/mirakc-143-d11a arch=d3 importer=$BIN/mirakc-143-d3 ;;
            d11a2) binary=$BIN/mirakc-143-d11a arch=rw importer=$BIN/mirakc-143-d3 ;;
            d11a1) binary=$BIN/mirakc-143-d11a arch=one importer=$BIN/mirakc-143-d3 ;;
        esac
        [ "$config" != "$name" ] && mmap=131072
        memory=
        [ "$limit" != none ] && memory="--memory-limit $limit"
        env ${arch:+MIRAKC_EPG_DB_ARCH=$arch} ${importer:+IMPORTER=$importer} \
            ${mmap:+MALLOC_MMAP_THRESHOLD_=$mmap} SAMPLES="$out/$config-$run.samples.jsonl" \
            python3 "$here/run.py" --binary "$binary" --label "$config" --storage "$storage" \
            --runs 1 --cycles 3 --duration 60 --write-interval 1 $memory \
            --out "$out/$config-$run" > "$out/$config-$run.log" 2>&1
        echo "$(date -u +%T) $config run $run exit $?"
    done
done
