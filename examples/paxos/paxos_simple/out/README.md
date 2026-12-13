# Single-decree Paxos: the code

[`paxos_single`](paxos_single) is the Rust crate generated from
[`../spec/SynodPriest.tla`](../spec/SynodPriest.tla) under the model of
[`../spec/MCSynodCluster.cfg`](../spec/MCSynodCluster.cfg) (3 priests, ballots 0–1, decrees 0–1).
Everything in it is generated, with `--multiple_out_files --folder_out_name=paxos_single`. Each
file's header names the generator, the parser's commit, the source and its commit, the model,
and the SHA-256 of the code below the header. A regeneration that changes no code leaves the file
as it is.

The crate holds:
- the priest's types, one module each under `src/types/`;
- `step` (from `Step`) and one module per event under `src/step/`;
- `init_node` (from `InitNode`) and the other operators in `src/operators.rs`;
- the model's constants and domains and the local events in `src/constants.rs`;
- `Message`'s index (`Message::COUNT`, `index`, `from_index`);
- the helpers in `src/utils.rs`.

It is `no_std`, allocates nothing, forbids `unsafe` and has no implicit panic: it passes the
workspace's lint table and denies indexing and `as` conversions besides. Without
`--multiple_out_files` the generator writes the same items into one `src/lib.rs`.

Status: `gen`, the generator binary of
[`crates/ultrastate_codegen`](../../../../crates/ultrastate_codegen), writes the crate, and
`make check-generated` confirms that the committed crate is its output. The cluster that explores
the crate and the checks that hold it to the specification are not generated yet; tasks 5.1–5.9
of [`add-tla-generation`](../../../../openspec/changes/add-tla-generation/tasks.md) plan them.
