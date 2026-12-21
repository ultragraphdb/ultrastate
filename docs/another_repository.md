# Generating a component in another repository

A repository can hold a TLA+ specification of its own and have UltraState generate, check and prove
one component from it. The specification, the generated crates and their records live in that
repository. The generator and the scripts run from a checkout of UltraState. This guide builds a
table of deadlines, a single state machine, as an example.

The table needs 65,536 slots and times up to 2^63 - 1, far more than any check can explore. So the
same specification is generated twice. The *checked* core has three slots and times up to 3, and
every check runs on it. The *shipped* core has the real sizes. A script then shows that the two
differ in nothing but those sizes, and a proof covers every size.

## What the repository holds

```text
conformance/pins                  the commits of tla-rs and tlapm
conformance/refused/checks.txt    the errors the checks refuse, copied from UltraState
conformance/refused/proofs.txt    the errors the proof gate refuses, copied from UltraState
conformance/receipts.tsv          the list of receipts
verify/table/config.path          the folders of the specification
verify/table/crate.toml           the package fields of the generated manifests
verify/table/spec/                Table.tla, Table.cfg and Production.cfg; modules it extends in lib/
verify/table/proof/               the TLAPS proof and its record
verify/table/out/                 the checked core, its check crate and the receipt
crates/table/                     the shipped core
```

The records are only comparable when both repositories use the same tools and refuse the same errors.
From the other repository's root, with `ULTRASTATE` naming the checkout, whose commit you should pin:

```sh
cargo build --release --manifest-path $ULTRASTATE/Cargo.toml -p ultrastate_codegen -p ultrastate_receipts
mkdir -p conformance/refused verify/table/out crates
cp $ULTRASTATE/conformance/refused/{checks,proofs}.txt conformance/refused/
$ULTRASTATE/target/release/ultrastate_receipts pins --root $ULTRASTATE > conformance/pins
export ULTRASTATE_GENERATOR=$ULTRASTATE/target/release/gen
```

Repeat the two copies and the pins when you move to another commit of UltraState. Until then the
scripts name the file that differs and stop.

`config.path` names the folders, each from its own folder; `out` and `paper` need not hold anything:

```text
spec = spec
config = spec
lib = spec/lib
paper = paper
out = out
```

`crate.toml` holds the fields that UltraState's own crates inherit from its workspace. `publish`
applies to the shipped core; the other two crates are never published.

```toml
edition = "2021"
rust-version = "1.85"
version = "0.1.0"
license = "Apache-2.0"
publish = true
```

## The specification

The root module defines `Node`, `Event`, `InitNode` and `Step(s, e)`, which gives the next node and
its output. `InitNode` takes no parameter, as there is one machine and no cluster. Records that
stand for an event or a message carry their kind in the field `tag`. The generator's test machine,
`crates/ultrastate_codegen/tests/fixtures/machines/Table.tla`, is a complete example.

`Table.cfg` gives the small sizes and `Production.cfg` the real ones, for the same integer constants:

```text
CONSTANTS
  MaxSlots = 65536
  MaxTime = 9223372036854775807
```

tla-rs cannot hold numbers beyond 32 bits, so the generator computes the real sizes itself. It can do
so only for a set written `a..b` over numbers and constants. It refuses any other definition that
depends on a size, such as `{t \in 0..MaxTime : t % 2 = 0}`, or `0..Last` where `Last` is
`MaxSlots - 1`, and names the constant and the line. Write `0..(MaxSlots - 1)` instead. The arms of
`Step` may use the constants freely.

## Generating both cores

```sh
SPEC=verify/table/spec
OPTIONS="--unsigned --in_place --manifest=standalone"

# The checked core, table_model, and its check crate, table_model_check.
$ULTRASTATE_GENERATOR $OPTIONS --sizes=$SPEC/Table.cfg --check_crate \
    --folder_out_name=table_model $SPEC $SPEC/Table.cfg verify/table/out

# The shipped core.
$ULTRASTATE_GENERATOR $OPTIONS --sizes=$SPEC/Production.cfg \
    --folder_out_name=table $SPEC $SPEC/Table.cfg crates
```

Run them from the repository's root: each crate's header records its command, and the scripts run it
again from there. Both commands take the same model, `Table.cfg`, and the same options.

| Option                  | Does                                                                                  |
|-------------------------|---------------------------------------------------------------------------------------|
| `--sizes=<config>`      | prints the core for the constants of this configuration; the model stays the one explored |
| `--unsigned`            | stores every integer in the narrowest unsigned type that holds them all, up to `u64`, and computes in `i64`; refuses a stored negative value |
| `--in_place`            | adds `step_in_place(&mut Node, Event) -> Out`, which changes the node where it lies    |
| `--manifest=standalone` | writes manifests that inherit nothing, from `crate.toml`, and name UltraState's crates by git |
| `--check_crate`         | writes the check crate too, at the model's own sizes only                              |

Use `step_in_place` for a large node. `step` takes and returns the node by value and copies all of
it.

Add the three crates to the workspace. The shipped core has no dependency; the check crate fetches
UltraState's crates from the branch `main`, so commit the `Cargo.lock` that fixes their commit.

## Checking

```sh
# The committed crates are what the generator writes, and nobody edited them.
$ULTRASTATE/scripts/check-generated.py --root .

# The shipped core is the checked core, but for the sizes.
$ULTRASTATE/scripts/same-but-constants.py --root . verify/table/out/table_model crates/table

# Every check of the checked core against the specification, and its receipt.
cargo run --release -p table_model_check -- receipt \
    --refused=conformance/refused/checks.txt --receipt=verify/table/out/table_model.receipt.md
```

The first two take seconds and belong in every CI run. The checks explore every reachable state of
the small model, which can take from milliseconds to hours, so their receipt is committed. It names
each file it depends on by SHA-256, and the comparison says when it has to be written again:

```sh
$ULTRASTATE/scripts/check-receipts.sh --root .
```

It reads the list `conformance/receipts.tsv`, whose make targets must exist in a file `makefile`:

```text
file	write	verify	push
verify/table/out/table_model.receipt.md	receipt-table	verify-receipt-table	fails
```

[Receipts and proof records in another repository](ultrastate_receipts.md) describes the list, the
records and the binary that compares them.

## Proving

The proof modules lie in `verify/table/proof/`, beside `config.path`. The gate needs tlapm, which
`scripts/install-tlapm.sh` builds at the pinned commit, and the tla-rs binary:

```sh
TLA_RS=/path/to/tla-rs $ULTRASTATE/scripts/proof-gate.py --root .
```

It first shows that it refuses its planted errors, then proves each specification whose record is
missing or not current, and writes `proof/proof.receipt.md`.

## What this rests on

- **Sizes.** The checks cover the small sizes. That the specification's invariants hold at the real
  sizes rests on the proof, and that the shipped core follows the specification there rests on the
  proof, the comparison of the two cores and the generator.
- **Assumptions on the constants.** No tool evaluates an `ASSUME` at the real sizes. Compare each
  assumption the proof makes about a constant with `Production.cfg` by hand, whenever either changes.
- **`step_in_place`.** The check crate compares it with `step` on every pair of node and event it
  builds. For any other pair, their agreement rests on the generator, which derives both from the
  same arms.
- **The calling program.** It must persist, send and call in the order the specification assumes; see
  [What the calling program must do](PROOF_TRANSFER.md#what-the-calling-program-must-do).
