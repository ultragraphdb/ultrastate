# rocq_rust_core Specification

## Purpose
Generates `no_std`, zero-allocation Rust core crates, check binaries, and `UltraStep` lemmas from Rocq-printed `Spec.v` specifications via `ultrastate_rust` (`rust_gen`).
## Requirements

### Requirement: Core configuration file parsing
`rust_gen` SHALL parse `rocq/core.txt` for `crate <name>` and `instance mkConstants <args...>`, ignoring blank lines
and `#` comments, and passing over Stage 3/4 cluster directives (`cluster`, `set`, `search`, `covered`, `still`,
`restart`). `rust_gen` SHALL support optional `--root <dir>` and `--library <dir>` flags (defaulting to walking
ancestors for `rocq-version` and `<root>/rocq/lib`), SHALL refuse a missing `crate` or `instance` line, and SHALL
refuse to run without pinned `rocq` matching `rocq-version`.

#### Scenario: Core configuration with forward cluster directives
- **WHEN** `rocq/core.txt` declares `crate`, `instance`, and cluster lines such as `search covering` or `restart Reset`
- **THEN** `rust_gen` reads `crate` and `instance` and passes over the cluster lines cleanly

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
`rust_gen` SHALL place the generated check binary at `<folder>/out/<crate>/src/bin/check.rs` (using only built-in
`std`, zero external `[dependencies]`, no separate `<crate>_check` crate). Because Rust cannot evaluate Rocq,
`src/bin/check.rs` SHALL evaluate the Rust helpers (all 31 functions across regular and edge cases including all four
floored-division sign quadrants, zero divisors, `i64` edges, empty/full/majority `Set`, and out-of-range
`choose`/`elt`/`look`; **909** `Lib.v` checks for `lease`, `916` including `Set` helpers), `init_node`, and `step` (1 case per key via `cover1` when no unread
part has cardinality >= 2, and 2 differing fillings per key via `cover2` when at least one unread part has >= 2 values)
and write chunked Rocq `.v` case files (`Lib.v`, `Init.v`, and per-arm `Cases_<Arm>.v`, distinct from
`lemmas/Cover_<Arm>.v`, with <= `4,096`-case chunks, concatenated `cases_<Arm>`, and per-chunk `vm_compute` check
lemmas) encoding Rust inputs and outputs as Gallina terms so Rocq (`vm_compute` + `cover1`/`cover2`) serves as the
oracle. `rust_gen` SHALL refuse oversized arms beyond an explicit per-arm case-count budget (default `250,000`). Before
writing, `rust_gen` SHALL map Rust snake_case field/variant names back 1:1 to Rocq camelCase names, run
`ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library modules (never `src/bin/`), and
refuse generation if any arm of Rust `step` reads a field outside `Step_reads_<Arm>`.

#### Scenario: Extra field read in generated Rust arm
- **WHEN** an emitted arm of `step` reads a field that `Step_reads_<Arm>` omits
- **THEN** `rust_gen` refuses generation and names the arm and field

#### Scenario: Single-crate layout keeps library dependency-free and scannable
- **WHEN** `lease_core` is generated
- **THEN** the check binary resides at `out/lease_core/src/bin/check.rs`, `src/lib.rs` remains `#![no_std]` with zero `[dependencies]` and passes `CoreSourceGuard` without scanning `src/bin/`, and `src/bin/check.rs` writes chunked `Lib.v`, `Init.v`, and `Cases_<Arm>.v` (`cover1` for `Acquire`, `cover2` for `Tick` and `Release`)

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
