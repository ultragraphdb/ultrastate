#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Builds tlapm, the checker of the proofs, from source at the commit scripts/proof-gate.py pins,
# and installs it with its provers.
#
#   scripts/install-tlapm.sh [PREFIX]      PREFIX is ~/.local/opt/tlapm without it
#
# Needs git, make and opam with a switch of OCaml 5. The build downloads the provers for this
# machine. The steps are those of tlapm's own release workflow. Only the proof gate needs tlapm.

set -o errexit
set -o nounset
set -o pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

PREFIX=${1:-${HOME}/.local/opt/tlapm}
REV=$(scripts/proof-gate.py --print-rev)

if [[ -e ${PREFIX} ]]; then
    echo "install-tlapm: ${PREFIX} exists; remove it first" >&2
    exit 1
fi
command -v opam >/dev/null || { echo "install-tlapm: opam is not installed" >&2; exit 1; }

SOURCE=$(mktemp -d)
trap 'rm -rf "${SOURCE}"' EXIT

git -C "${SOURCE}" init --quiet
git -C "${SOURCE}" fetch --quiet --depth 1 https://github.com/tlaplus/tlapm.git "${REV}"
git -C "${SOURCE}" checkout --quiet FETCH_HEAD

# setup-ocaml makes a switch local to its folder, which opam finds only from there.
eval "$(opam env --set-switch)"
make -C "${SOURCE}" opam-deps
make -C "${SOURCE}" opam-deps-opt

# The build fails now and then (https://github.com/tlaplus/tlapm/issues/88).
built=
for _ in 1 2 3 4 5; do
    if make -C "${SOURCE}"; then
        built=yes
        break
    fi
    make -C "${SOURCE}" clean
done
[[ -n ${built} ]] || { echo "install-tlapm: the build failed five times" >&2; exit 1; }

(cd "${SOURCE}" && dune install --relocatable --prefix "${PREFIX}")
echo "install-tlapm: tlapm $("${PREFIX}/bin/tlapm" --version) in ${PREFIX}"
