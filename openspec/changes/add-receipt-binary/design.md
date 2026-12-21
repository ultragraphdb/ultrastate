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

**Non-Goals:**
- Running tlapm, tla-rs, Rocq or the check crates. `proof-gate.py` and `example-receipt.py` keep that.
- Rocq proof records: they move to `add-rocq-proof-gate`, with the gate that uses them.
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
| `adopt FOLDER` | takes over each kept receipt or record that is current where the checkout's is not | `check-receipts.py --adopt` |
| `status FILE` | the status of one receipt or record, and its problems | `proof_records.compare` in `proof-gate.py` |
| `write proof EXAMPLE [--module NAME]… [--print]` | seals the proof record from the gate's text on standard input, with what the proofs rest on | `proof_records.sources`, `receipts.write` |
| `write named FILE SOURCE…` | seals FILE from the text on standard input, a named line per `--file`, `--core`, `--value`, `--text` or `--pin` | `receipts.write` |
| `seal FILE` | seals the text on standard input as it is | `receipts.sealed`, `receipts.write` |
| `names model EXAMPLE CONFIG [--core NAME=PATH]` | the named lines of a receipt or exploration of a model | `exploration_record.depends` |
| `names scheduled` | the named lines of the receipt of the scheduled models, by row | `scheduled_models.Checkout` |
| `stale --rows` | the scheduled rows without a current entry | `scheduled_models.compare` |

`check-receipts.sh` takes the place of `check-receipts.py` as a thin wrapper, so the make target and CI keep their
options, as the makefile calls scripts.
The writer keeps a record's prose: the text on standard input holds one whole line `{sources}`, which `write` replaces
with the named lines before it seals the text.

**Another repository.** `--root` defaults to the current directory's repository root (the nearest folder with
`conformance/`). Specifications are found by `config.path` below the root, as `spec_paths.py` does; the receipt list and
the refused lists are read from the root. Pins are read as today: tla-rs from the root's `Cargo.toml`, tlapm from
`scripts/proof-gate.py`; a repository without a pin gets "no pin" in the report, not a failure.

**Code layout.** By the workspace's conventions: `src/errors/` (one file per error), `src/types/` (`Record`,
`NamedLine`, `Status`, `CoreHash`, `ReceiptList`), `src/utils/` (hashing, scanner), `src/bin/` for the
binary; files under 400 lines, private fields, static dispatch, no allocation concerns (not a data path).

## Risks / Trade-offs

- [A subtle difference in hashing (line endings, header stripping, path order) turns every record stale] → the
  migration check over the whole repository, and fixtures of each record kind with hashes computed by the Python.
- [Two implementations while migrating] → the switch happens in one change; the Python modules are removed in the same
  change once the agreement holds.
- [External repositories without UltraState's layout] → `--root` plus finding specifications by `config.path`; the
  report says what it could not find instead of failing on it.

## Migration Plan

1. Build the crate with the format, hashes and scanner, and fixtures from the Python.
2. Implement `check` and `stale`; run both implementations on the repository until they agree.
3. Implement `write`; reproduce every committed record byte for byte.
4. Switch `check-receipts.py`, `proof-gate.py` and `example-receipt.py` to the binary; remove the Python modules and
   move their tests.

Rollback: revert the change; the records are unchanged, so the Python reads them again.

## Open Questions

- Whether `generate-for-another-repository` lands first; if so, its `--root` for the receipt scripts becomes the binary's
  `--root` here, and its task for those scripts is closed by this change.
