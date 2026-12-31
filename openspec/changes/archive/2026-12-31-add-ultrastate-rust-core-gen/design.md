## Context

Prerequisite: `complete-rocq-exec-and-hand-gate` is implemented and merged. `rocq/step/Step.v` and `rocq/step/Cover.v`
already provide the `UltraStep` library (`kept_or_same`, extensionality lemmas for all mapped higher-order helpers, and
tactics `index_script`, `reads_script`, `closed_script`, `domain_script`, `key_script`, `cover1_script`,
`cover2_script`, and `same_script`). `crates/ultrastate_reads` already enforces Rust-side read-set and
forbidden-construct checks.

`rocq/README.md` specifies `rust_gen` as reading Rocq's **printed** output rather than raw `.v` source files, writing
the generated core and its check binary in a single crate (`<folder>/out/<crate>`), and proving nothing on its own
(the subsequent change `add-rocq-core-gate-and-receipt` runs the gate and seals `rocq/core.receipt.md`).

## Goals / Non-Goals

**Goals:**

- Create `crates/ultrastate_rust` producing deterministic `no_std`, `#![forbid(unsafe_code)]`, zero-alloc Rust cores
  from any valid Rocq `Spec.v` (hand-written or TLA+-translated).
- Parse only Rocq-printed output via pinned `rocq` (`rocq-version`), never raw `.v` source syntax.
- Enforce exact `rocq/README.md` MVP shape rules, 10 domain conjunct forms, and 11 unsupported-construct refusals.
- Implement all 31 named Rocq functions (`4` Bool + `7` `Z` + `8` `List` + `12` `rocq/lib/` helpers) with exact Rocq
  edge semantics (`i64` intermediate arithmetic, floored `Z.div`/`Z.modulo` across all four sign quadrants), and emit a
  single-crate `src/bin/check.rs` that writes chunked `Lib.v`, `Init.v`, and per-arm `Cases_<Arm>.v` case files for
  Rocq to check as the oracle.
- Enforce read-set parity via `ultrastate_reads` (library modules only, excluding `src/bin/`) before writing, with
  `ultrastate_reads::ArmWalk` kept unchanged.
- Emit `UltraStep` lemma files targeting `rocq/step/{Step.v, Cover.v}` and honor `rocq/core/hand/<File>.v`.
- Commit standalone `lease_core` (`--manifest=standalone`, `mkConstants 2 10 3 100`, `Int = i8`, `out = Option<Grant>`)
  and validate generation on `timers`, `counter`, and `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`), plus
  dedicated tests for `is_table`/`tabulate`/`look`, `len`/`elt`/`nilb`, multi-element `out`, and `Z -> Z -> bool`.

**Non-Goals:**

- Adding `--core`, `rocq/core.receipt.md`, or `conformance/refused/rust.txt` (handled in
  `add-rocq-core-gate-and-receipt`).
- Supporting constants past `i32`, `Set` past 64 bits, `&mut` in-place steps, `option`/`prod`/`Z.max`/`Z.mul`, or
  `scripts/rocq_sizes.py` (deferred to Stage 5).
- Emitting `covering/` lemmas, `states/` (`Text.v`), or `<name>_node` crates (Stages 3–4).
- Depending on `tla-tools-*` (all TLA+ work ends at `Spec.v`).

## Decisions

### D1. Crate and module layout (`AGENTS.md`)

New crate `crates/ultrastate_rust` (`[lints] workspace = true`, `#![forbid(unsafe_code)]`, files < ~400 lines, private
fields on public types, static dispatch, no `prelude`, Apache-2.0 headers, mirrored `tests/`):

- `src/errors/rust_gen_error.rs`: structured error carrying definition name and refusal reason.
- `src/types/core_list.rs`: parses `rocq/core.txt` (`crate`, `instance`, skips comments, blanks, and Stage 3/4
  cluster lines `cluster`, `set`, `search`, `covered`, `still`, `restart`).
- `src/types/rocq_reader/`: compiles `Spec.v` (or `out/Spec.v`) in a temp directory using pinned `rocq` (with
  `ROCQPATH`/`COQPATH` scrubbed and `-Q <lib> UltraState`), runs print commands with `Set Printing All.`,
  `Set Printing Fully Qualified.`, `Set Printing Depth 100000.`, and `Set Printing Width 10000.`, walks only definitions
  transitively reachable from the core root set (ignoring `State`, `Init`, `Take`, `Next`, and safety properties), parses
  printed Gallina terms including binary `Z0`/`Zpos`/`Zneg`/`xI`/`xO`/`xH`, `@` explicit-implicit applications, and
  non-dependent `match ... return` (emitted for every `if`/`match` under `Set Printing All`), drops type ascriptions
  `(t : T)`, converts section `Let` to leading `let`, refuses dependent `match ... as` and `...` truncation, and
  verifies `@Assumptions <instance>` (`Prop`, not `bool`) by proving a Rocq goal
  (`unfold ...; cbn; repeat split; try reflexivity; try discriminate; lia`) at the `instance` sizes.
- `src/types/shape/`: validates all required definitions (`Constants`, `Node`, `Event`, `NodeOut`, `NodeOK`,
  `EventOK` or `LocalEventOK` + `MessageOK` + `of_message`, `<T>OK`, `InitNode`, `Step`, `Assumptions`), connects
  arrival constructor domains from `MessageOK` through `of_message`, and rejects extra `Step` parameters (such as
  section `Variable`) and extra `NodeOut` fields.
- `src/types/domains/`: unfolds helper predicates (such as `Client c`), extracts the 10 domain conjunct forms
  (including `forall x, f x = true -> Member n x` and offset shifting `(x - lo)` for `lo != 0` function/set domains),
  infers the narrowest signed `Int` (refusing constants/numerals past `i32`), infers `Set` width `hi - lo + 1`
  (refusing > 64), infers 1-parameter `InitNode (p : Z)` domain from the `Node` field initialized to `p`, and infers
  max `out` length by unfolding helpers (`max` across branches, sum across `++`, `max(0, hi - lo + 1)` across
  `map f (zr lo hi)` / `members n`; `Option<T>` when <= 1).
- `src/types/rust_emit/`: writes `Cargo.toml` (workspace or `--manifest=standalone` with explicit `edition`,
  `rust-version`, `version`, `license`, `publish = false`, `[workspace]`, explicit `[lints]`, zero `[dependencies]`),
  `src/lib.rs` and its reachable library submodules (`#![no_std]`, `#![forbid(unsafe_code)]`, zero `[dependencies]`),
  types (`try_new` + getters, canonical `FILL` for bounded `list T`), `init_node`, `step` (`let mut r = s; r.<f> = ...`
  and `at_mut` matching `PLACE`), iterator-chain lambda lowerings, and all 31 named Rocq library helpers (`i64`
  intermediate arithmetic, floored `Z.div`/`Z.modulo`).
- `src/types/check_emit/`: writes the check binary at `<folder>/out/<crate>/src/bin/check.rs` (built-in `std` only,
  zero external `[dependencies]`), which evaluates the Rust helpers (all 31 functions across edge cases; `1,177`
  reference count), `init_node`, and `step` (`cover1` when no unread part has >= 2 values, `cover2` otherwise) and
  writes chunked Rocq `.v` case files (`Lib.v`, `Init.v`, and per-arm **`Cases_<Arm>.v`**) for Rocq to verify.
- `src/types/reads_check.rs`: maps Rust snake_case field/variant names back 1:1 to Rocq camelCase names (refusing
  collisions and Rust keywords), invokes `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its
  reachable library submodules (never `src/bin/`), and refuses generation if any arm reads a field outside
  `Step_reads_<Arm>`.
- `src/types/lemmas_emit/`: writes `Names.v`, `Step_reads_<Arm>.v`, `Step_closed.v`, `Domain_read.v`, `Step_index.v`,
  and `Cover_<Arm>.v` into `<dir>/lemmas/` targeting `rocq/step/{Step.v, Cover.v}`, leaving
  `rocq/core/hand/<File>.v` intact.
- `src/bin/rust_gen.rs`: CLI handling `<folder>/rocq`, `--check`, `--files=<dir>`, `--manifest=standalone`, and
  optional `--root <dir>` / `--library <dir>` (defaulting to walking ancestors for `rocq-version` and
  `<root>/rocq/lib`).

### D2. Why Rocq-printed output instead of parsing `.v` source

Parsing raw `.v` syntax would duplicate Rocq's notation table, implicit argument resolution, coercions, and section
elaboration, diverging silently between hand-written and TLA+-translated specs. Printing through pinned `rocq`
(`rocq-version`) delegates elaboration to Rocq itself and ensures `Spec.v` written by hand reads identically to
`out/Spec.v`.

### D3. Exact domain forms and refusal rules

Support exactly the 10 domain conjunct forms in `rocq/README.md`:

- `lo <= f <= hi` (including `<` and optional `\/ f = c`)
- `Member n f`
- `SubsetOf (members n) f` and `SubsetOf (zr lo hi) f`
- `forall x, lo <= x <= hi -> D (f x)` and `forall x, Member n x -> D (f x)`
- `forall x, f x = true -> lo <= x <= hi` and `forall x, f x = true -> Member n x`
- `len f <= n` with `forall x, In x f -> D x`
- `is_table a b l` with `forall x, In x l -> D x`
- `flag a = true -> D` with `flag a = false -> a = c`
- nested record or inductive predicate
- `True` (no bound) / `False` (no local event in `LocalEventOK`)

Function and set domains with `lo != 0` shift indices and bits by `(x - lo)` (with `width = hi - lo + 1`, `<= 64` for
`Set`). `rust_gen` walks only definitions transitively reachable from the core root set (`State`, `Init`, `Take`,
`Next`, and safety properties are ignored, so `Z * Z` in `paxos_single`'s `State` is untouched).

Stop at the first unsupported form, name the offending definition, and write nothing. Reject all 11 forms listed in
`rocq/README.md`: `nat`/`option`/`prod`/string; parameterized/`CoInductive`/recursive/non-`Set` types; `fix`/`Fixpoint`;
axioms/`Parameter`; `Qed`-opaque definitions; `proj1_sig`/`sumbool`/unmapped stdlib functions (for example `Z.max`);
dependent `match ... as` (distinguished from non-dependent `match ... return` emitted for every `if`/`match` under
`Set Printing All`); applied `fun`/`match`; `Prop` inside `Step`; numerals > 64 bits; and `...`-truncated output.

### D4. Rust representation, `CoreSourceGuard` invariants, and 31 named Rocq functions

Emit:

- Records -> structs with crate-private fields, `try_new -> Option<Self>`, and getters (camelCase Rocq names mapped
  1:1 to snake_case Rust names, refusing collisions and Rust keywords).
- Fieldless inductives -> `enum`; payload inductives -> struct wrapping an inner enum with checked constructors.
- Narrowest signed integer `Int` covering all domains (refusing constants/numerals past `i32`), with **all intermediate
  `Z` arithmetic performed in `i64`** (widened via `i64::from`, narrowed on store via `narrow`, matching
  `core_source_shapes.rs`'s `i64::from` getter rule and `arm_walk_places.rs`'s `i: i64` `PLACE`).
- `[T; n]` for `Z -> T`, `Set` (<= 64-bit bitset) for `Z -> bool`, `[Set; n]` for `Z -> Z -> bool`, offset-shifted by
  `(x - lo)` when `lo != 0`.
- Fixed-array + length struct for bounded `list T`, initializing and maintaining every unused trailing slot
  `items[len..N]` at a canonical `FILL` constant so derived `#[derive(PartialEq, Eq, Hash)]` compares active elements
  only without violating `CoreSourceGuard`; `Option<T>` for `out` when inferred upper bound <= 1.
- Node updates: lower `mkNode` updates preserving unchanged fields of `s` to `let mut r = s; r.<changed> = ...; r`,
  and `upd (f s) k v` to `if let Some(slot) = at_mut(&mut r.<f>, i) { *slot = ...; }` using the verbatim `PLACE`
  function from `ultrastate_reads/src/types/arm_walk/arm_walk_places.rs`.
- Lambda lowering (**Option A**): lower `forallb`/`existsb`/`choose`/`map`/`filter`/`card`/sets to iterator chains
  (`.iter().copied().any/all/find/filter/fold`, `array.map`, bounded-list `.fold(Seq::EMPTY, |acc, x| acc.push(...))`)
  matching `ultrastate_codegen`'s `operators.rs` so `ultrastate_reads::ArmWalk` stays completely untouched (zero TCB
  widening).
- Library files conforming to `ultrastate_reads`'s `CoreSourceGuard` by construction: no inline `mod foo { ... }`, no
  `use core::`/`std::`/`alloc::` imports (using Rust prelude `Option`/`Some`/`None`), no manual `impl PartialEq` or
  `impl Default` (using `#[derive(...)]`), and `step(s, e)` as a single guardless `match e`.
- All 31 named Rocq functions enumerated in `rocq/README.md` (`4` Bool: `andb`, `orb`, `negb`, `Bool.eqb`; `7` `Z`:
  `Z.add`, `Z.sub`, `Z.div`, `Z.modulo`, `Z.eqb`, `Z.leb`, `Z.ltb`; `8` `List`: `nil`, `cons`, `app`, `map`, `filter`,
  `forallb`, `existsb`, `flat_map`; `12` `rocq/lib/`: `upd`, `zr`, `choose`, `members`, `card`, `majb`, `subsetb`,
  `len`, `elt`, `nilb`, `tabulate`, `look`), never read from their definitions, preserving exact Rocq edge semantics:
  floored `Z.div`/`Z.modulo` across all four sign quadrants (when `r != 0 && (r < 0) != (b < 0)`, adjust
  `(q - 1, r + b)`), `b == 0 -> (0, a)`, `i64::MIN / -1` guard, `choose` default `0`, and out-of-range `elt`/`look`
  default. `Lib.v` tests all 31 functions across regular and edge inputs (all four sign quadrants, zero divisors, `i64`
  edges, empty/full/majority `Set`, out-of-range `choose`/`elt`/`look`; `1,177` is the `rocq/README.md` reference count,
  recording the exact deterministic emitted count).

### D5. Single-crate check binary (`src/bin/check.rs`), chunking, `cover1`/`cover2`, and oracle split

The check binary lives at `<folder>/out/<crate>/src/bin/check.rs` (matching `rocq/README.md`'s single-crate layout
rather than a separate `<crate>_check` crate). `src/lib.rs` and its reachable library modules stay `#![no_std]` with
zero `[dependencies]`, while `src/bin/check.rs` uses only built-in `std` (zero external `[dependencies]`).

Rust cannot evaluate Rocq, so the producer/oracle split is strict:

- **Producer (`src/bin/check.rs`):** evaluates the Rust library helpers (all 31 functions; `1,177` reference count),
  `init_node`, and `step` — emitting **1 case per key (`cover1`)** when no unread field/part has cardinality >= 2
  (e.g., `lease`'s `Acquire`, where `U = ∅`, yielding `20,402 + 67,266 + 12 + 1 + 1,177 = 88,858`), and **2 differing
  fillings per key (`cover2`)** when at least one unread part has >= 2 values (e.g., `Tick`, `Release`) — and writes
  Rocq `.v` case files into the requested output folder: `Lib.v`, `Init.v`, and per-arm **`Cases_<Arm>.v`** (distinct
  from `lemmas/Cover_<Arm>.v` to avoid filename collisions in Stage 2b's build folder), encoding Rust inputs and Rust
  outputs as Gallina terms.
- **Chunking & budget:** splits each `Cases_<Arm>.v` into bounded chunk definitions (`cases_<Arm>_0`, ...,
  `cases_<Arm>_k`, <= `4,096` cases per chunk), defines `cases_<Arm>` as their concatenation, and emits per-chunk
  `vm_compute` check lemmas (`forallb check_<Arm> cases_<Arm>_<i> = true`) feeding `Cover_<Arm>.v`, keeping `lease`
  and cluster arms inside `Caps::default()`. Refuses oversized arms beyond an explicit per-arm case-count budget
  (default `250,000` cases).
- **Oracle (Rocq in `add-rocq-core-gate-and-receipt`):** evaluates `Step`, `InitNode`, and all 31 library functions
  with `vm_compute` and runs `cover1`/`cover2` (`rocq/step/Cover.v`), rejecting any mismatch or omitted second filling.

Validation targets use concrete small instances: standalone `lease` (`--manifest=standalone`, `mkConstants 2 10 3 100`),
`paxos_single` (`mkConstants 3 1 1 false`, matching `rocq/README.md`), plus small `timers` and `counter` instances,
supplemented by dedicated tests covering `is_table`/`tabulate`/`look`, `len`/`elt`/`nilb`, multi-element `out`
(`len > 1`), and `Z -> Z -> bool` (`[Set; n]`).

### D6. `ultrastate_reads` alignment and file-scope boundary

Run `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library submodules — never on
`src/bin/check.rs` (which uses `std` and would immediately trip `CoreSourceGuard`). Meanwhile, `core_sha256`
continues hashing `Cargo.toml`, all of `src/` (including `src/bin/check.rs`), and `tests/`, so edits to the check
binary also invalidate `core.receipt.md`. `reads_check.rs` maps Rust snake_case field/variant names back 1:1 to Rocq
camelCase names in `Step_reads_<Arm>`, refusing mismatches, collisions, or Rust keywords. `ultrastate_reads::ArmWalk`
remains untouched (Option A iterator lowering + `let mut r = s` / `at_mut` matches `ArmWalk` directly).

### D7. `UltraStep` lemma files and shared contract

Emit into `<dir>/lemmas/` using the tactics already defined in `rocq/step/Step.v` and `rocq/step/Cover.v`:

- `Names.v`: `Same` equality-test instances via `same_script`, `keys_<Arm>`, `matches_<Arm>`, `differ_<Arm>`, and
  `check_<Arm>`.
- `Step_reads_<Arm>.v`: `kept_or_same` per field and `out` equality via `reads_script` (with `LocalEventOK e` for local
  arms and `MessageOK m` with `e = of_message m` for arrival arms).
- `Step_closed.v`: `NodeOK (node (Step s e)) /\ Forall <T>OK (out (Step s e))` via `closed_script`.
- `Domain_read.v`: equivalence between read-side and full domain predicates via `domain_script`.
- `Step_index.v`: in-domain index obligations via `index_script`.
- `Cover_<Arm>.v`: `key_in` via `key_script`, and `cover1`/`cover2` via `cover1_script`/`cover2_script` over
  `Cases_<Arm>.cases_<Arm>`.

Where `rocq/core/hand/<File>.v` exists, keep its proof untouched and leave its statement equal to the generated one.

### D8. MVP scope boundary

Constants past `i32`, `Set` past 64 bits, `&mut` in-place steps, `Z.mul`/`Z.min`/`Z.max`, `option`, `prod`, and
`scripts/rocq_sizes.py` belong to Stage 5 so Stage 2 ships cleanly and unblocks Stages 3–4.

## What is shown, and how

| Statement | How |
|---|---|
| Generated core is `no_std`, has no `unsafe`, and allocates nothing | Enforced by `#![no_std]`, `#![forbid(unsafe_code)]`, zero normal deps in `Cargo.toml`, and `cargo check` |
| Every arm of emitted Rust `step` reads only fields in `Step_reads_<Arm>` | Checked by `ultrastate_reads::CoreSource` on `src/lib.rs` and its reachable library modules (excluding `src/bin/`); re-checked by Stage 2b's gate |
| Generated library helpers match Rocq edge semantics | `src/bin/check.rs` emits parity cases (all 31 functions, all 4 floored-div sign quadrants, zero divisors, `i64` edges; `1,177` reference count) into `Lib.v`; **Rocq** compares them via `vm_compute` in Stage 2b |
| `Assumptions` holds at `instance` sizes | Proved as `@Assumptions <instance>` (`Prop`) directly by pinned `rocq` before emitting any file |
| Generated Rust matches `Spec.v` for all typed nodes | NOT established by `rust_gen` alone; proved and checked by `add-rocq-core-gate-and-receipt` |
| `rust_gen` itself | **Not trusted** for proof transfer: Stage 2b's gate independently checks `UltraStep` lemmas and cases |

## Critical review

Evaluated against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Candid assessment / weakness surfaced | Resolution or accepted trade-off |
|---|---|---|
| Precision (Rocq edge semantics & function count) | Rust `/` and `%` truncate toward zero and panic on zero or overflow; even `rem_euclid` disagrees with Rocq floored `Z.modulo` when `b < 0`; `i32` intermediates can overflow `a + b` | Compute intermediates in `i64`, implement floored `Z.div`/`Z.modulo` across all four sign quadrants (plus `b == 0 -> (0, a)` and `i64::MIN / -1`), map all 31 named Rocq functions, and emit edge cases into `Lib.v` for Rocq to check |
| Accuracy (producer vs oracle, `Assumptions : Prop`, & `cover1`/`cover2`) | Rust cannot evaluate Rocq; `Assumptions` is a `Prop` (not `bool` for `vm_compute = true`); `lease`'s `Acquire` has `U = ∅` so `cover2` cannot pass | `src/bin/check.rs` emits `Lib.v`, `Init.v`, and `Cases_<Arm>.v` for **Rocq** to check; prove `@Assumptions <instance>` as a Rocq goal; emit `cover1` when no unread part has >= 2 values and `cover2` otherwise |
| Depth (Rocq 9.3.1 print grammar, chunking, filename collision, & sizing) | `Set Printing All` emits binary `Z`, `@` apps, and `match ... return`; `Cases_<Arm>.v` previously collided with `lemmas/Cover_<Arm>.v`; monolithic `88,858`-case files risk blowing `Caps::default()` | Pin flags with `ROCQPATH`/`COQPATH` scrubbed, parse binary `Z`/`@`/`match ... return` (refusing `match ... as` and `...`), separate `Cases_<Arm>.v` from `Cover_<Arm>.v`, chunk at <= 4,096 cases with 250,000 budget |
| Clarity (MVP vs `ARCHITECTURE.md` C6/C7 & `State` boundary) | `ARCHITECTURE.md` C6/C7 exceeds `rocq/README.md` MVP bounds; `paxos_single`'s `State` contains `Z * Z` (`prod`) and `-> Prop` | Keep Stage 2 strictly at `rocq/README.md` MVP bounds; walk only definitions reachable from the core root set (ignoring `State`/`Init`/`Take`/`Next`/properties); defer C6/C7 widening and `scripts/rocq_sizes.py` to Stage 5 |
| Breadth (hand-written vs TLA+-translated & `paxos_single` scope) | `paxos_single` does **not** use `tabulate`/`look`, `is_table`, `len`/`elt`/`nilb`, multi-element `out`, or `Z -> Z -> bool` (those live in `paxos_multi`/`vsr`) | Validate `lease` (standalone), `timers`, `counter`, and `paxos_single` (`mkConstants 3 1 1 false`), **and** add dedicated tests covering `is_table`/`tabulate`/`look`, `len`/`elt`/`nilb`, multi-element `out`, and `Z -> Z -> bool` (`[Set; n]`) |
| Logic (`ArmWalk`, `mkNode`/`upd`, bounded `list` `FILL`, & `src/bin/`) | `while` loops and literal `mkNode`/`upd` trip `ultrastate_reads::ArmWalk`; derived `PartialEq` compares trailing `list` slots; `CoreSourceGuard` forbids `std` | Use **Option A** iterator-chain lambdas, `let mut r = s` + `at_mut` (`PLACE`), and canonical `FILL` slots in bounded `list T`; keep `ultrastate_reads` untouched; exclude `src/bin/` from `CoreSource::parse` while `core_sha256` hashes all of `src/` |
| Fairness (`rust_gen` outside TCB) | A bug in `rust_gen` could still silently emit wrong code if trusted | Keep `rust_gen` untrusted; `add-rocq-core-gate-and-receipt` proves every `UltraStep` lemma and checks cases independently in Rocq |

## Risks / Trade-offs

- **Exact `lease` case/lemma count calibration:** `rocq/README.md` notes `88,858` cases (`Tick` 20,402 + `Acquire` 67,266 +
  `Release` 12 + `InitNode` 1 + `Lib.v` 1,177) and `18` lemmas for `lease`; if `Lib.v` edge coverage or packing differs
  slightly, keep output deterministic and verify exact measured counts when `add-rocq-core-gate-and-receipt` writes
  `core.receipt.md`.
- **Large generated `Step` on `paxos_single`:** `majb`/`choose`/iterator chains must keep zero allocation and stay
  accepted by `rustc` and `ultrastate_reads` without stack overflow.
- **Independent standalone manifest for `lease_core`:** `--manifest=standalone` keeps `lease_core` out of the root
  workspace `Cargo.toml` while requiring `cargo check --manifest-path ...` to succeed cleanly.
