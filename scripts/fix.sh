#
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# bin/sh
set -o errexit
set -o nounset
set -o pipefail


# https://users.rust-lang.org/t/ive-ran-clippy-on-100k-crates/117127
command cargo clippy --workspace --all-targets --fix --allow-dirty -- -Wclippy::all

# What clippy cannot fix is an error, by the two commands of the job "check" in ci.yml.
command cargo clippy --workspace --all-targets --all-features -- -D warnings
command cargo clippy --workspace --all-targets --no-default-features -- -D warnings
