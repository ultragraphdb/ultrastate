#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Runs the trial of one Synod node on the simulated disk of ultrastate_sim (trials/synod_node), in
# release.
#
#   scripts/trial.sh              every test and every level
#   scripts/trial.sh level_0      only the tests whose name contains this
#   make trial-synod-node         the first of these
#
# `--cfg longshore_explore` and `--cfg ultrastate_explore` leave out what Longshore's explorer and the
# disk keep for diagnostics only. The builds go to target/trial, which stays between runs. The tests
# run one after another, so that each has every core to itself and its time can be compared.

set -o errexit
set -o nounset
set -o pipefail

trial_main() {
    local root
    root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    RUSTFLAGS="${RUSTFLAGS:-} --cfg longshore_explore --cfg ultrastate_explore" cargo test --release --locked \
        --manifest-path "$root/trials/synod_node/Cargo.toml" --target-dir "$root/target/trial" \
        -- --nocapture --test-threads=1 "$@"
}

trial_main "$@"
