#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Plants each bug of trials/synod_node in turn and expects the exploration to find it under its rule.
# The bugs are the names behind `ultrastate_mutant` in the program's sources; name some to run only
# those. Every bug is a build of its own, in a target folder of its own.

set -o errexit
set -o nounset
set -o pipefail

planted_names() {
    grep -rhoE 'ultrastate_mutant = "[a-z_]+"' "$1/src" | cut -d'"' -f2 | sort -u
}

planted_main() {
    local root trial name output missed=0
    root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    trial="$root/trials/synod_node"
    if [ "$#" -eq 0 ]; then
        # shellcheck disable=SC2046
        set -- $(planted_names "$trial")
    fi
    for name in "$@"; do
        output=$(RUSTFLAGS="--cfg longshore_explore --cfg ultrastate_explore --cfg ultrastate_mutant=\"$name\"" \
            cargo test --release --locked --manifest-path "$trial/Cargo.toml" \
            --target-dir "$root/target/trial-planted" --test synod_node_tests \
            -- --nocapture the_planted_bug_breaks_its_rule 2>&1) || true
        if ! grep "^found: $name " <<<"$output"; then
            echo "MISSED: $name"
            grep -vE '^ +(Compiling|Finished|Running)|^explore: ' <<<"$output" | cut -c1-400 | tail -30
            missed=$((missed + 1))
        elif [ "${VERBOSE:-}" ]; then
            sed -n '/ broken; replay/,/^found: /p' <<<"$output" | cut -c1-400
        fi
    done
    [ "$missed" -eq 0 ]
}

planted_main "$@"
