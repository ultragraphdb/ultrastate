#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Compare every receipt and proof record of the repository with the files in the checkout.
#
#   scripts/check-receipts.sh [--adopt FOLDER] [--targets stale|all|proofs] [--root DIR]
#
# `conformance/receipts.tsv` lists the receipts of the generated crates, the files of the further
# models explored and the receipt of the conformance gate's scheduled models. The records of the
# proofs, `proof/proof.receipt.md`, are found in the examples. The binary `ultrastate_receipts`
# reads files, hashes them and compares text. It runs no check and reads no git history. The
# binary is `ULTRASTATE_RECEIPTS` when set, else the workspace's debug build, which this builds.
#
# For each receipt it prints whether it is current, edited, stale or missing, what differs and the
# make target that writes it again. Below the receipt of a crate it prints whether the proof of the
# example covers the crate; where it does, the crate's constants and the proof's assumptions, which
# the reader compares. It exits 1 when
#
# - a receipt or a record was edited: its last line does not hold the hash of its text;
# - a receipt that the list marks `fails`, that of a committed crate, is stale or missing;
# - the record of a proof is stale;
# - the list leaves out a receipt or a committed crate, or marks one wrongly.
#
# Any other receipt that is stale or missing, and a proof without a record, is only reported.
#
# `--targets` prints one line of JSON instead, a list of {"name", "target", "file"} for the matrix of
# a workflow, and exits 0 if it could compare:
#
# - `stale`: the writing target of each receipt that is not current;
# - `all`: every receipt, by its verifying target where it is current and has one, else by its
#   writing target; the gate's always by `conformance-all`, which checks every model and writes it;
# - `proofs`: each proof record that is edited or stale.
#
# `--adopt` first copies receipts and records from FOLDER, which holds them at their paths in the
# checkout, over those of the checkout: each one that is current where the checkout's is not, and a
# receipt of the scheduled models also when it has fewer stale rows. FOLDER need not exist.
#
# `--root` compares the records of another repository, with its own list and refused lists;
# UltraState's by default. FOLDER and DIR start at the current folder.
#
# Exits with the binary's status, 2 on a command line it does not take.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
USAGE="usage: $0 [--adopt FOLDER] [--targets stale|all|proofs] [--root DIR]"

refuse() {
    echo "$USAGE" >&2
    echo "check-receipts: $1" >&2
    exit 2
}

adopt=""
targets=""
root=$ROOT
while [ $# -gt 0 ]; do
    option=$1
    value=""
    case "$option" in
        --adopt=* | --targets=* | --root=*)
            value=${option#*=}
            option=${option%%=*}
            ;;
        --adopt | --targets | --root)
            [ $# -ge 2 ] || refuse "$option needs a value"
            value=$2
            shift
            ;;
        -h | --help)
            sed -n '7,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *) refuse "unknown argument \`$option\`" ;;
    esac
    case "$option" in
        --adopt) adopt=$value ;;
        --root) root=$value ;;
        --targets)
            case "$value" in
                stale | all | proofs) targets=$value ;;
                *) refuse "--targets takes stale, all or proofs, not \`$value\`" ;;
            esac
            ;;
    esac
    shift
done

# The binary: the one ULTRASTATE_RECEIPTS names, else the workspace's debug build.
if [ -n "${ULTRASTATE_RECEIPTS:-}" ]; then
    binary=$ULTRASTATE_RECEIPTS
else
    cargo build --quiet --manifest-path "$ROOT/Cargo.toml" -p ultrastate_receipts
    target=${CARGO_TARGET_DIR:-$ROOT/target}
    case "$target" in
        /*) ;;
        *) target=$PWD/$target ;;
    esac
    binary=$target/debug/ultrastate_receipts
fi

if [ -n "$adopt" ]; then
    "$binary" adopt "$adopt" --root "$root"
fi
if [ -n "$targets" ]; then
    exec "$binary" stale --targets "$targets" --root "$root"
fi
exec "$binary" check --root "$root"
