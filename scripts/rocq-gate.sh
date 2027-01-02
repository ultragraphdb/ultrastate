#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Prove specifications in Rocq and verify generated Rust cores and clusters, recording
# rocq/rocq.receipt.md, rocq/core.receipt.md, and rocq/cluster.receipt.md of each.
#
#   scripts/rocq-gate.sh [--self-test] [--core | --covering | --states | --cluster] [--root DIR] [FOLDER]... [--only NAME...]
#
# A FOLDER holds a proof in its folder `rocq/` (or a `fixture.txt` for `--covering` and `--states`).
# Without one the gate takes each proof whose record is edited or stale (and then any stale core
# or cluster not already verified with its spec), and does nothing where every record is current.
# A proof, core, or cluster without a record is only checked when it is named.
#
# For a proof that is the translation of a TLA+ specification, it first fails unless `rocq/out/` is
# what `rocq_gen` generates, and computes the cases of the comparison into the build folder,
# `target/rocq/<folder>/cases/`. Then `ultrastate_receipts gate` runs Rocq for what the record does
# not know: the comparison, each lemma and the theorem. When a proved specification also holds
# `rocq/core.txt` (and `--only` is not set), or when `--core`, `--covering`, `--states`, or
# `--cluster` is passed, it generates files with `rust_gen --lemmas-only
# --files=target/rocq/<folder>/core` (at most once per folder per run) and invokes the matching
# `ultrastate_receipts gate` subcommand.
#
# `--self-test` shows that the gate refuses the errors planted in conformance/fixtures/{rocq,core,cluster}.
# With a mode flag it runs only that mode's self-test; without one it runs all five self-tests.
# `--only` checks the claims named alone: lemmas, `theorem`, `executable` or `comparison`.
# `--root` takes the proofs, `rocq-version`, `rocq-axioms.txt` and the lists from another repository,
# and the shared library from this one. FOLDER and DIR start at the current folder.
#
# Needs Rocq at the version of `rocq-version` in the PATH. The binaries are `ULTRASTATE_RECEIPTS`,
# `ULTRASTATE_ROCQ_GEN`, and `ULTRASTATE_RUST_GEN` when set, else the workspace's release build,
# which this builds.
#
# Exits 0 when all is proved, 1 when something is not, 2 when it could not run.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
USAGE="usage: $0 [--self-test] [--core | --covering | --states | --cluster] [--root DIR] [FOLDER]... [--only NAME...]"

refuse() {
    echo "$USAGE" >&2
    echo "rocq-gate: $1" >&2
    exit 2
}

self_test=""
mode=""
root=$ROOT
folders=()
only=()
while [ $# -gt 0 ]; do
    case "$1" in
        --self-test) self_test=yes ;;
        --core | --covering | --states | --cluster)
            [ -z "$mode" ] || refuse "$mode and $1 cannot be combined"
            mode=$1
            ;;
        --root)
            [ $# -ge 2 ] || refuse "--root needs a value"
            root=$2
            shift
            ;;
        --only)
            [ $# -ge 2 ] || refuse "--only needs a name"
            only=("$@")
            break
            ;;
        -h | --help)
            sed -n '7,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        -*) refuse "unknown argument \`$1\`" ;;
        *) folders+=("$1") ;;
    esac
    shift
done
[ -z "$mode" ] || [ ${#only[@]} -eq 0 ] || refuse "$mode does not take --only"
[ ${#only[@]} -eq 0 ] || [ ${#folders[@]} -gt 0 ] || refuse "--only goes with a folder"
if { [ "$mode" = "--covering" ] || [ "$mode" = "--states" ]; } && [ -z "$self_test" ] && [ ${#folders[@]} -eq 0 ]; then
    refuse "$mode needs a folder"
fi
[ -d "$root" ] || refuse "$root is no folder"
root=$(cd "$root" && pwd -P)

# The binaries: those the environment names, else the workspace's release build.
receipts=${ULTRASTATE_RECEIPTS:-}
generator=${ULTRASTATE_ROCQ_GEN:-}
rust_gen=${ULTRASTATE_RUST_GEN:-}
if [ -z "$receipts" ] || [ -z "$generator" ] || [ -z "$rust_gen" ]; then
    cargo build --quiet --release --manifest-path "$ROOT/Cargo.toml" \
        -p ultrastate_receipts -p ultrastate_rocq -p ultrastate_rust || exit 2
    target=${CARGO_TARGET_DIR:-$ROOT/target}
    case "$target" in
        /*) ;;
        *) target=$PWD/$target ;;
    esac
    receipts=${receipts:-$target/release/ultrastate_receipts}
    generator=${generator:-$target/release/rocq_gen}
    rust_gen=${rust_gen:-$target/release/rust_gen}
fi
at_root=(--root "$root" --library "$ROOT/rocq/lib")

contains_folder() {
    local target=$1
    shift
    local item
    for item in "$@"; do
        [ "$item" = "$target" ] && return 0
    done
    return 1
}

has_cluster() {
    grep -Eq '^[[:space:]]*cluster[[:space:]]+[^[:space:]#]' "$1/rocq/core.txt"
}

generated_files=()
generate_files() {
    local folder=$1
    local core_dir=$2
    if contains_folder "$folder" ${generated_files[@]+"${generated_files[@]}"}; then
        return 0
    fi
    rm -rf "$core_dir/lemmas" "$core_dir/covering" "$core_dir/states"
    mkdir -p "$core_dir"
    "$rust_gen" --lemmas-only --files="$core_dir" --root "$root" --library "$ROOT/rocq/lib" "$folder/rocq" || exit 2
    generated_files+=("$folder")
}

run_core() {
    local folder=$1
    [ -f "$folder/rocq/core.txt" ] || refuse "$folder holds no rocq/core.txt"
    folder=$(cd "$folder" && pwd -P)
    local rel=${folder#"$root"/}
    local core_dir="$root/target/rocq/$rel/core"
    local core_status_out
    core_status_out=$("$receipts" status "$folder/rocq/core.receipt.md" "${at_root[@]}") || exit 2
    local core_status=${core_status_out%%$'\n'*}
    local proof_status_out
    proof_status_out=$("$receipts" status "$folder/rocq/rocq.receipt.md" "${at_root[@]}") || exit 2
    local proof_status=${proof_status_out%%$'\n'*}
    if [ "$core_status" != "current" ] && [ "$proof_status" = "current" ]; then
        generate_files "$folder" "$core_dir"
    fi
    local code=0
    "$receipts" gate --core "${at_root[@]}" "$folder" --files "$core_dir" || code=$?
    [ "$code" -le 1 ] || exit "$code"
    return "$code"
}

run_cluster() {
    local folder=$1
    [ -f "$folder/rocq/core.txt" ] || refuse "$folder holds no rocq/core.txt"
    has_cluster "$folder" || refuse "$folder/rocq/core.txt declares no cluster"
    folder=$(cd "$folder" && pwd -P)
    local rel=${folder#"$root"/}
    local core_dir="$root/target/rocq/$rel/core"
    local cluster_status_out
    cluster_status_out=$("$receipts" status "$folder/rocq/cluster.receipt.md" "${at_root[@]}") || exit 2
    local cluster_status=${cluster_status_out%%$'\n'*}
    local core_status_out
    core_status_out=$("$receipts" status "$folder/rocq/core.receipt.md" "${at_root[@]}") || exit 2
    local core_status=${core_status_out%%$'\n'*}
    if [ "$cluster_status" != "current" ] && [ "$core_status" = "current" ]; then
        generate_files "$folder" "$core_dir"
    fi
    local code=0
    "$receipts" gate --cluster "${at_root[@]}" "$folder" --files "$core_dir" || code=$?
    [ "$code" -le 1 ] || exit "$code"
    return "$code"
}

run_unrecorded_mode() {
    local flag=$1
    local folder=$2
    [ -d "$folder" ] || refuse "$folder is no folder"
    folder=$(cd "$folder" && pwd -P)
    local code=0
    if [ -f "$folder/fixture.txt" ]; then
        "$receipts" gate "$flag" "${at_root[@]}" "$folder" --files "$folder" || code=$?
    else
        [ -f "$folder/rocq/core.txt" ] || refuse "$folder holds no rocq/core.txt"
        local rel=${folder#"$root"/}
        local core_dir="$root/target/rocq/$rel/core"
        generate_files "$folder" "$core_dir"
        "$receipts" gate "$flag" "${at_root[@]}" "$folder" --files "$core_dir" || code=$?
    fi
    [ "$code" -le 1 ] || exit "$code"
    return "$code"
}

if [ -n "$self_test" ]; then
    if [ -n "$mode" ]; then
        "$receipts" gate "$mode" --self-test --root "$ROOT"
    else
        "$receipts" gate --self-test --root "$ROOT"
        "$receipts" gate --core --self-test --root "$ROOT"
        "$receipts" gate --covering --self-test --root "$ROOT"
        "$receipts" gate --states --self-test --root "$ROOT"
        "$receipts" gate --cluster --self-test --root "$ROOT"
    fi
fi

status=0
if [ "$mode" = "--covering" ] || [ "$mode" = "--states" ]; then
    for folder in ${folders[@]+"${folders[@]}"}; do
        mode_code=0
        run_unrecorded_mode "$mode" "$folder" || mode_code=$?
        [ "$mode_code" -eq 0 ] || status=1
    done
    exit "$status"
fi

if [ "$mode" = "--core" ]; then
    if [ ${#folders[@]} -eq 0 ]; then
        stale_cores=$("$receipts" stale --targets cores "${at_root[@]}") || exit 2
        while IFS= read -r folder; do
            [ -n "$folder" ] && folders+=("$root/$folder")
        done < <(tr '}' '\n' <<<"$stale_cores" | sed -n 's|.*"file": "\(.*\)/rocq/core\.receipt\.md".*|\1|p')
        if [ ${#folders[@]} -eq 0 ]; then
            echo "rocq-gate: every core record is current"
            exit 0
        fi
    fi
    for folder in "${folders[@]}"; do
        core_code=0
        run_core "$folder" || core_code=$?
        [ "$core_code" -eq 0 ] || status=1
    done
    exit "$status"
fi

if [ "$mode" = "--cluster" ]; then
    if [ ${#folders[@]} -eq 0 ]; then
        stale_clusters=$("$receipts" stale --targets clusters "${at_root[@]}") || exit 2
        while IFS= read -r folder; do
            [ -n "$folder" ] && folders+=("$root/$folder")
        done < <(tr '}' '\n' <<<"$stale_clusters" | sed -n 's|.*"file": "\(.*\)/rocq/cluster\.receipt\.md".*|\1|p')
        if [ ${#folders[@]} -eq 0 ]; then
            echo "rocq-gate: every cluster record is current"
            exit 0
        fi
    fi
    for folder in "${folders[@]}"; do
        cluster_code=0
        run_cluster "$folder" || cluster_code=$?
        [ "$cluster_code" -eq 0 ] || status=1
    done
    exit "$status"
fi

stale_core_folders=()
stale_cluster_folders=()
if [ ${#folders[@]} -eq 0 ]; then
    stale=$("$receipts" stale --targets rocq "${at_root[@]}") || exit 2
    while IFS= read -r folder; do
        [ -n "$folder" ] && folders+=("$root/$folder")
    done < <(tr '}' '\n' <<<"$stale" | sed -n 's|.*"file": "\(.*\)/rocq/rocq\.receipt\.md".*|\1|p')
    stale_cores=$("$receipts" stale --targets cores "${at_root[@]}") || exit 2
    while IFS= read -r folder; do
        [ -n "$folder" ] && stale_core_folders+=("$root/$folder")
    done < <(tr '}' '\n' <<<"$stale_cores" | sed -n 's|.*"file": "\(.*\)/rocq/core\.receipt\.md".*|\1|p')
    stale_clusters=$("$receipts" stale --targets clusters "${at_root[@]}") || exit 2
    while IFS= read -r folder; do
        [ -n "$folder" ] && stale_cluster_folders+=("$root/$folder")
    done < <(tr '}' '\n' <<<"$stale_clusters" | sed -n 's|.*"file": "\(.*\)/rocq/cluster\.receipt\.md".*|\1|p')
    if [ ${#folders[@]} -eq 0 ] && [ ${#stale_core_folders[@]} -eq 0 ] && [ ${#stale_cluster_folders[@]} -eq 0 ]; then
        echo "rocq-gate: every record is current"
        exit 0
    fi
fi

handled_cores=()
handled_clusters=()
for folder in ${folders[@]+"${folders[@]}"}; do
    [ -f "$folder/rocq/proof.txt" ] || refuse "$folder holds no rocq/proof.txt"
    folder=$(cd "$folder" && pwd -P)
    cases=()
    if ! grep -Eq '^[[:space:]]*source[[:space:]]+rocq([[:space:]#]|$)' "$folder/rocq/proof.txt"; then
        if ! "$generator" --check "$folder/rocq"; then
            echo "rocq-gate: generate $folder/rocq/out again: rocq_gen $folder/rocq" >&2
            status=1
            continue
        fi
        cases=(--cases "$root/target/rocq/${folder#"$root"/}/cases")
        mkdir -p "${cases[1]}"
        # What the cases are computed from is noted first: a change after this makes them old.
        "$receipts" names rocq "$folder" "${at_root[@]}" >"${cases[1]}/sources.txt" || exit 2
        "$generator" --cases "${cases[1]}" "$folder/rocq" || exit 2
    fi
    code=0
    "$receipts" gate "${at_root[@]}" "$folder" ${cases[@]+"${cases[@]}"} ${only[@]+"${only[@]}"} || code=$?
    [ "$code" -le 1 ] || exit "$code"
    if [ "$code" -ne 0 ]; then
        status=1
        if [ -f "$folder/rocq/core.txt" ]; then
            handled_cores+=("$folder")
            has_cluster "$folder" && handled_clusters+=("$folder")
        fi
    elif [ ${#only[@]} -eq 0 ] && [ -f "$folder/rocq/core.txt" ]; then
        core_code=0
        run_core "$folder" || core_code=$?
        [ "$core_code" -eq 0 ] || status=1
        handled_cores+=("$folder")
        if has_cluster "$folder"; then
            if [ "$core_code" -eq 0 ]; then
                cluster_code=0
                run_cluster "$folder" || cluster_code=$?
                [ "$cluster_code" -eq 0 ] || status=1
            fi
            handled_clusters+=("$folder")
        fi
    fi
done

for folder in ${stale_core_folders[@]+"${stale_core_folders[@]}"}; do
    folder=$(cd "$folder" && pwd -P)
    if ! contains_folder "$folder" ${handled_cores[@]+"${handled_cores[@]}"}; then
        core_code=0
        run_core "$folder" || core_code=$?
        [ "$core_code" -eq 0 ] || status=1
        if has_cluster "$folder"; then
            if [ "$core_code" -eq 0 ]; then
                cluster_code=0
                run_cluster "$folder" || cluster_code=$?
                [ "$cluster_code" -eq 0 ] || status=1
            fi
            handled_clusters+=("$folder")
        fi
    fi
done

for folder in ${stale_cluster_folders[@]+"${stale_cluster_folders[@]}"}; do
    folder=$(cd "$folder" && pwd -P)
    if ! contains_folder "$folder" ${handled_clusters[@]+"${handled_clusters[@]}"}; then
        cluster_code=0
        run_cluster "$folder" || cluster_code=$?
        [ "$cluster_code" -eq 0 ] || status=1
    fi
done
exit "$status"
