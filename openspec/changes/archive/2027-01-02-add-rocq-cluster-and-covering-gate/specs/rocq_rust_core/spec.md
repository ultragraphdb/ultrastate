## MODIFIED Requirements

### Requirement: Core configuration file parsing
`rust_gen` SHALL parse `rocq/core.txt` for `crate <name>`, `instance mkConstants <args...>`, and Stage 2 cluster
directives: `cluster <Name>` (at most one), `set <VarName>` (repeatable, naming set-typed history variables),
`search full | covering` (at most one; defaults to `full` when `cluster` is present), `covered <Property>` (repeatable,
unique, requiring `search covering`), and `still proved | still computed | still invariant <Name>` (at most one),
while passing over `restart <Event>` (reserved for the follow-up node/program change). `rust_gen` SHALL support
optional `--root <dir>` and `--library <dir>` flags (defaulting to walking ancestors for `rocq-version` and
`<root>/rocq/lib`), SHALL refuse a missing `crate` or `instance` line, SHALL refuse `still invariant <Name>`, a
missing `still` line under `search covering`, `search covering` on a single-machine spec or a cluster with no history
variable, and any `covered <Property>` lacking `<Property>_explored` in `Exec.v`, and SHALL refuse to run without
pinned `rocq` matching `rocq-version`.

#### Scenario: Core configuration with cluster and covering directives
- **WHEN** `rocq/core.txt` declares `crate`, `instance`, `cluster`, `set`, `search covering`, `covered`, `still proved`, and `restart`
- **THEN** `rust_gen` parses and validates the cluster/covering directives and passes over `restart` cleanly

#### Scenario: Covering search with still invariant refused
- **WHEN** `rocq/core.txt` declares `search covering` and `still invariant VsrInv` (or omits `still`)
- **THEN** `rust_gen` exits with an error naming the invalid or missing `still` declaration and writes nothing

#### Scenario: Missing crate or instance line
- **WHEN** `rocq/core.txt` lacks `crate` or `instance`
- **THEN** `rust_gen` exits with an error naming the missing line and writes nothing

### Requirement: Single-crate case-emitting check binary and read-set check
`rust_gen` SHALL place the generated check binary at `<folder>/out/<crate>/src/bin/check.rs` (for single-machine
crates without `explore`) or `<folder>/out/<crate>/src/bin/check/main.rs` with sibling submodules (`explore.rs`,
`states_emit.rs`, `states_read.rs`) for cluster crates (keeping every file under ~400 lines, `src/lib.rs` `#![no_std]`
with zero external `[dependencies]`, and no separate `<crate>_check` crate). Because Rust cannot evaluate Rocq, the
check binary SHALL evaluate the Rust helpers (all 31 functions across regular and edge cases including all four
floored-division sign quadrants, zero divisors, `i64` edges, empty/full/majority `Set`, and out-of-range
`choose`/`elt`/`look`; **909** `Lib.v` checks for `lease`, `916` including `Set` helpers), `init_node`, and `step`
(1 case per key via `cover1` when no unread part has cardinality >= 2, and 2 differing fillings per key via `cover2`
when at least one unread part has >= 2 values) and write `Lib.v`, `Init.v`, and per-arm `Cases_<Arm>.v` (distinct from
`lemmas/Cover_<Arm>.v`). `Set`-typed (`Z -> bool`) event arguments SHALL be encoded intensionally as `UltraState.Finite.mem [...]` in canonical
`subsets (zr lo hi)` order (with `subset_of_ext` in `rocq/step/Cover.v` and per-shard `Forall` `SubsetOf` proofs) so
`SubsetOf` and `Cover_<Arm>` hold without functional extensionality; `Set`-typed event arguments not constrained by
`SubsetOf` in `EventOK`/`LocalEventOK`/`MessageOK` SHALL be refused. When an arm exceeds `CHUNK_SIZE` (`4,096` cases), the check binary SHALL emit sharded
`Cases_<Arm>_<digits>.v` files (each `<= 4,096` cases, with per-shard subterm sharing `Definition n<j> : Node := ...`
and local `vm_compute` count/check lemmas) imported by an umbrella `Cases_<Arm>.v` so every Rocq unit stays below the
default 4,096 MB memory cap. `rust_gen` SHALL refuse oversized arms beyond an explicit per-arm case-count budget
(default `250,000`).

For cluster crates with optional `[features] explore = ["dep:ultrastate_sweep"]`, `src/bin/check/` SHALL additionally
provide `#[cfg(feature = "explore")]` subcommands `<dir> states [<n>]` and `<dir> read [<n>]` (default `n = 5,000`)
running `ultrastate_sweep` (`ExpansionObserver` single-threaded full BFS or `CoveringSearch` +
`CoveringReport::verify` using the generated `Covering` impl naming `Next_covers` and each `<Property>_covered`),
writing `Start.v`, `States_<k>.v` (shared `n<j>'`/`m<j>'`/`w<j>'`/`e<j>'`/`h<j>'` definitions, 50 cases per `c<j>'`,
`computed_once`), `states.txt`, and `sweep.txt` (without wall-time), and reading every `.v` file back through checked
core constructors verifying all 6 invariants from `rocq/README.md`: `init'` matches the initial state; exact bijection
with kept states (no duplicates, none missing, exact per-file counts); property truths match; written successors match
`next`; every successor is kept or covered by a kept state; and file lemma counts match `states.txt`. Before writing,
`rust_gen` SHALL map Rust snake_case field/variant names back 1:1 to Rocq camelCase names, run
`ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library modules (never `src/bin/`),
and refuse generation if any arm of Rust `step` reads a field outside `Step_reads_<Arm>`.

#### Scenario: Extra field read in generated Rust arm
- **WHEN** an emitted arm of `step` reads a field that `Step_reads_<Arm>` omits
- **THEN** `rust_gen` refuses generation and names the arm and field

#### Scenario: Single-crate layout keeps library dependency-free and scannable
- **WHEN** `lease_core` is generated
- **THEN** `src/lib.rs` remains `#![no_std]` with zero `[dependencies]` and passes `CoreSourceGuard` without scanning `src/bin/`, and the check binary writes `Lib.v`, `Init.v`, and `Cases_<Arm>.v` (`cover1` for `Acquire`, `cover2` for `Tick` and `Release`, sharded above `4,096` cases)

#### Scenario: Unconstrained Set event argument refused
- **WHEN** an `Event` constructor takes a `Set`-typed (`Z -> bool`) argument not constrained by `SubsetOf` in `EventOK`/`LocalEventOK`/`MessageOK`
- **THEN** `rust_gen` refuses generation naming the arm and argument and writes nothing

#### Scenario: StartPolling Set event args and sharded case files
- **WHEN** `rust_gen` generates `paxos_single` (`mkConstants 3 1 1 false`)
- **THEN** `StartPolling`'s `Set`-typed argument is emitted with `UltraState.Finite.mem [...]` and per-shard `Forall` `SubsetOf` proofs (closing `Cover_StartPolling` via `subset_of_ext` in `rocq/step/Cover.v`), cases shard into `Cases_StartPolling_<digits>.v` files of at most `4,096` cases each with subterm sharing, and every shard compiles in Rocq under the default 4,096 MB memory cap

#### Scenario: Cluster explorer writes and reads back states
- **WHEN** a cluster crate built with `--features explore` runs `<dir> states 5000`
- **THEN** it writes deterministic `Start.v`, `States_<k>.v`, `states.txt`, and `sweep.txt` and passes all 6 read-back invariants; running `<dir> read` on a file containing an unseen state fails

#### Scenario: Oversized arm exceeds case budget
- **WHEN** an arm's case space exceeds the configured per-arm case-count budget (default `250,000`)
- **THEN** `rust_gen` refuses generation and names the arm and count

## ADDED Requirements

### Requirement: UltraCluster covering lemma generation and hand overrides
`rust_gen --files=<dir>` (and `rust_gen --lemmas-only --files=<dir>`) SHALL read Rocq-printed `State`, `StateX`, `Init`,
`Take`, `Next`, `StateXOK`, `<Property>`, `<Property>_explored`, and (for `still computed`) `stillX` from `Spec.v` and
`Exec.v` when `rocq/core.txt` declares `search covering`, and emit `<dir>/covering/` containing `files.txt`, `Names.v`, `Covers.v` (extracting `Still` directly from each history conjunct of `Take` under `StateXOK` index
domains), `Order.v`, `NodeEq_<Arm>.v`, `NodeEq.v`, `Take.v`, `Next.v`, `Still.v` (`Still_all` for `still proved` or
`Still_computed` for `still computed`), and `Covered_<Property>.v` for each declared `covered` property, using
`rocq/cluster/{Equal.v,Covering.v}`. For a property containing `exists` over a set-typed history, `rust_gen` SHALL
emit the statement header and expect the proof in `rocq/cluster/hand/Covered_<Property>.v`. Whenever
`rocq/cluster/hand/<File>.v` exists, `rust_gen` SHALL leave it unmodified and retain the generated statement as the
contract.

#### Scenario: Covering lemma files emitted for paxos_single and vsr
- **WHEN** `rust_gen --files=<dir>` runs on `paxos_single` (`still proved`) and `vsr` (`still computed`)
- **THEN** `<dir>/covering/` holds `files.txt` and the complete ordered set of `UltraCluster` lemma files (`Still_all` for `paxos_single`, `Still_computed` referencing `Proof.Exec.stillX` for `vsr`)

#### Scenario: Hand covering proof preserved
- **WHEN** `rocq/cluster/hand/Covered_OutcomeChosen.v` exists and `rust_gen --files=<dir>` runs
- **THEN** `rocq/cluster/hand/Covered_OutcomeChosen.v` is left unmodified

### Requirement: Exploration state-text and comparison module generation
When `rocq/core.txt` names a cluster, `rust_gen --files=<dir>` SHALL emit `<dir>/states/Text.v` containing
`sizes'` (matching the single `instance`), `Node'` (replacing subsets with `UltraCluster.Written.Bits` masks),
list constructors `C<i>'`/`N<i>'`, `State'`, `Change'`, `Kept_<v>'`/`Now_<v>'`, `read'`, `inside_<Type>'`,
`inside'`, `state_same'` (short-circuit `Node_eqb` + `UltraCluster.Compare.alike`), `after'`, `truths'` (in
`proof.txt` order), `compare'` (using `Proof.Exec.stillX` when `still computed` and `fun _ => true` otherwise), and
zero-axiom theorems `agree_means`, `inside_ok`, and `agree_inside`. `rust_gen` SHALL refuse a cluster that contains a
subset inside a non-`Node` record, inside a `Message`, or inside a `list`.

#### Scenario: Text.v emitted for cluster with set-valued Node fields
- **WHEN** `rust_gen --files=<dir>` runs on `paxos_single`
- **THEN** `<dir>/states/Text.v` defines `Node'` using `UltraCluster.Written.Bits`, `inside_ok`, `agree_means`, and `agree_inside`, and refuses specs with a subset inside a `Message`

### Requirement: Standalone external-repo exploration manifest configuration
In `--manifest=standalone` mode for a cluster crate, `rust_gen` SHALL emit `[features] explore =
["dep:ultrastate_sweep"]` (never in `default`) and an optional `ultrastate_sweep` dependency using `path = "<dir>"`
when `--sweep-path <dir>` is supplied, or `git = "https://github.com/ultragraphdb/ultrastate.git"` with a 40-hex
`rev` (supplied via `--sweep-rev <sha>` or read from `conformance/pins` / repository `HEAD`) otherwise. In workspace
mode, `rust_gen` SHALL emit `ultrastate_sweep = { workspace = true, optional = true }`. All generation and
exploration setup SHALL execute inside `rust_gen` with no Python helper scripts required.

#### Scenario: Standalone cluster crate pins UltraState git rev or local sweep path
- **WHEN** `rust_gen --manifest=standalone --sweep-rev <40-hex>` runs on a cluster spec in an external repo
- **THEN** the emitted `Cargo.toml` pins optional `ultrastate_sweep` to that exact `git` URL and 40-hex `rev` behind `[features] explore`, while `--sweep-path <dir>` emits a local optional `path` dependency
