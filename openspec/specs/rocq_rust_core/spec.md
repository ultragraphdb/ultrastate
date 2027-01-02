# rocq_rust_core Specification

## Purpose
Generates `no_std`, zero-allocation Rust core crates, check binaries, and `UltraStep` lemmas from Rocq-printed `Spec.v` specifications via `ultrastate_rust` (`rust_gen`).
## Requirements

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

### Requirement: Rocq-printed specification frontend
`rust_gen` SHALL read `Spec.v` (or `out/Spec.v`) strictly as pinned `rocq` prints it (invoked with `Set Printing All.`,
`Set Printing Fully Qualified.`, `Set Printing Depth 100000.`, `Set Printing Width 10000.`, `ROCQPATH`/`COQPATH`
scrubbed, and `-Q <lib> UltraState`; never parsing raw `.v` source syntax), resolving notations, implicit arguments,
coercions, and only definitions transitively reachable from the core root set (ignoring `State`, `Init`, `Take`, `Next`,
and safety properties, so `Z * Z` in `paxos_single`'s `State` is untouched). It SHALL parse binary
`Z0`/`Zpos`/`Zneg`/`xI`/`xO`/`xH`, `@` explicit-implicit applications, and non-dependent `match ... return` (emitted
for every `if`/`match` under `Set Printing All`), convert section `Let` bindings to leading `let` terms, drop type
ascriptions `(t : T)`, refuse section `Variable` bindings (reported as an extra `Step` parameter), refuse dependent
`match ... as`, refuse output truncated to `...`, and refuse `instance` sizes for which Rocq cannot prove the `Prop`
`@Assumptions <instance>` (`unfold ...; cbn; repeat split; try reflexivity; try discriminate; lia`).

#### Scenario: Hand-written Spec.v with section Let and type ascription
- **WHEN** `Spec.v` uses a section `Let` and `(t : T)` ascriptions inside `Step`
- **THEN** `rust_gen` reads Rocq's printed output without error and handles both constructs

#### Scenario: Truncated Rocq output
- **WHEN** Rocq truncates a printed term to `...`
- **THEN** `rust_gen` refuses with ``the term is cut to `...` `` and writes nothing

#### Scenario: Section Variable in Spec.v
- **WHEN** `Spec.v` declares a section `Variable bias` used by `Step`
- **THEN** `rust_gen` refuses with ``Step: the parameter `bias` is one too many`` and writes nothing

#### Scenario: Assumptions false at instance sizes
- **WHEN** Rocq cannot prove `@Assumptions <instance>` (`Prop`) at the `instance` in `rocq/core.txt`
- **THEN** `rust_gen` refuses the sizes and writes nothing

#### Scenario: State containing prod or Prop is ignored
- **WHEN** `Spec.v` defines `Record State` with `Z -> Z * Z -> Prop` (as in `paxos_single`)
- **THEN** `rust_gen` ignores `State`, `Init`, `Take`, `Next`, and safety properties and generates the core normally

### Requirement: Specification shape and domain validation
`rust_gen` SHALL require `Constants` (fields of `Z` or `bool`), `Node`, `Event`, `NodeOut` (exact fields `node` and
`out`), `NodeOK`, `EventOK` (or `LocalEventOK` with `MessageOK` and `of_message : Message -> Event`, mapping arrival
constructor domains through `of_message`), `<T>OK` (for `out : list T` unless `T` is `Node`), `InitNode` (0 or 1 `Z`
parameter, inferring a 1-parameter domain from the `Node` field initialized to `p`), `Step` (2 parameters matching on
`Event`), and `Assumptions`. It SHALL unfold helper domain predicates, accept all 10 domain conjunct forms from
`rocq/README.md` (including `forall x, f x = true -> Member n x` and offset shifting `(x - lo)` when `lo != 0`), and
infer max `out` length by unfolding helpers (`max` across branches, sum across `++`, `max(0, hi - lo + 1)` across
`map f (zr lo hi)` and `members n`). It SHALL stop at the first missing item, unsized field, duplicate domain,
unrecognized conjunct, constant/numeral past `i32`, `Set` width past 64 bits, post-conversion name collision or Rust
keyword, or unsupported Rocq construct (`nat`/`option`/`prod`/string, parameterized/`CoInductive`/recursive/non-`Set`
type, `fix`/`Fixpoint`, axiom/`Parameter`, `Qed`-opaque definition, `proj1_sig`/`sumbool`/unmapped stdlib function,
dependent `match ... as`, applied `fun`/`match`, `Prop` inside `Step`, numeral > 64 bits, truncated term), naming the
offending definition, and write nothing.

#### Scenario: Unmapped stdlib function Z.max
- **WHEN** `Step` calls `Z.max`
- **THEN** `rust_gen` refuses with `` `Stdlib.ZArith.BinInt.Z.max` has no Rust counterpart`` and writes nothing

#### Scenario: Unsized field in Node
- **WHEN** a `Z` field of `Node` has no conjunct in `NodeOK`
- **THEN** `rust_gen` refuses with ``the field `x` has no domain: the type is unsized`` and writes nothing

#### Scenario: Unsupported type nat or recursive Fixpoint
- **WHEN** `Spec.v` uses `nat` or `fix`
- **THEN** `rust_gen` refuses naming the construct and writes nothing

#### Scenario: Constants past i32 or Set past 64 bits
- **WHEN** a domain bound exceeds `i32` or a `Set` width exceeds 64 members
- **THEN** `rust_gen` refuses the specification and writes nothing

#### Scenario: Cluster arrival domains inferred through of_message
- **WHEN** a cluster `Spec.v` defines `LocalEventOK`, `MessageOK`, and `of_message : Message -> Event`
- **THEN** `rust_gen` sizes arrival constructors from `MessageOK` via `of_message` and refuses a cluster missing `of_message`

### Requirement: Safe zero-allocation Rust core generation
`rust_gen <folder>/rocq` SHALL deterministically write `<folder>/out/<crate>/src/lib.rs` (and its reachable library
submodules) as a `#![no_std]`, `#![forbid(unsafe_code)]`, zero-allocation crate with zero `[dependencies]`, obeying
`ultrastate_reads`'s `CoreSourceGuard` by construction (no inline `mod foo { ... }`, no `use core::`/`std::`/`alloc::`,
no manual `impl PartialEq`/`Default`, and `step(s, e)` as a single guardless `match e`), with crate-private fields,
`try_new -> Option<Self>`, getters, fieldless enums, payload-enum wrapper structs with checked constructors, narrowest
signed `Int` with `i64` intermediate arithmetic, `[T; n]`, `Set` (<= 64 bits, offset-shifted when `lo != 0`),
fixed-array bounded `list` initializing and maintaining canonical `FILL` in unused slots `items[len..N]` for derived
`PartialEq`, `Option<T>` when max `out` length <= 1, `let mut r = s; r.<changed> = ...; r` for `mkNode` updates and
`at_mut` (`PLACE`) for `upd (f s) k v`, iterator-chain lambda lowering (`.iter().copied().any/all/find/filter/fold`,
`array.map`, bounded-list `.fold(Seq::EMPTY, |acc, x| acc.push(...))`) leaving `ultrastate_reads::ArmWalk` untouched,
and all 31 named Rocq functions (`4` Bool + `7` `Z` + `8` `List` + `12` `rocq/lib/` helpers) matching Rocq edge
semantics (floored `Z.div`/`Z.modulo` across all four sign quadrants, `a / 0 = 0`, `a mod 0 = a`, `i64::MIN / -1` guard,
`choose` default `0`, out-of-range `elt`/`look` defaults). It SHALL support `--check` (failing and naming the first
differing file without modifying files) and `--manifest=standalone` (explicit `edition`, `rust-version`, `version`,
`license`, `publish = false`, `[workspace]`, explicit `[lints]`, zero `[dependencies]`).

#### Scenario: Generating lease_core
- **WHEN** `rust_gen --manifest=standalone conformance/fixtures/rocq/lease/rocq` runs with `crate lease_core` and `instance mkConstants 2 10 3 100`
- **THEN** it writes standalone `conformance/fixtures/rocq/lease/out/lease_core` (not added to root workspace `Cargo.toml`) with `Int = i8`, `out = Option<Grant>`, and zero normal dependencies

#### Scenario: Drift detected by --check
- **WHEN** a file in `out/lease_core` is edited and `rust_gen --check conformance/fixtures/rocq/lease/rocq` runs
- **THEN** it fails, names the first differing file, and leaves all files unchanged

#### Scenario: Floored division and zero divisors match Rocq edge semantics
- **WHEN** generated code evaluates `Z.div` or `Z.modulo` with zero divisors or negative operands (such as `Z.modulo 1 (-2)`)
- **THEN** it returns `0` for `a / 0`, `a` for `a mod 0`, `-1` for `Z.modulo 1 (-2)`, and handles `i64::MIN / -1` without panicking

#### Scenario: TLA+-translated single machine, cluster, and table/list features
- **WHEN** `rust_gen` runs on `timers`, `counter`, `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`), and test specs using `is_table`/`tabulate`/`look`, `len`/`elt`/`nilb`, multi-element `out`, and `Z -> Z -> bool`
- **THEN** each generates a compiling `#![no_std]`, `#![forbid(unsafe_code)]` core crate whose library modules pass `CoreSourceGuard` and maintain canonical `FILL` on bounded lists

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

### Requirement: UltraStep lemma generation and hand overrides
`rust_gen --files=<dir> <folder>/rocq` SHALL write `Names.v` (`Same` eqb instances, `keys_<Arm>`, `matches_<Arm>`,
`differ_<Arm>`, `check_<Arm>`), `Step_reads_<Arm>.v` (`kept_or_same` per field and `out` equality, using `LocalEventOK`
for local arms and `MessageOK` with `e = of_message m` for arrival arms), `Step_closed.v` (`NodeOK (node (Step s e)) /\
Forall <T>OK (out (Step s e))`), `Domain_read.v`, `Step_index.v`, and `Cover_<Arm>.v` (`key_in` and `cover1`/`cover2`
over `Cases_<Arm>.cases_<Arm>`) into `<dir>/lemmas/`, using the tactics in `rocq/step/{Step.v, Cover.v}`. When
`rocq/core/hand/<File>.v` exists, `rust_gen` SHALL leave that file untouched and keep its generated statement as the
contract.

#### Scenario: Lemma files emitted for lease
- **WHEN** `rust_gen --files=<dir> conformance/fixtures/rocq/lease/rocq` runs
- **THEN** `<dir>/lemmas/` holds `Names.v`, `Step_reads_<Arm>.v`, `Step_closed.v`, `Domain_read.v`, `Step_index.v`, and `Cover_<Arm>.v`

#### Scenario: Hand proof preserved
- **WHEN** `rocq/core/hand/Step_closed.v` exists and `rust_gen --files=<dir>` runs
- **THEN** `rocq/core/hand/Step_closed.v` is left unmodified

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
