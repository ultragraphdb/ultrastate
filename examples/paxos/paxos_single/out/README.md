# Single-decree Paxos: the code

[`paxos_single`](paxos_single) is the Rust crate generated from
[`../spec/SynodPriest.tla`](../spec/SynodPriest.tla) under the model of
[`../spec/config/MCSynodCluster.cfg`](../spec/config/MCSynodCluster.cfg) (3 priests, ballots 0–1, decrees 0–1).
Everything in it is generated, with `--multiple_out_files --check_crate
--folder_out_name=paxos_single`, which also writes the check crate
[`paxos_single_check`](paxos_single_check) beside it. Each file's header names the generator, the parser's version, the source, the
SHA-256 of the files the generator read, the model, and the SHA-256 of the code below the header.
It also names the last commit that changed the source, for information: no check reads it. A
regeneration from the same inputs leaves the files as they are.

The crate holds:
- the priest's types, one module each under `src/types/`, each struct with private fields,
  getters and a checked constructor (`try_new`, `try_from_elements`); each union (`Message`,
  `LocalEvent`, `Event`) a struct over the enum of its variants (`MessageCase`, ...), built by a
  checked constructor per variant (`Message::next_ballot`, ...) and read through `case`;
- `step` (from `Step`) and one module per event under `src/step/`;
- `init_node` (from `InitNode`) and the other operators in `src/operators.rs`;
- the model's constants and domains and the local events in `src/constants.rs`;
- `Message`'s index (`Message::COUNT`, `index`, `from_index`);
- the cluster of [`../spec/SynodCluster.tla`](../spec/SynodCluster.tla) under `src/cluster/`:
  `SynodCluster` with `init`, `actions`, `next` and the invariant `consistent`;
- the helpers in `src/utils.rs`.

It is `no_std`, allocates nothing, forbids `unsafe` and has no implicit panic: it passes the
workspace's lint table and denies indexing and `as` conversions besides. Without
`--multiple_out_files` the generator writes the same items into one `src/lib.rs`.

`paxos_single_check` is `std` and holds what the core must not depend on: α, each type as its
`tla-rs` value, and its inverse under `src/decode/`; every value of each type of at most 2¹⁶
values it can build, under `src/values/`; the cluster as an `ultrastate_sweep` model; and the
binary `paxos_single_check` with six modes. `plain` explores the cluster. `steps` checks every
distinct (node, event) pair the exploration applies against the specification's `Step`. `edges`
checks that every state has the specification's successors under `Next`. `obligation_steps`
explores nothing: it checks `step` against `Step` on every pair on which the obligations evaluate
an arm, most of which the cluster never reaches, each decoded into the core's types and required
to give the pair back under α. `alpha` explores nothing either: it compares α of each
`init_node(p)` with `InitNode(p)`, and checks over every value it builds of each small type that α
maps no two to one value, that the values number as many as the type's TLA+ set, that each lies
in the set where the specification names it, and that decoding α of each gives it back. It builds
a struct or a union through the core's checked constructors, such as `try_new`,
`try_from_elements` and `Message::next_ballot`, from
candidates that include values outside the type, so the count also catches a constructor that
admits one. It lists the types it skips, those of more than 2¹⁶ values. Each run prints its
counts and a verdict:

    cargo run --release -p paxos_single_check -- edges --threads=8 [--max_states=<n>]

`cargo test -p paxos_single_check` runs `alpha`, and `steps` and `edges` on the first 1,000 states;
with `--release`, also on every reachable state. It ignores `obligation_steps`: run that mode.

`steps` fails unless step agreement was shown every action the exploration offered, and `edges`
unless it compared every state the exploration visited and decoding α of each gave it back.

The mode `receipt` runs every check that establishes a claim and writes
[`paxos_single.receipt.md`](paxos_single.receipt.md) from their results: `tla-rs`'s model check of
the cluster spec with its invariants and `VotingSpec`, `alpha`, the obligations,
`obligation_steps`, `steps` on every reachable state, the successor sets of `edges`, compared in
`tla-rs`'s own search, and the bug control. The receipt
names each claim with the check behind it and its bounds, the counts, the disagreements (none),
what it does not claim, and what its claims depend on: the SHA-256 of the configuration, of each module, of the
core and of [the list of errors the checks refuse](../../../../conformance/README.md#the-errors-the-checks-refuse),
and `tla-rs`'s version. A run with a failing check writes nothing and exits 1.
`--verify` runs the same checks and fails unless the committed receipt agrees above its section
"Run", which holds the threads, the times and the SHA-256 of the check crate:

    make receipt-synod          # runs the bug control first; 8 minutes on 16 threads
    make verify-receipt-synod   # the same runs, compared with the committed receipt
    make check-receipts         # runs no check: compares the hashes in every receipt with the files

Each push runs `make check-receipts`. The nightly run writes a receipt again only when it is stale.

Each push runs `make ci-synod`: a fresh generation compared with the committed crates, the bug
control, `alpha`, `obligation_steps`, `steps`, `edges` on the first 300,000 states, and the
scripted runs.

[`paxos_single_larger.receipt.md`](paxos_single_larger.receipt.md) is the receipt of crates
generated with a third decree, from
[`../spec/config/MCSynodClusterLarger.cfg`](../spec/config/MCSynodClusterLarger.cfg). Those crates are not
committed: `make receipt-synod-larger` generates them and their bug control, runs the same checks
and writes the receipt.

The scripted runs of the paper's scenarios are not generated: they live in
[`../scripted`](../scripted), the crate `paxos_single_scripted`, which drives `paxos_single`'s
cluster through `actions` and `next` and checks each step through `paxos_single_check`'s α.

Status: `gen`, the generator binary of
[`crates/ultrastate_codegen`](../../../../crates/ultrastate_codegen), writes both crates, and
`make check-generated`, with `ULTRASTATE_GENERATOR` naming it, generates them again and compares. It
fails if the specification changed since, and names a crate that only lags behind the generator.
