## Context

Four kinds of record decide what UltraState checks again: the receipt of a generated crate
(`out/<name>.receipt.md`), the file of a further exploration (`out/<name>.exploration.md`), the receipt of the
conformance gate's scheduled models, and the record of an example's TLAPS proofs (`proof/proof.receipt.md`). Each names
the files it depends on by SHA-256 and ends in a line holding the SHA-256 of its own text. `make check-receipts` compares
them with the checkout without running a check; the nightly run reruns only what is stale.

The logic lives in Python: `receipts.py` (format, hashes, core hash, module reach, pins), `proof_records.py`,
`crate_receipts.py` and `check-receipts.py`, with `tla_text.py` and `spec_paths.py` as helpers. `proof-gate.py` and
`example-receipt.py` run the provers and the check crates and then write records through those modules. The generated
check crates write their receipts from Rust templates in the same format.

Two needs outgrow this. Longshore will prove its own code and needs the records in its own checkout. And the TLA+ to Rocq
experiment (`experiments/rocq/` on branch `explore-rocq-from-tla`) showed Rocq proofs are compute bound, so a proof must
rerun only when its text changed.

## Goals / Non-Goals

**Goals:**
- One implementation of the record format, the hashes and the comparison, in Rust, as a library and a binary.
- Every committed receipt and record stays byte for byte as it is, and `make check-receipts` answers as before.
- Any repository can install the binary from a pinned commit and run it with `--root`.
- Rocq proof records with one entry per lemma, so an unchanged lemma is never compiled again.

**Non-Goals:**
- Running tlapm, tla-rs, Rocq or the check crates. `proof-gate.py` and `example-receipt.py` keep that; a Rocq proof
  driver is a later change.
- Changing the generated check crates' receipt templates.
- Publishing to crates.io.
- Pinning in Longshore; that is Longshore's change.

## Decisions

**A new crate, not a module of `ultrastate_codegen`.** The records are used by repositories that never generate code
(Longshore proving with Rocq), and the binary should build in seconds with few dependencies. `ultrastate_receipts`
depends on `sha2` and the standard library only; argument parsing is hand-written, as the other command-line tools of the
workspace do. Alternative: a subcommand of the generator binary, rejected because it would pull the TLA+ parser and the
templates into every repository that only checks records.

**Port the module scanner instead of using `ultrastate_tla`.** Which modules a record names follows `tla_text.py`: the
`EXTENDS` and `INSTANCE` lines below the comments, minus the standard modules. The Rust port must name exactly the same
modules, or committed records turn stale. The full parser could reach differently (it rejects files the scanner reads),
so the scanner is ported as it is, with the Python's tests.

**Byte-identical output, proved before the switch.** During migration both implementations run on the whole repository:
the binary's `check` and the Python's report must agree on every record's status and every difference, and `write` must
reproduce every committed record byte for byte from the same inputs. Only then are the Python modules removed. A test
fixture holds one record of each kind with its inputs, so the agreement stays pinned after the Python is gone.

**Commands.**

| Command | Does | Replaces |
|---|---|---|
| `check [--root R]` | compares every record, prints the report, exits 1 on the conditions `make check-receipts` fails on | `check-receipts.py` |
| `stale [--root R] [--targets stale\|all\|proofs]` | one line of JSON for a workflow's matrix | `check-receipts.py --targets` |
| `adopt FOLDER` | adds an example's receipt to the list | `check-receipts.py --adopt` |
| `write KIND FILE --name N=PATH…` | hashes the named files and seals the record | `receipts.write` and the text builders |
| `rocq-known FILE` | exit 0 when the lemma file's exact text is recorded as proved, 1 otherwise | new |
| `rocq-record FILE` | adds the lemma's entry after Rocq accepted it | new |

`check-receipts.py` stays as a thin wrapper so the make target and CI keep their names, as the makefile calls scripts.

**Rocq records.** One record per proof folder, `proof/rocq.receipt.md`, in the same format: a line
`- Lemma \`<file name>\`: \`<sha256 of the file>\`` per proved lemma, a line `- Version \`rocq\`: \`<version>\``, the
SHA-256 of `conformance/refused/proofs.txt`, a line `- Library \`<path>\`: \`<sha256>\`` per file of the shared Rocq
library, and the sealing line. A lemma file holds its translation, invariant definitions and statement, and imports the
shared library (constructs such as finite sets, majorities and `CHOOSE`, the generic tactic, protocol-family lemmas), so
its key is its own hash together with the library's: changing one conjunct makes only its lemmas new, and changing any
library file makes every lemma new. Taking the whole library, not the files a lemma happens to import, is deliberate: it
costs reruns when the library changes, and in exchange no change below a lemma can leave it recorded as proved.
`rocq-known` compares the file's hash, every library file's hash and the installed Rocq version (`rocq --version`) with
the record; the library folder is given with `--library DIR` and every `.v` file below it counts, in sorted order. `rocq-record` is called by the driver only after `rocq compile` exited 0;
nothing records a failure or a cap, since a capped proof is unknown, not false. A changed Rocq version makes every entry
stale.

**Another repository.** `--root` defaults to the current directory's repository root (the nearest folder with
`conformance/`). Specifications are found by `config.path` below the root, as `spec_paths.py` does; the receipt list and
the refused lists are read from the root. Pins are read as today: tla-rs from the root's `Cargo.toml`, tlapm from
`scripts/proof-gate.py`; a repository without a pin gets "no pin" in the report, not a failure.

**Code layout.** By the workspace's conventions: `src/errors/` (one file per error), `src/types/` (`Record`,
`NamedLine`, `Status`, `CoreHash`, `RocqRecord`, `ReceiptList`), `src/utils/` (hashing, scanner), `src/bin/` for the
binary; files under 400 lines, private fields, static dispatch, no allocation concerns (not a data path).

## Risks / Trade-offs

- [A subtle difference in hashing (line endings, header stripping, path order) turns every record stale] → the
  migration check over the whole repository, and fixtures of each record kind with hashes computed by the Python.
- [Two implementations while migrating] → the switch happens in one change; the Python modules are removed in the same
  change once the agreement holds.
- [The Rocq record grows with every lemma ever proved, including lemmas whose text later changed] → `rocq-record` drops
  entries whose file no longer exists or has another hash; the record holds only the current lemmas.
- [External repositories without UltraState's layout] → `--root` plus finding specifications by `config.path`; the
  report says what it could not find instead of failing on it.

## Migration Plan

1. Build the crate with the format, hashes and scanner, and fixtures from the Python.
2. Implement `check` and `stale`; run both implementations on the repository until they agree.
3. Implement `write`; reproduce every committed record byte for byte.
4. Switch `check-receipts.py`, `proof-gate.py` and `example-receipt.py` to the binary; remove the Python modules and
   move their tests.
5. Add the Rocq commands, after the shared Rocq library exists (it is extracted on `explore-rocq-from-tla`).

Rollback: revert the change; the records are unchanged, so the Python reads them again.

## Open Questions

- Whether `generate-for-another-repository` lands first; if so, its `--root` for the receipt scripts becomes the binary's
  `--root` here, and its task for those scripts is closed by this change.
- Where the Rocq record lives for an external repository whose proofs are not under `proof/`; the first user (Longshore)
  decides.
- Where the shared Rocq library lives in UltraState, and how an external repository pins it; decided when it is
  extracted from the experiment.
