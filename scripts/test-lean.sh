#!/bin/sh
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Builds ultrastate_graph's Lean library and its tests, whose checks run
# as they are built, and prints how long it took. Lake fetches the Lean
# toolchain the package pins (crates/ultrastate_graph/lean/lean-toolchain)
# through elan.
#
#   scripts/test-lean.sh
set -eu
cd "$(dirname "$0")/../crates/ultrastate_graph/lean"

if ! command -v lake >/dev/null 2>&1; then
    echo "test-lean: lake is not installed; install elan: https://github.com/leanprover/elan" >&2
    exit 1
fi
start=$(date +%s)
lake build
echo "test-lean: built and tested in $(( $(date +%s) - start )) s"
