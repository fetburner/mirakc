#!/bin/sh
# Stands in for `mirakc-arib scan-services`, `sync-clocks` and `collect-eits`.
#
#   fake-arib.sh <fixture-root> <subcommand> --sids=<sid>...
#
# `collect-eits` serves the updated EIT sections while <fixture-root>/use-updated-eit exists.
# The TS stream on STDIN is not read.
set -eu

root=$1
subcommand=$2
shift 2

print_array() {
  dir=$1
  shift
  sep='['
  for arg in "$@"; do
    printf '%s' "$sep"
    cat "$root/$dir/${arg#--sids=}.json"
    sep=','
  done
  printf ']\n'
}

case $subcommand in
  scan-services)
    print_array services "$@"
    ;;
  sync-clocks)
    print_array clocks "$@"
    ;;
  collect-eits)
    dir=eit
    if [ -e "$root/use-updated-eit" ]; then
      dir=eit-updated
    fi
    for arg in "$@"; do
      cat "$root/$dir/${arg#--sids=}.jsonl"
    done
    ;;
  *)
    echo "unknown subcommand: $subcommand" >&2
    exit 1
    ;;
esac
