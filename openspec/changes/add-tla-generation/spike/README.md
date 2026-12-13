# The spike: generator, harness and obligations

Reference code for `add-tla-generation`. It produced `examples/paxos/paxos_simple/out/paxos_single`
and the measurements in `openspec/notes/2026-12-11-design.md` (*Evidence*) and
`openspec/notes/2026-12-13-generator-code-style.md`. None of it is in the workspace: `make build`,
`make test` and the lint gates do not cover it, and it does not follow the repository's code
conventions. `gen2.rs` alone is about 2,100 lines. The change's tasks rebuild it as crates.

Each folder is its own Cargo project and depends on `tla-rs` by git, pinned to commit
`f1f6c668965d`.

| Folder | What it holds |
|---|---|
| [`generator`](generator) | `gen2`: reads a priest spec through `tla-rs` and prints a `no_std` Rust crate (`--multiple_out_files`, `--folder_out_name=<name>`) or a single file, and optionally α |
| [`harness`](harness) | the Synod cluster of generated priests explored by `ultrastate_sweep`, with the checks against `tla-rs` |
| [`buggy_core`](buggy_core) | the priest generated with `Buggy = TRUE`, the harness's bug control |
| [`obligations`](obligations) | `obligations`: checks each arm of `Step` over the fields it reads, abstracting `s`-only operator calls by their results; run as `obligations <spec dir> <cfg> <budget>` with `tla/small.cfg` or `tla/large.cfg` |

## Running it

From the repository's root, with a target folder outside the repository:

```sh
export CARGO_TARGET_DIR=/path/outside/the/repo
S=openspec/changes/add-tla-generation/spike

# The generator, then the committed crate, checked against a fresh generation.
cargo build --release --manifest-path $S/generator/Cargo.toml
ULTRASTATE_GENERATOR=$CARGO_TARGET_DIR/release/gen2 make check-generated

# Regenerate the crate and α (the harness's src/priest_value.rs).
$CARGO_TARGET_DIR/release/gen2 --multiple_out_files --folder_out_name=paxos_single \
  examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg \
  examples/paxos/paxos_simple/out $S/harness/src/priest_value.rs

# Regenerate the bug control.
$CARGO_TARGET_DIR/release/gen2 examples/paxos/paxos_simple/spec \
  $S/generator/tla/PriestBuggy.cfg $S/buggy_core/src/priest.rs

# The checks: check <plain|steps|edges> [threads] [state bound].
cargo run --release --manifest-path $S/harness/Cargo.toml --bin check -- steps 8
cargo run --release --manifest-path $S/harness/Cargo.toml --bin check --features buggy -- steps 8 2000000
```

- `plain` explores the cluster and counts states and steps.
- `steps` also compares every reachable (node, event) pair's `step` with `SynodPriest`'s `Step`.
- `edges` also compares every reachable state's successor set with `SynodCluster`'s `Next`. It
  takes about 5 minutes.

## Results from this location

8 threads, Apple silicon:

| Run | Result |
|---|---|
| `plain` | 3,085,868 states, 15,662,382 steps plus the initial state (both as `tla-rs`), 1.3 s |
| `steps` | 86,256 pairs, 0 disagreements, 7.4 s |
| `steps`, `Buggy = TRUE`, bounded at 2,000,000 states | 198 disagreements among 52,644 pairs |
| `make check-generated` with this generator | 32 files, hashes and regeneration match |

The edge check (15,662,381 edges on each side, 0 disagreements) ran before the move; the move
changed only paths and the `tla-rs` source.
