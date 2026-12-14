# Single-decree Paxos: the code

[`paxos_single`](paxos_single) is the Rust crate generated from
[`../spec/SynodPriest.tla`](../spec/SynodPriest.tla) under the model of
[`../spec/MCSynodCluster.cfg`](../spec/MCSynodCluster.cfg) (3 priests, ballots 0–1, decrees 0–1).
Everything in it is generated, with `--multiple_out_files --check_crate
--folder_out_name=paxos_single`, which also writes the check crate
[`paxos_single_check`](paxos_single_check) beside it. Each file's header names the generator, the parser's commit, the source and its commit, the model,
and the SHA-256 of the code below the header. A regeneration that changes no code leaves the file
as it is.

The crate holds:
- the priest's types, one module each under `src/types/`, each struct with private fields,
  getters and a checked constructor (`try_new`, `try_from_elements`);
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
binary `paxos_single_check` with five modes. `plain` explores the cluster. `steps` checks every
distinct (node, event) pair the exploration applies against the specification's `Step`. `edges`
checks that every state has the specification's successors under `Next`. `obligation_steps`
explores nothing: it checks `step` against `Step` on every pair on which the obligations evaluate
an arm, most of which the cluster never reaches, each decoded into the core's types and required
to give the pair back under α. `alpha` explores nothing either: it compares α of each
`init_node(p)` with `InitNode(p)`, and checks over every value it builds of each small type that α
maps no two to one value, that the values number as many as the type's TLA+ set, that each lies
in the set where the specification names it, and that decoding α of each gives it back. It builds
a struct through the core's checked constructors, `try_new` and `try_from_elements`, from
candidates that include values outside the type, so the count also catches a constructor that
admits one. It lists the types it skips, those of more than 2¹⁶ values. Each run prints its
counts and a verdict:

    cargo run --release -p paxos_single_check -- edges --threads=8 [--max_states=<n>]

`cargo test -p paxos_single_check` runs `alpha` and `obligation_steps`.

The scripted runs of the paper's scenarios are not generated: they live in
[`../scripted`](../scripted), the crate `paxos_single_scripted`, which drives `paxos_single`'s
cluster through `actions` and `next` and checks each step through `paxos_single_check`'s α.

Status: `gen`, the generator binary of
[`crates/ultrastate_codegen`](../../../../crates/ultrastate_codegen), writes both crates, and
`make check-generated` confirms that the committed crates are its output. The receipt and the
review are tasks 5.8–5.9 of
[`add-tla-generation`](../../../../openspec/changes/add-tla-generation/tasks.md).
