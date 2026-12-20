#!/bin/bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Runs a command and kills it with all its descendants when their resident
# memory together passes CAP_MB (default 4096), or after CAP_S seconds (300).
# Follows the process tree by parent id, so it needs no process group.
cap_mb=${CAP_MB:-4096}; cap_s=${CAP_S:-300}
tree() { local p=$1; echo $p; for c in $(pgrep -P $p); do tree $c; done; }
kill_tree() { for p in $(tree $1); do kill -9 $p 2>/dev/null; done; }
"$@" & pid=$!
# Stopping this script stops the whole tree too, so no worker is left behind.
trap 'kill_tree $pid; exit 143' TERM INT HUP
start=$SECONDS
while kill -0 $pid 2>/dev/null; do
  pids=$(tree $pid | paste -sd, -)
  rss=$(ps -o rss= -p "$pids" 2>/dev/null | awk '{s+=$1} END {print int(s/1024)}')
  if [ "${rss:-0}" -gt "$cap_mb" ]; then echo "capped.sh: ${rss} MB > ${cap_mb} MB, killed" >&2; kill_tree $pid; exit 137; fi
  if [ $((SECONDS-start)) -gt "$cap_s" ]; then echo "capped.sh: over ${cap_s}s, killed" >&2; kill_tree $pid; exit 124; fi
  sleep 0.2
done
wait $pid
