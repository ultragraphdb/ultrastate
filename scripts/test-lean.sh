#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Builds ultrastate_graph's Lean library and its tests, whose checks run as
# they are built, with warnings as errors (`lake build --wfail`), so that an
# `example` proved by `sorry` fails the build; then runs the gates below over the
# result and prints how long each part took:
#
#   axioms    every declaration of UltrastateGraph and UltrastateGraphTest
#             depends on no axiom beyond propext, Classical.choice and
#             Quot.sound (`lake exe axioms`); a theorem proved by `sorry` and
#             one proved by `native_decide` (UltrastateGraphFixture, outside
#             `lake build`) must each be refused. An `example` declares
#             nothing the audit sees, so every .lean file outside
#             UltrastateGraphFixture is scanned for the tokens of an
#             unfinished or compiler-trusted proof (`sorry`, `admit`,
#             `sorryAx`, `native_decide`, `+native`, `ofReduceBool`,
#             `ofReduceNat`) outside comments and literals; the fixtures
#             ExampleSorry and ExampleNativeDecide must be named by the scan,
#             and ExampleSorry refused by `lake build --wfail`.
#   examples  each example's proof package (examples/<name>/proof) builds
#             with warnings as errors, and its sources hold no unfinished or
#             compiler-trusted proof.
#   generated every core and machine of `lake exe emit --list` has a
#             committed generated module, lean/generated/<name>.rs, equal to
#             what `lake exe emit <name>` prints after rustfmt; ULTRASTATE_REDRAW=1 writes
#             a missing or stale one instead. A stale copy, and a missing
#             one, in a scratch directory must each be refused.
#   printers  every generated module's constructors and functions, and a
#             machine's `start` and `dispatch`, agree with their Lean meaning
#             (`Domain.mem`, a record's relation, `Core.eval`,
#             `Chart.Machine.start` and `step`) on the cases `lake exe cases
#             <name>` writes: every input up to 2^16 of them, else the edges
#             and 10,000 inputs drawn from a recorded seed. A case Lean
#             faults on is counted, not compared, but still run: it must not
#             panic. They run through each module's driver (`lake exe cases
#             --driver <name>`) and lean/printers/harness.rs, in the release
#             profile and in the dev profile, whose overflow checks panic on
#             an operation printed without its wrapping form. The constructs
#             module printed with `quot`'s `%` as `/` must be refused in
#             `quot` alone, with `Small::new`'s `<= 9` as `< 9` refused in
#             `Small`, and with `sum`'s `wrapping_add` as `+` refused, in the
#             dev profile, in `sum` alone; every_machine landing in the wrong
#             leaf must be refused in `dispatch` alone.
#   clippy    every generated module passes `cargo clippy --all-targets --
#             -D warnings` under the workspace's lints ([workspace.lints.*]
#             of the root Cargo.toml, and clippy.toml), one crate each.
#   no-panic  every module's object, compiled with the release profile of
#             lean/release_object/Cargo.toml, refers to no panic function
#             (core::panicking, panic_bounds_check, the *_fail helpers); the
#             fixture lean/release_object/unchecked_index.rs must be refused,
#             its function named.
#
# Every gate runs even when an earlier one fails; the script exits 1 if any
# failed. Lake fetches the Lean toolchain the package pins
# (crates/ultrastate_graph/lean/lean-toolchain) through elan; the axioms gate
# needs perl, the printers gate cargo, the clippy gate cargo's clippy, the
# no-panic gate cargo, ar, nm and objdump.
#
#   scripts/test-lean.sh
#   ULTRASTATE_REDRAW=1 scripts/test-lean.sh
set -uo pipefail
lean=$(cd "$(dirname "$0")/../crates/ultrastate_graph/lean" && pwd)
cd "$lean"

# The repository's root, whose Cargo.toml and clippy.toml hold the lints.
root=$(cd "$lean/../../.." && pwd)
# Committed generated modules: <name>.rs for each name of the registry.
generated="$lean/generated"
# Scratch space, under Lake's build directory.
work="$lean/.lake/test-lean"

for tool in lake cargo ar nm objdump perl; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "test-lean: $tool is not installed" >&2
        [ "$tool" = lake ] && echo "test-lean: install elan: https://github.com/leanprover/elan" >&2
        exit 1
    fi
done
if ! cargo clippy --version >/dev/null 2>&1; then
    echo "test-lean: cargo clippy is not installed: rustup component add clippy" >&2
    exit 1
fi

start=$(date +%s)
failed=""

# Runs the gate named $1, the command after it, and records a failure.
gate() {
    local name=$1 t0
    shift
    t0=$(date +%s)
    echo "test-lean: $name"
    if "$@"; then
        echo "test-lean: $name passed in $(( $(date +%s) - t0 )) s"
    else
        echo "test-lean: $name FAILED in $(( $(date +%s) - t0 )) s" >&2
        failed="$failed $name"
    fi
}

# Prints the total time, also to the GitHub Actions step summary when there
# is one, and exits 1 if a gate failed.
finish() {
    local total="test-lean: built and tested in $(( $(date +%s) - start )) s"
    echo "$total"
    if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
        echo "$total${failed:+; failed:$failed}" >> "$GITHUB_STEP_SUMMARY"
    fi
    if [ -n "$failed" ]; then
        echo "test-lean: failed:$failed" >&2
        exit 1
    fi
}

# Runs the command after $1 and succeeds only if it fails and its output
# contains each line of $1 (a fixed string per line).
refused_naming() {
    local expected=$1 out
    shift
    if out=$("$@" 2>&1); then
        echo "test-lean: \`$*\` passed; it must refuse its fixture" >&2
        return 1
    fi
    while IFS= read -r line; do
        if ! grep -qF -- "$line" <<< "$out"; then
            printf '%s\n' "$out" >&2
            echo "test-lean: \`$*\` failed without naming \`$line\`" >&2
            return 1
        fi
    done <<< "$expected"
}

# --- axioms -----------------------------------------------------------------

# Prints, as `<file>:<line>: <token>`, each token of an unfinished or
# compiler-trusted proof in the .lean files named, outside comments (nested
# `/- -/`, and `--`), string literals and character literals; fails if
# there is one. A token is an identifier one of whose dot-separated parts is
# forbidden, or `+native` (`decide +native`).
proof_scan() {
    perl -CSD -e '
        use strict;
        use warnings;
        my %forbidden = map { $_ => 1 } qw(sorry admit sorryAx native_decide ofReduceBool ofReduceNat);
        my $id = qr/[\p{L}_][\p{L}\p{N}_\x27!?]*/;
        my $found = 0;
        for my $file (@ARGV) {
            open(my $fh, "<:encoding(UTF-8)", $file) or die "$file: $!\n";
            my $src = do { local $/; <$fh> };
            close $fh;
            my ($depth, $line) = (0, 1);
            pos($src) = 0;
            while (pos($src) < length $src) {
                if ($src =~ /\G\n/gc) { $line++ }
                elsif ($src =~ /\G\/-/gc) { $depth++ }
                elsif ($depth > 0) { if ($src =~ /\G-\//gc) { $depth-- } else { $src =~ /\G./gcs } }
                elsif ($src =~ /\G--[^\n]*/gc) { }
                elsif ($src =~ /\G"((?:[^"\\]|\\.)*)"/gcs) { $line += () = $1 =~ /\n/g }
                elsif ($src =~ /\G\x27(?:[^\x27\\]|\\.)\x27/gc) { }
                elsif ($src =~ /\G($id(?:\.$id)*)/gc) {
                    my $name = $1;
                    if (grep { $forbidden{$_} } split /\./, $name) { print "$file:$line: $name\n"; $found = 1 }
                }
                elsif ($src =~ /\G\+native\b/gc) { print "$file:$line: +native\n"; $found = 1 }
                else { $src =~ /\G./gcs }
            }
        }
        exit $found;
    ' -- "$@"
}

# Each example's proof package, examples/<name>/proof, that exists: built
# with warnings as errors, and its sources scanned as the library's are.
examples() {
    local proof found=0
    for proof in "$root"/examples/*/proof; do
        [ -f "$proof/lakefile.toml" ] || continue
        found=$((found + 1))
        (cd "$proof" && lake build --wfail) >/dev/null 2>"$work/example.err" || {
            cat "$work/example.err" >&2
            echo "test-lean: ${proof#"$root"/} does not build" >&2
            return 1
        }
        local sources
        sources=$(find "$proof" -name '*.lean' -not -path '*/.lake/*' | sort)
        # shellcheck disable=SC2086
        proof_scan $sources || {
            echo "test-lean: ${proof#"$root"/} holds an unfinished or compiler-trusted proof" >&2
            return 1
        }
    done
    echo "test-lean: $found example proof packages built, their proofs finished"
}

# The `example` fixtures are named by the proof scan, and the one proved by
# `sorry` refused by a build with warnings as errors; then every .lean file
# of the package outside UltrastateGraphFixture and .lake is scanned.
proofs() {
    local fixture="$lean/UltrastateGraphFixture/Axioms" sources=()
    refused_naming "$fixture/ExampleSorry.lean:13: sorry
$fixture/ExampleNativeDecide.lean:13: native_decide" \
        proof_scan "$fixture/ExampleSorry.lean" "$fixture/ExampleNativeDecide.lean" || return 1
    refused_naming 'ExampleSorry.lean:13:0: declaration uses `sorry`' \
        lake build --wfail UltrastateGraphFixture.Axioms.ExampleSorry || return 1
    echo "test-lean: the example fixtures named by the proof scan, the sorry one refused by lake build --wfail"
    while IFS= read -r file; do sources+=("$file"); done < <(
        find "$lean" -name '*.lean' -not -path "$lean/.lake/*" -not -path "$lean/UltrastateGraphFixture/*" | sort)
    if [ "${#sources[@]}" = 0 ]; then
        echo "test-lean: no .lean source to scan" >&2
        return 1
    fi
    proof_scan "${sources[@]}" || return 1
    echo "test-lean: ${#sources[@]} sources hold no sorry, admit or native_decide outside comments"
}

# The fixtures are refused, each naming its theorem and axiom; then the
# libraries are held, and the sources scanned.
axioms() {
    refused_naming 'UltrastateGraphFixture.Axioms.Sorry.bySorry depends on [sorryAx]' \
        lake exe axioms UltrastateGraphFixture.Axioms.Sorry || return 1
    refused_naming 'UltrastateGraphFixture.Axioms.NativeDecide.byNativeDecide depends on
native_decide' \
        lake exe axioms UltrastateGraphFixture.Axioms.NativeDecide || return 1
    echo "test-lean: the sorry and native_decide fixtures refused"
    lake exe axioms || return 1
    proofs
}

# --- generated --------------------------------------------------------------

# Writes $work/emitted/<core>.rs for every core of the registry, and the
# cores' names, one per line, to $work/emitted/cores.
emit_all() {
    local core
    rm -rf "${work:?}/emitted" && mkdir -p "$work/emitted" || return 1
    lake exe emit --list > "$work/emitted/cores" || return 1
    mkdir -p "$work/emitted/fmt" || return 1
    while IFS= read -r core; do
        lake exe emit "$core" > "$work/emitted/$core.rs" < /dev/null || return 1
        # The form a committed module keeps: rustfmt's, as editors and
        # `cargo fmt` write it.
        rustfmt --edition 2021 < "$work/emitted/$core.rs" > "$work/emitted/fmt/$core.rs" || return 1
    done < "$work/emitted/cores"
}

# Holds directory $1 to the registry: a <name>.rs equal to what `lake exe
# emit <name>` prints after rustfmt, $work/emitted/fmt/<name>.rs, for every
# name, and none for no name. Under ULTRASTATE_REDRAW=1 it writes a stale or
# missing one instead.
hold_generated() {
    local dir=$1 file core stale=0
    mkdir -p "$dir" || return 1
    for file in "$dir"/*.rs; do
        [ -e "$file" ] || continue
        core=$(basename "$file" .rs)
        if ! grep -qxF -- "$core" "$work/emitted/cores"; then
            echo "test-lean: $file names no core or machine of \`lake exe emit --list\`" >&2
            stale=1
        fi
    done
    while IFS= read -r core; do
        file="$dir/$core.rs"
        if [ -e "$file" ] && cmp -s "$work/emitted/fmt/$core.rs" "$file"; then
            :
        elif [ "${ULTRASTATE_REDRAW:-}" = 1 ]; then
            cp "$work/emitted/fmt/$core.rs" "$file" || return 1
            echo "test-lean: wrote $file"
        elif [ -e "$file" ]; then
            diff -u "$file" "$work/emitted/fmt/$core.rs" | head -20 >&2
            echo "test-lean: $file is not what \`lake exe emit $core\` prints, after rustfmt; ULTRASTATE_REDRAW=1 rewrites it" >&2
            stale=1
        else
            echo "test-lean: $file is missing; ULTRASTATE_REDRAW=1 writes it" >&2
            stale=1
        fi
    done < "$work/emitted/cores"
    return "$stale"
}

# In a scratch copy of every module, a stale first module and a missing
# last one are refused, written under ULTRASTATE_REDRAW=1, and then held.
hold_generated_catches_stale() {
    local dir="$work/stale" first last
    first=$(head -n 1 "$work/emitted/cores")
    last=$(tail -n 1 "$work/emitted/cores")
    rm -rf "${dir:?}" && mkdir -p "$dir" || return 1
    cp "$work"/emitted/fmt/*.rs "$dir/" || return 1
    echo "// stale" >> "$dir/$first.rs"
    rm -f "${dir:?}/${last:?}.rs" || return 1
    ULTRASTATE_REDRAW='' refused_naming "$dir/$first.rs is not what
$dir/$last.rs is missing" hold_generated "$dir" || return 1
    ULTRASTATE_REDRAW=1 hold_generated "$dir" >/dev/null || return 1
    ULTRASTATE_REDRAW='' hold_generated "$dir" || return 1
    echo "test-lean: a stale $first.rs and a missing $last.rs refused, and written under ULTRASTATE_REDRAW=1"
}

generated() {
    emit_all || return 1
    hold_generated_catches_stale || return 1
    hold_generated "$generated" || return 1
    echo "test-lean: $(wc -l < "$work/emitted/cores" | tr -d ' ') committed modules held to the emitter"
}

# --- no-panic ---------------------------------------------------------------

# The undefined symbols a panic leaves in an object: core::panicking's
# functions, panic_bounds_check, and the cold *_fail helpers (unwrap_failed,
# slice_end_index_len_fail, ...), mangled or demangled.
panic_symbol='panic|_fail'

# Builds crate $1 under $work/release_object/ from
# lean/release_object/Cargo.toml and the modules named after it (paths), and
# writes its object's path to standard output. Every item is compiled (-C link-dead-code), so a function no other
# function calls is checked too; the object is machine code rather than LLVM
# bitcode, which nm reads on every host.
build_object() {
    local name=$1 stage="$work/release_object/$1" module rlib member
    shift
    rm -rf "${stage:?}/src" "${stage:?}/obj" && mkdir -p "$stage/src" "$stage/obj" || return 1
    cp "$lean/release_object/Cargo.toml" "$stage/Cargo.toml" || return 1
    {
        echo "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved."
        echo "//"
        echo "// Licensed under the Apache License, Version 2.0 (the \"License\")."
        echo "// SPDX-License-Identifier: Apache-2.0"
        echo
        echo "//! Written by scripts/test-lean.sh: the modules its no-panic gate checks."
        echo "#![forbid(unsafe_code)]"
        for module in "$@"; do echo "pub mod $(basename "$module" .rs);"; done
    } > "$stage/src/lib.rs"
    for module in "$@"; do cp "$module" "$stage/src/" || return 1; done
    cargo rustc --quiet --release --lib --manifest-path "$stage/Cargo.toml" \
        --target-dir "$stage/target" -- \
        -C link-dead-code -C linker-plugin-lto=no -C embed-bitcode=no >&2 || return 1
    rlib="$stage/target/release/libultrastate_release_object.rlib"
    member=$(ar t "$rlib" | grep '\.o$')
    if [ "$(printf '%s\n' "$member" | wc -l | tr -d ' ')" != 1 ]; then
        echo "test-lean: $rlib holds not one object but: $member" >&2
        return 1
    fi
    (cd "$stage/obj" && ar x "$rlib" "$member") || return 1
    echo "$stage/obj/$member"
}

# Fails if object $1 refers to a panic symbol, naming each function that does.
no_panic_in() {
    local object=$1 undefined refs
    undefined=$(nm -u -C "$object") || return 1
    refs=$(grep -E "$panic_symbol" <<< "$undefined")
    [ -z "$refs" ] && return 0
    echo "test-lean: $object refers to:" >&2
    printf '%s\n' "$refs" | sed 's/^ */    /' >&2
    echo "test-lean: from the functions:" >&2
    objdump -d -r -C "$object" | awk -v pat="$panic_symbol" '
        /^[0-9a-f]+ <.*>:$/ { fn = $0; sub(/^[0-9a-f]+ </, "", fn); sub(/>:$/, "", fn); next }
        $0 ~ pat { print "    " fn }' | sort -u >&2
    return 1
}

# The fixture's object is refused, its function named; then every core's
# object, which must define items of each core's module, is held.
no_panic() {
    local object defined core
    object=$(build_object fixture "$lean/release_object/unchecked_index.rs") || return 1
    refused_naming 'ultrastate_release_object::unchecked_index::read' no_panic_in "$object" || return 1
    echo "test-lean: the unchecked_index fixture refused"
    object=$(build_object cores "$work"/emitted/*.rs) || return 1
    defined=$(nm --defined-only -C "$object") || return 1
    while IFS= read -r core; do
        if ! grep -qF "ultrastate_release_object::$core::" <<< "$defined"; then
            echo "test-lean: $object defines nothing of the module $core" >&2
            return 1
        fi
    done < "$work/emitted/cores"
    no_panic_in "$object"
}

# --- printers ---------------------------------------------------------------

# Writes the printers' crate named ultrastate_printers_$4 under $1:
# lean/printers/Cargo.toml and harness.rs, each module named in file $3 from
# directory $2 with its driver declared as its child module `driver`, and
# main.rs, which checks each against its cases in the directory its one
# argument names. Each crate has a name of its own, since cargo would take
# one for another of the same name in the shared target directory.
printers_crate() {
    local stage=$1 modules=$2 names=$3 label=$4 core
    rm -rf "${stage:?}/src" && mkdir -p "$stage/src" || return 1
    sed "s/^name = \"ultrastate_printers\"$/name = \"ultrastate_printers_$label\"/" \
        "$lean/printers/Cargo.toml" > "$stage/Cargo.toml" || return 1
    cp "$lean/printers/harness.rs" "$stage/src/harness.rs" || return 1
    while IFS= read -r core; do
        {
            cat "$modules/$core.rs"
            echo
            echo "#[path = \"${core}_driver.rs\"]"
            echo "pub(crate) mod driver;"
        } > "$stage/src/$core.rs" || return 1
        "$lean/.lake/build/bin/cases" --driver "$core" > "$stage/src/${core}_driver.rs" || return 1
    done < "$names"
    {
        echo "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved."
        echo "//"
        echo "// Licensed under the Apache License, Version 2.0 (the \"License\")."
        echo "// SPDX-License-Identifier: Apache-2.0"
        echo
        echo "//! Written by scripts/test-lean.sh: checks each generated module against its cases,"
        echo "//! <name>.cases in the directory its one argument names; exits 1 if a case disagrees."
        echo "#![forbid(unsafe_code)]"
        echo "#![allow(dead_code, reason = \"the checks call some of each module's items\")]"
        echo
        echo "// A machine's module uses it; a core's does not."
        echo "use ultrastate_graph as _;"
        echo
        echo "mod harness;"
        while IFS= read -r core; do
            echo "pub mod $core;"
        done < "$names"
        echo
        echo "fn main() -> std::process::ExitCode {"
        echo "    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_default());"
        echo "    let mut agree = true;"
        while IFS= read -r core; do
            echo "    agree &= harness::check::<$core::driver::Checks>(\"$core\", &dir);"
        done < "$names"
        echo "    if agree { std::process::ExitCode::SUCCESS } else { std::process::ExitCode::FAILURE }"
        echo "}"
    } > "$stage/src/main.rs"
}

# Builds the printers' crate under $1 in profile $3 (dev or release) and
# runs it on the cases in $2.
printers_run() {
    cargo run --quiet --profile "$3" --manifest-path "$1/Cargo.toml" \
        --target-dir "$work/printers/target" -- "$2"
}

# Writes $work/printers/cases/<name>.cases for every name, in parallel.
printers_cases() {
    local dir="$work/printers/cases" core pids="" pid status=0
    rm -rf "${dir:?}" && mkdir -p "$dir" || return 1
    while IFS= read -r core; do
        "$lean/.lake/build/bin/cases" "$core" > "$dir/$core.cases" < /dev/null &
        pids="$pids $!"
    done < "$work/emitted/cores"
    for pid in $pids; do wait "$pid" || status=1; done
    return "$status"
}

# Writes the crate of mutant $1 under $work/printers/$1: the module $2
# rewritten by the sed script $3, which must change exactly one line.
printers_mutant() {
    local label=$1 module=$2 script=$3 stage="$work/printers/$1"
    rm -rf "${stage:?}" && mkdir -p "$stage/emitted" || return 1
    echo "$module" > "$stage/names"
    sed -e "$script" "$work/emitted/$module.rs" > "$stage/emitted/$module.rs" || return 1
    if [ "$(diff "$work/emitted/$module.rs" "$stage/emitted/$module.rs" | grep -c '^>')" != 1 ]; then
        echo "test-lean: mutant $label does not change one line of $module.rs; has the printer changed?" >&2
        return 1
    fi
    printers_crate "$stage" "$stage/emitted" "$stage/names" "$label"
}

# Runs mutant $1 in the dev profile, which must be refused with
# disagreements in exactly the kinds and names of $2 (`<kind> <name>`, one
# a line); $3 says what the mutant is.
printers_refused_in() {
    local label=$1 expected=$2 what=$3 out disagree
    if out=$(printers_run "$work/printers/$label" "$work/printers/cases" dev 2>&1); then
        echo "test-lean: $what passed; it must be refused" >&2
        return 1
    fi
    disagree=$(grep -E '^    (domain|record|state|call|start|dispatch) [^ ]+: [0-9]+$' <<< "$out" |
        sed 's/: [0-9]*$//; s/^ *//')
    if [ "$disagree" != "$expected" ]; then
        printf '%s\n' "$out" >&2
        echo "test-lean: $what must disagree in \`$expected\` alone" >&2
        return 1
    fi
}

# Four modules printed wrong are refused in the dev profile: constructs
# with `quot`'s `%` printed as `/`, which disagrees in `quot` alone; with
# `Small::new`'s `<= 9` printed as `< 9`, which disagrees in `Small` and in
# every case that reads a 9 of `Small`; with `sum`'s `wrapping_add` printed
# as `+`, which agrees wherever Lean does not fault, and panics, in `sum`
# alone, on the inputs Lean faults on with an overflow; and every_machine
# with its transition from `s11` on `B` landing in `s11` rather than `s12`,
# which disagrees in `dispatch` alone.
printers_catch_mutants() {
    printers_mutant rem constructs '/pub fn quot(/,/^    }/ s| % | / |' || return 1
    printers_refused_in rem 'call quot' "constructs with \`quot\`'s \`%\` printed as \`/\`" || return 1
    printers_mutant bound constructs '/^impl Small {/,/^}/ s/x <= 9/x < 9/' || return 1
    refused_naming 'domain Small: 1' printers_run "$work/printers/bound" "$work/printers/cases" dev || return 1
    printers_mutant plus constructs \
        '/pub fn sum(/,/^    }/ s|b\.xs\[0\]\.wrapping_add(b\.xs\[39\])|b.xs[0] + b.xs[39]|' || return 1
    printers_refused_in plus 'call sum' "constructs with \`sum\`'s \`wrapping_add\` printed as \`+\`" || return 1
    printers_mutant leaf every_machine \
        '/(Leaf::S11, Ev::B) => {/,/^            }/ s/self\.leaf = Leaf::S12;/self.leaf = Leaf::S11;/' || return 1
    printers_refused_in leaf 'dispatch dispatch' "every_machine landing in \`s11\` for \`s12\`" || return 1
    echo "test-lean: constructs with \`%\` printed as \`/\`, \`<= 9\` as \`< 9\` and \`wrapping_add\` as \`+\`," \
        "and every_machine landing in \`s11\` for \`s12\`, refused"
}

printers() {
    local stage="$work/printers/checks" profile status=0
    printers_cases || return 1
    printers_crate "$stage" "$work/emitted" "$work/emitted/cores" checks || return 1
    for profile in release dev; do
        echo "test-lean: the printers' checks in the $profile profile"
        printers_run "$stage" "$work/printers/cases" "$profile" || status=1
    done
    [ "$status" = 0 ] || return 1
    printers_catch_mutants
}

# --- clippy -----------------------------------------------------------------

# Writes the manifest of crate $2 to $1/Cargo.toml: lean/release_object's,
# renamed, with the root Cargo.toml's [workspace.lints.*] tables as its own
# [lints.*]; and copies the root clippy.toml beside it.
clippy_manifest() {
    local stage=$1 name=$2
    {
        sed "s/^name = \"ultrastate_release_object\"$/name = \"$name\"/" "$lean/release_object/Cargo.toml"
        echo
        echo "# The workspace's lints, copied from $root/Cargo.toml by scripts/test-lean.sh."
        awk '
            /^\[/ { copying = ($0 ~ /^\[workspace\.lints\./) }
            copying { sub(/^\[workspace\.lints\./, "[lints."); print }
        ' "$root/Cargo.toml"
    } > "$stage/Cargo.toml" || return 1
    if ! grep -q '^\[lints\.clippy\]$' "$stage/Cargo.toml"; then
        echo "test-lean: $root/Cargo.toml has no [workspace.lints.clippy]" >&2
        return 1
    fi
    cp "$root/clippy.toml" "$stage/clippy.toml"
}

# Runs clippy, with warnings as errors, over each module named in
# $work/emitted/cores, in a crate of its own; names each module refused.
clippy() {
    local core stage refused=""
    while IFS= read -r core; do
        stage="$work/clippy/$core"
        rm -rf "${stage:?}" && mkdir -p "$stage/src" || return 1
        clippy_manifest "$stage" "ultrastate_clippy_$core" || return 1
        cp "$work/emitted/$core.rs" "$stage/src/$core.rs" || return 1
        {
            echo "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved."
            echo "//"
            echo "// Licensed under the Apache License, Version 2.0 (the \"License\")."
            echo "// SPDX-License-Identifier: Apache-2.0"
            echo
            echo "//! Written by scripts/test-lean.sh: the generated module its clippy gate checks."
            echo "#![forbid(unsafe_code)]"
            echo
            echo "// A machine's module uses it; a core's does not."
            echo "use ultrastate_graph as _;"
            echo
            echo "pub mod $core;"
        } > "$stage/src/lib.rs"
        if ! cargo clippy --quiet --all-targets --manifest-path "$stage/Cargo.toml" \
            --target-dir "$work/clippy/target" -- -D warnings; then
            refused="$refused $core"
        fi
    done < "$work/emitted/cores"
    if [ -n "$refused" ]; then
        echo "test-lean: clippy refuses the generated modules:$refused" >&2
        return 1
    fi
    echo "test-lean: clippy passes every generated module under the workspace's lints"
}

# --- run --------------------------------------------------------------------

t0=$(date +%s)
if ! lake build --wfail; then
    failed=" lake-build"
    finish
fi
# The executables and the fixture library, outside the default targets; the
# fixtures log warnings, so not with --wfail.
if ! fixtures=$(lake build axioms emit cases UltrastateGraphFixture 2>&1); then
    printf '%s\n' "$fixtures" >&2
    failed=" lake-build-tools"
    finish
fi
echo "test-lean: lake build passed in $(( $(date +%s) - t0 )) s"

gate axioms axioms
gate generated generated
gate examples examples
if [ -s "$work/emitted/cores" ]; then
    gate printers printers
    gate clippy clippy
    gate no-panic no_panic
else
    echo "test-lean: printers, clippy and no-panic skipped: no module emitted" >&2
    failed="$failed printers clippy no-panic"
fi
finish
