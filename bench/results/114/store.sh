#!/bin/sh
# Alternates the test binaries of bench.patch for 7 rounds.
#
#     store.sh <dir with test-base, test-feature, test-poc and schedules.json> > store.jsonl
#
# test-base is built from the base commit with bench.patch, test-feature also has the `cache`
# feature of rusqlite, and test-poc is built from the PoC branch with bench.patch.
dir=$1
for round in 1 2 3 4 5 6 7; do
  for config in base:test-base:16 feature:test-feature:16 poc-8:test-poc:8 poc-16:test-poc:16 \
      poc-32:test-poc:32; do
    name=${config%%:*}; rest=${config#*:}; bin=${rest%%:*}; cap=${rest#*:}
    for test in bench_epg_save bench_timeshift_save; do
      MIRAKC_SQLITE_STMT_CACHE=$cap SCHEDULES_JSON=$dir/schedules.json \
        "$dir/$bin" $test --ignored --nocapture --test-threads=1 2>/dev/null |
        grep -o '{"scenario".*}' | sed "s/^{/{\"config\": \"$name\", \"round\": $round, /"
    done
  done
done
