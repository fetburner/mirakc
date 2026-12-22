#!/bin/sh
# Stands in for a tuner: writes a TS null packet every 100 ms until the pipe is closed.
#
# Recording measurements need a paced stream with identifiable packets, which is the job of
# issue #23.
set -eu

padding=$(printf '%0184d' 0)
while printf 'G\037\377\020%s' "$padding"; do
  sleep 0.1
done
