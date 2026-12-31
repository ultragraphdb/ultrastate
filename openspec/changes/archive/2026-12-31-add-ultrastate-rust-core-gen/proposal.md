## Why

After Stage 1 (`complete-rocq-exec-and-hand-gate`), both TLA+-translated and hand-written specifications have proved
Rocq specifications (`Spec.v`) and executable forms (`Exec.v`), and `rocq/step/{Step.v, Cover.v}` (`UltraStep`) is
already staged in the repository. What is still missing is the Rocq-to-Rust generator (`rust_gen`) that turns any
accepted `Spec.v` into a `no_std`, zero-allocation, `#![forbid(unsafe_code)]` Rust core, its single-crate check binary,
and its `UltraStep` lemma files.

Building `rust_gen` as a standalone crate (`crates/ultrastate_rust`) closes the generation half of Stage 2 while keeping
its MVP bounds aligned with `rocq/README.md` (constants <= `i32`, `Set` <= 64 bits, owned `step(Node, Event)`, single
`instance`, no `option`/`prod`/`Z.max`/`Z.mul`). Widening for 64-bit/unsigned sizing, `&mut` in-place steps, sets > 64,
and `scripts/rocq_sizes.py` stays deferred to Stage 5.

## What Changes

- **New workspace crate `crates/ultrastate_rust` (library + `rust_gen` binary):**
  - Zero `tla-tools-*` dependency; reuses `ultrastate_reads` to verify emitted read sets.
  - **`core.txt` parser:** reads `crate <name>` and `instance mkConstants <args...>` (single `instance` line) and
    passes over Stage 3/4 cluster directives (`cluster`, `set`, `search`, `covered`, `still`, `restart`).
  - **Rocq-printed frontend:** invokes pinned `rocq` (`rocq-version`) with `Set Printing All`, `Set Printing Fully Qualified`,
    `Set Printing Depth 100000`, `Set Printing Width 10000`, `ROCQPATH`/`COQPATH` scrubbed, and `-Q <lib> UltraState`
    to print `Spec.v` (or `out/Spec.v`) and every definition transitively reachable from the core root set — ignoring
    `State`, `Init`, `Take`, `Next`, and safety properties (so `Z * Z` in `paxos_single`'s `State` is untouched) and
    never parsing raw `.v` source text. Parses binary `Z0`/`Zpos`/`Zneg`/`xI`/`xO`/`xH`, `@` applications, and
    non-dependent `match ... return` (emitted for every `if`/`match` under `Set Printing All`). Handles section `Let`
    and type ascriptions `(t : T)`; refuses section `Variable` (extra `Step` parameter), dependent `match ... as`, and
    `...`-truncated output; verifies `@Assumptions <instance>` (`Prop`, not `bool`) by proving a Rocq goal
    (`unfold ...; cbn; repeat split; try reflexivity; try discriminate; lia`).
  - **Shape, domain, and refusal validation:** enforces all required `Spec.v` items (`Constants`, `Node`, `Event`,
    `NodeOut`, `NodeOK`, `EventOK` or `LocalEventOK` + `MessageOK` + `of_message`, `<T>OK`, `InitNode`, `Step`,
    `Assumptions`), maps arrival constructor domains from `MessageOK` through `of_message`, unfolds helper predicates,
    handles all 10 domain conjunct forms from `rocq/README.md` (including `lo != 0` offset shifting and
    `forall x, f x = true -> Member n x`), infers 1-parameter `InitNode (p : Z)` domain from the field initialized to
    `p`, infers max `out` length through helpers (`max` across branches, sum across `++`, `max(0, hi - lo + 1)` across
    `map f (zr lo hi)` / `members n`), and refuses unsized fields, duplicate domains, unrecognized conjuncts,
    post-conversion name collisions or Rust keywords, and all 11 unsupported Rocq forms with exact diagnostics naming
    the offending definition.
  - **Deterministic Rust core emitter:** writes `<folder>/out/<crate>/src/lib.rs` (and its library submodules;
    `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocation, zero `[dependencies]`, obeying `CoreSourceGuard` by
    construction: no inline `mod foo { ... }`, no `use core::`/`std::`/`alloc::`, no manual `impl PartialEq`/`Default`,
    and `step(s, e)` as a single guardless `match e`) with crate-private fields, `try_new` (returning `None` outside
    the domain), getters, fieldless enums, payload-enum wrapper structs with checked constructors, narrowest signed
    `Int` with **`i64` intermediate arithmetic**, `[T; n]`, `Set` (<= 64 bits, offset-shifted when `lo != 0`),
    fixed-array bounded `list` maintaining canonical `FILL` in unused slots `items[len..N]` for derived `PartialEq`,
    `Option<T>` when max `out` length <= 1, `let mut r = s; r.<changed> = ...; r` for `mkNode` updates and `at_mut`
    (`PLACE`) for `upd (f s) k v`, **iterator-chain lambda lowering** (`.iter().copied().any/all/find/filter/fold`,
    `array.map`, bounded-list `.fold(Seq::EMPTY, |acc, x| acc.push(...))`) keeping `ultrastate_reads::ArmWalk`
    untouched, and all 31 named Rocq functions (`4` Bool + `7` `Z` + `8` `List` + `12` `rocq/lib/` helpers) matching
    Rocq edge semantics (floored `Z.div`/`Z.modulo` across all four sign quadrants, `a / 0 = 0`, `a mod 0 = a`,
    `i64::MIN / -1` guard, `choose` default `0`, out-of-range `elt`/`look` default).
  - **Single-crate check binary emitter:** places the check binary in `<folder>/out/<crate>/src/bin/check.rs` (using
    only built-in `std`, zero external `[dependencies]`, no separate `<crate>_check` crate). Rust cannot evaluate Rocq:
    `src/bin/check.rs` evaluates the Rust helpers (covering all 31 functions, all four floored-division sign
    quadrants, zero divisors, `i64` edges, `Set` edges, and out-of-range `choose`/`elt`/`look`; `1,177` reference
    count), `init_node`, and `step` (**1 case per key (`cover1`)** when no unread part has cardinality >= 2, and
    **2 differing fillings per key (`cover2`)** when at least one unread part has >= 2 values) and writes chunked Rocq
    `.v` case files (`Lib.v`, `Init.v`, and per-arm **`Cases_<Arm>.v`**, distinct from `lemmas/Cover_<Arm>.v`)
    encoding Rust inputs and outputs as Gallina terms so **Rocq** (`vm_compute` + `cover1`/`cover2`) acts as the
    oracle. Enforces an explicit per-arm case-count budget (default `250,000` cases).
  - **Read-set enforcement:** runs `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable
    library modules (never `src/bin/`), maps Rust snake_case field/variant names back 1:1 to Rocq camelCase names in
    `Step_reads_<Arm>`, and refuses generation if any arm of Rust `step` reads a field outside `Step_reads_<Arm>`.
    `core_sha256` continues hashing `Cargo.toml`, all of `src/` (including `src/bin/check.rs`), and `tests/`.
    `ultrastate_reads::ArmWalk` remains unchanged.
  - **`UltraStep` lemma emitter:** `rust_gen --files=<dir> <folder>/rocq` writes `Names.v`, `Step_reads_<Arm>.v`,
    `Step_closed.v`, `Domain_read.v`, `Step_index.v`, and `Cover_<Arm>.v` targeting the already-staged
    `rocq/step/{Step.v, Cover.v}`, honoring hand proofs in `rocq/core/hand/<File>.v` under the generated statements.
  - **CLI modes:** `rust_gen <folder>/rocq`, `rust_gen --check <folder>/rocq`, `rust_gen --files=<dir> <folder>/rocq`,
    `--manifest=standalone`, and optional `--root <dir>` / `--library <dir>`.
- **Reference committed target:**
  - Commit `conformance/fixtures/rocq/lease/rocq/core.txt` (`crate lease_core`, `instance mkConstants 2 10 3 100`) and
    generated `conformance/fixtures/rocq/lease/out/lease_core` with `--manifest=standalone` (not added to root
    `Cargo.toml` workspace; `Int = i8`, `out = Option<Grant>`).
  - Validate generation and compilation against `timers`, `counter`, and `examples/paxos/paxos_single`
    (`mkConstants 3 1 1 false`), plus tests covering `is_table`/`tabulate`/`look`, `len`/`elt`/`nilb`, multi-element
    `out` (`len > 1`), and `Z -> Z -> bool` (`[Set; n]`).

Not in this change:

- `--core` gate, `rocq/core.receipt.md`, `conformance/refused/rust.txt`, and `stale --targets cores` (next change:
  `add-rocq-core-gate-and-receipt`).
- Stage 5 widening (`ARCHITECTURE.md` `C6`/`C7`: 64-bit/unsigned `Int`, `&mut` in-place steps, sets > 64, `Z.mul`,
  `Z.min`, `Z.max`, `option`, `prod`, and `scripts/rocq_sizes.py`).
- Covering search lemmas, `states/`, and `<name>_node` generation (Stages 3–4).

## Capabilities

### New Capabilities

- `rocq_rust_core`: generating `no_std`, zero-allocation Rust cores, single-crate check binaries, and `UltraStep`
  lemma files directly from Rocq-printed specifications.

## Impact

- `Cargo.toml`: adds `crates/ultrastate_rust` to workspace members.
- `crates/ultrastate_rust`: new crate (library + `rust_gen` binary) with mirrored `tests/`.
- `crates/ultrastate_reads`: untouched (iterator-chain lambda lowering and `let mut r = s` / `at_mut` updates match
  `ArmWalk` directly; zero TCB widening).
- `conformance/fixtures/rocq/lease/rocq/core.txt` and standalone `conformance/fixtures/rocq/lease/out/lease_core/`.
