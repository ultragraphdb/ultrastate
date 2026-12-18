# Commands Reference

This chapter collects the commands the book uses, what each takes and what it prints, so you can look one up without
finding the chapter that introduced it. The commands fall into four groups, in the order in which you use them on a
protocol: `tla-rs` checks the design, `gen` generates the crates, the check crate compares the Rust with the
specification, and the repository's `make` targets repeat these steps for its examples and keep their records current.

## `tla-rs`: check the design

`tla-rs` is the model checker that every chapter uses, and the oracle the check crates call to evaluate TLA+. Install
the version that the workspace pins:

```sh
cargo install --locked --git https://github.com/bbcvc/tla-rs \
    --rev f1f6c668965d044d0e055e080f4ce932b3903b46 tla-tools
```

Its argument is the root module of a model. Without further options it reads the configuration of the same name beside
the module, so `ElectionCluster.tla` is checked with `ElectionCluster.cfg`:

```sh
tla-rs my-election/ElectionCluster.tla
```

| Option | Effect |
|---|---|
| `-config <file>` | checks the model with this configuration instead |
| `--library <folder>` | adds a folder in which to look for the modules the root module extends or instantiates; may be repeated |
| `--workers auto`, `-workers <n>` | explores on every core, or on `n` threads |

A model whose specification sits in other folders names them, as the Paxos model does with its own folder and the
folder holding `BoundedSeq`:

```sh
cd examples/paxos/paxos_single/spec/config
tla-rs MCSynodCluster.tla -config MCSynodCluster.cfg --library .. --library ../lib -workers 8
```

A passing run ends with the number of states it reached:

```text
Model checking completed. No error has been found.
175582 states generated, 16415 distinct states found, 0 states left on queue.
```

*Generated* counts every state a step produced, *distinct* the different states among them, which are the states the
claims were checked in. A failing run names the claim that failed and prints the shortest behavior that breaks it,
state by state; a run that finds a state without a successor reports a deadlock in the same way.

## `gen`: generate the crates

`gen` checks the model's obligations and writes the crate that your program runs:

```text
gen [--multiple_out_files] [--skip_obligations] [--obligation_budget=<n>] [--check_crate]
    --folder_out_name=<name> <spec folder> <model config> <out folder>
```

From the workspace you run it through Cargo:

```sh
cargo run --release -p ultrastate_codegen --bin gen -- \
    --multiple_out_files --check_crate --folder_out_name=my_election \
    my-election my-election/ElectionCluster.cfg my-election/out
```

The three positional arguments name the folder of the specification, the configuration whose constants the crate takes,
and the folder the crates go to.

| Option | Effect |
|---|---|
| `--folder_out_name=<name>` | names the crate and its folder, `<out folder>/<name>`; required |
| `--multiple_out_files` | writes one file per type and per arm instead of a single `lib.rs` |
| `--check_crate` | also writes the check crate `<out folder>/<name>_check` |
| `--obligation_budget=<n>` | sets the budget of evaluations per obligation check, 2 × 10⁸ by default |
| `--skip_obligations` | writes the crates without checking the obligations, and says so in every file's header |

A successful run reports the integer and set types it chose and what it changed in each crate:

```text
wrote my-election/out/my_election (Int = i8, Set = u8)
published my-election/out/my_election: 33 written, 0 unchanged, 0 removed
published my-election/out/my_election_check: 70 written, 0 unchanged, 0 removed
```

`gen` writes only files whose content changed, rewrites a generated file that was edited by hand, removes a generated
file that the new run no longer produces, and stops before writing anything if `src` or `tests` holds a file it did not
generate. Every file's header records the command, the SHA-256 of the inputs and of the file's own code, and whether
the obligations were checked.

A failure writes nothing and names the location in the specification. The two kinds you will meet most are a field
without a finite type and a failed obligation:

```text
gen: ElectionNode.tla:10:17: the field vote ranges over Nat, which has no upper bound
gen: an obligation fails: ElectionNode.tla:31:8: the arm Ask: the next node leaves Node: its field vote is 3
```

[The TLA+ Subset](the-tla-subset.md) lists the rules behind the first kind, and its section on obligations the second.

## The check crate: compare the Rust with the specification

`gen --check_crate` writes a binary named after the crate, such as `my_election_check`. Each mode runs one check, and
the mode `receipt` runs them all:

```text
<name>_check plain|steps|edges|obligation_steps|alpha [--threads=<n>] [--max_states=<n>]
    [--config=<model config>]
<name>_check receipt --refused=<list> [--threads=<n>] [--config=<model config>]
    [--receipt=<file>] [--control=<check binary>] [--verify]
```

Build it in release, since the explorations visit every reachable state:

```sh
cargo run --release -p my_election_check -- edges
```

| Mode | What it checks | What it prints besides the verdict |
|---|---|---|
| `plain` | explores the generated cluster and checks the invariants the crate translates | `states`, `steps`, `depth`, `violated` |
| `steps` | applies `step` and `Step` to every distinct pair of node and event the exploration meets, and compares the results | `pairs applied`, `pairs checked` |
| `edges` | compares the successors of every reachable state with those of `Next` | `states compared`, `edges generated distinct`, `edges tla-rs distinct` |
| `obligation_steps` | compares `step` with `Step` on the pairs the obligations admit, reachable or not, without exploring | `pairs admitted`, `pairs checked`, `pairs agreeing`, and the fields each arm reads |
| `alpha` | checks that α is one-to-one on every type of at most 2¹⁶ values, and that it maps the initial nodes onto `InitNode` | `init nodes`, each type with its count, and the types skipped as too large |
| `receipt` | runs every check above in full, and the control if one is named | each check's report, then the receipt's file |

[How the Comparison Works](how-the-comparison-works.md) explains what each check establishes and why the five are
needed together.

| Option | Effect |
|---|---|
| `--threads=<n>` | runs on `n` threads instead of every core |
| `--max_states=<n>` | stops the exploration after `n` states; not with `receipt` |
| `--config=<file>` | checks against this configuration instead of the one the crate was generated from |
| `--refused=<list>` | names UltraState's list of the errors the checks refuse, `conformance/refused/checks.txt`; required with `receipt` |
| `--receipt=<file>` | writes the receipt to this file instead of `<name>.receipt.md` beside the crate's folder |
| `--control=<check binary>` | also runs a control, a check binary generated from a deliberately broken model, and requires its checks to fail |
| `--verify` | runs the checks again and compares the receipt with the file instead of writing it |

Every mode ends with `verdict: pass` or `verdict: fail`, and a failure prints the node, the event and both answers, each
in Rust and in TLA+:

```text
failure: step and Step disagree
  node: Node { me: 0, vote: 0, backers: 1, leader: false }
    as [me |-> 0, vote |-> 0, backers |-> {0}, leader |-> FALSE]
  event: Grant { to: 0, from: 1 }
    as [tag |-> "Grant", to |-> 0, from |-> 1]
  generated: [node |-> [leader |-> FALSE, me |-> 0, vote |-> 0, backers |-> {1}], out |-> <<>>]
  tla-rs: [node |-> [leader |-> FALSE, me |-> 0, vote |-> 0, backers |-> {0, 1}], out |-> <<>>]
```

The binary exits with 0 when the run passes, 1 when a check fails, and 2 when it cannot run, for example because an
argument is wrong or the configuration cannot be loaded. A receipt is written only when every check passes. With
`--verify`, the run fails if anything above the receipt's section *Run* differs from the committed file, or if the file
was edited by hand: its last line holds the SHA-256 of everything above it.

## `make`: the repository's examples

The repository's `makefile` wraps the commands above for its own examples, so that one target regenerates, checks or
records an example the same way on every machine and in CI. `make help` lists every target with a line on what it does;
the targets follow a few patterns.

| Target | What it does |
|---|---|
| `make ci-<example>` | runs an example as each push does: regenerates its crates and compares them, then runs `alpha`, step agreement and the successor sets on the first 300,000 states |
| `make receipt-<example>` | runs every check of an example in full and writes its receipt if all pass |
| `make verify-receipt-<example>` | runs the same checks and fails unless the committed receipt agrees above *Run* |
| `make check-<model>` | explores a further model of an example, such as `check-raft-terms`, and writes its record `out/<model>.exploration.md` if it passes |
| `make check-<example>-bug`, `make check-vsr-paper` | explore a model that must fail, and fail unless it does |
| `make check-proofs` | checks the TLAPS proofs whose record `proof/proof.receipt.md` is missing or no longer current, and writes the record |
| `make check-generated` | compares every generated file with the SHA-256 in its header; with `ULTRASTATE_GENERATOR` naming the `gen` binary, also regenerates each crate and compares the code |
| `make check-receipts` | compares every receipt and proof record with the files it names, and prints the target that writes a stale one again |
| `make conformance` | holds `tla-rs` to TLC's recorded results on the models of `conformance/expected.tsv` |

The examples are `election`, `synod` (single-decree Paxos), `multi-paxos`, `vsr` and `raft`, with variants such as
`synod-larger`, `vsr-log`, `raft-sessions`, `raft-reads` and `raft-transfer`. A `receipt-` target takes from seconds,
for the election, to about 25 minutes, for Multi-Paxos, as the *Run* section of each receipt records, and
`THREADS=<n>` limits the threads it uses.

`make check-receipts` and `make check-generated` without the generator run no check at all: they read files, hash them
and compare the hashes with those that the receipts and headers record. That is why they take seconds and why they can
run on every push, and also why they establish only that nothing changed since the checks last passed, not that the
checks pass.
