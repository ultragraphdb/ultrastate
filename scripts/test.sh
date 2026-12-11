#!/bin/sh
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0


set -o errexit
set -o nounset
set -o pipefail

cargo test --workspace --quiet
# The counters' tests in an exploration's build, which counts nothing: in
# a target directory of its own, since the cfg rebuilds every crate.
RUSTFLAGS="${RUSTFLAGS:-} --cfg ultrastate_explore" cargo test --quiet \
    -p ultrastate_statechart --test ultrastate_statechart_tests --target-dir target/explore -- types::cover
