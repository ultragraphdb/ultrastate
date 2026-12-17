# The code the TLA+ generator writes

How the Rust that the generator prints from a `TLA-core` specification looks, and why. The rules
come from the code generators of avionics (SCADE KCG, Vélus, Simulink Embedded Coder), from
NASA's Power of Ten, from the Safety-Critical Rust Coding Guidelines, and from this repository's
`../../../ULTRA_STYLE.md`, `TIGER_STYLE.md` and `AGENTS.md`. The second generator spike (`gen2`) follows
them; its output for the Synod priest is the crate `paxos_single` in
`examples/paxos/paxos_single/out/paxos_single`, and the measurements below are of that crate.

## What qualified generators do

- **SCADE KCG** generates C for DO-178C level A and is qualified as a development tool (DO-330,
  TQL-1). Its code uses static memory only: no dynamic allocation, no recursion, every loop bounded.
  Each operator becomes a context structure (`outC_<op>`) and two functions, one that resets the
  context and one that computes a cycle from inputs and context. Time and memory per cycle are
  bounded and known before the code runs.
- **Vélus** compiles Lustre through CompCert and proves in Coq that the generated code has the
  semantics of the source. A node becomes a class with its own memory and `reset` and `step`
  methods; the proof covers the whole chain, so no test of the output is needed for correctness.
- **Simulink Embedded Coder** targets MISRA C:2023, whose Directive 4.12 forbids dynamic memory.
  MathWorks publishes which rules the generated code meets and checks the rest with Polyspace on
  the output, which is the generated code verified rather than the generator trusted.
- **The Power of Ten** (Holzmann): simple control flow, no recursion, fixed loop bounds, no heap
  after initialisation, short functions, checked return values, restricted pointers, every
  warning on.
- **Rust for safety-critical code** (Safety-Critical Rust Coding Guidelines, Ferrocene): `no_std`
  and `core`, no `unsafe`, fixed-capacity collections instead of `alloc`, and lints that make
  every panic explicit.

KCG and Vélus earn trust in the generator: KCG by qualification, Vélus by proof. Ultrastate has
neither. It checks each output instead (translation validation): the generated cluster must have
the specification's successor set in every reachable state (T5 of the design). The rules below make
that output small, total and easy to read, so the check is cheap and a reviewer can follow it.

## The rules the generator follows

1. **`no_std`, no heap, no `unsafe`.** The crate is `#![no_std]` and `#![forbid(unsafe_code)]`,
   holds only fixed-size `Copy` values, and builds for `thumbv7em-none-eabihf`, which has no
   allocator.
2. **No implicit panic.** The crate denies `indexing_slicing`, `as_conversions` and
   `cast_possible_truncation` on top of the workspace's lint table. A function is read through
   `at`, which clamps its index; it is written through `get_mut`, so a key outside the domain
   leaves it unchanged, as TLA+'s `EXCEPT` does. `narrow` stores an `i32` in a field and `witness`
   takes a CHOOSE's result. Each fallback carries a `debug_assert!`, and T3's obligations prove it
   unreachable.
3. **Integers sized from their domains.** Fields store `Int`, the smallest signed type that holds
   every value of the model's integer domains (`i8` for the Synod model); expressions compute in
   `i32`. Sets are bitsets of the smallest unsigned type (`u8`). Sizing each field from its own
   domain (T4's interval sizing) is still open.
4. **A step is a pure function of copies.** `step(Node, Event) -> NodeOut` and `init_node(p)`
   take and return values: the context-and-cycle shape of KCG and Vélus, with the context passed
   in and returned. At most one message leaves per step (`NodeOut`'s `Option<Message>`).
5. **Private fields, read through getters.** A struct's fields are private (crate-visible across
   modules); each has a `#[must_use]` getter, and an integer field's getter returns `i32`, so the
   storage type stays internal. Every `Node` outside the crate therefore came from `init_node` or
   `step`.
6. **Nothing the model fixed stays a switch.** A boolean of the model is folded into the code: the
   deliberate bug's `Buggy = FALSE` disappears from the correct crate, and `Buggy = TRUE` prints the
   unguarded comparison. A constant operator with an integer value becomes a `pub const`
   (`NO_BALLOT`, `NO_DECREE`).
7. **Code a reviewer reads as written by hand.**
   - local names are fresh per function and reused across sibling scopes;
   - a LET argument that is a name or a literal is substituted instead of bound;
   - a call repeated on the function's own parameters is bound once with `let`;
   - a CHOOSE of the least witness over a domain `0..len` becomes a `find`;
   - a widened field compared with a widened field compares them as stored;
   - a variant without fields is a unit variant;
   - the output is formatted by `rustfmt`, and every item's doc names its line in the specification.
8. **No tables of values.** `Message::COUNT`, `m.index()` and `Message::from_index(i)` encode a
   message as a mixed-radix number over its fields' domains. `index` returns `None` for a value
   outside `Message`, and `from_index` is its inverse. They replace a 204-entry table.
9. **Every file says what made it.** Each file begins with the repository's license header and a
   generated-code header: the time, the generator, the parser's commit, the source as a path from
   the repository's root with its commit, the model's constants, and the SHA-256 of everything
   below the header (`Content:`). The generator formats its output in a staging folder and
   publishes it file by file:
   - a file on disk whose recorded hash and content both equal the new hash stays as it is,
     header and time included, so a regeneration that changes no code changes no file;
   - a file edited by hand no longer matches its recorded hash and is replaced;
   - a generated file the run no longer produces is removed;
   - a file under `src/` without the generated-code header stops the run before anything is
     written, so the generator never replaces or deletes a file it did not write.

   The crate is committed: the checks hold for this code, and a change to the specification or
   the generator shows as a diff of the Rust. The header's `Command:` line records the run, with
   paths from the repository's root, and `make check-generated` (`../../../scripts/check-generated.py`)
   checks the committed crates:
   - every file against its recorded hash, which needs only Python and catches a hand edit;
   - if `ULTRASTATE_GENERATOR` names the generator binary, a replay of the command into a
     temporary folder, compared file by file, which catches a change to the specification, the
     model or the generator that nobody regenerated for.

   The generator reads the model from the config `tla-rs` checks (`MCSynodCluster.cfg`, loaded
   with its root module `MCSynodCluster.tla`), so the crate's constants are the checked ones by
   construction. Generated values come in Rust's order of the type, not `tla-rs`'s: `tla-rs`
   orders strings by when they were interned, so its order changed with the modules a run loaded.
10. **One crate per name, one file or one module per type.** `--folder_out_name=<name>` writes
    the crate to `out/<name>/` and names it `<name>`: Cargo requires unique package names in a
    workspace, so each generated crate takes its own (`paxos_single` for the Synod priest). By
    default the crate is one `lib.rs`. With
    `--multiple_out_files` it takes the layout of `../../../AGENTS.md`:
    - `src/types/` holds one module per type. A type with getters or trait impls gets a folder,
      with its `From` impls in `<type>_from.rs` and `Message`'s index in `message_index.rs`;
    - `src/step/` holds `step` and one module per arm;
    - `src/operators.rs` holds the other operators, `src/constants.rs` the constants and
      `src/utils.rs` the helpers.

    Each file imports exactly the crate items it uses. `lib.rs` re-exports the public items, and a
    crate-internal item climbs only as far up as its users need. For the Synod priest that is 31
    files, the largest 132 lines.

## Measurements

The Synod cluster, 3 priests, ballots 0–1, decrees 0–1: 3,085,868 distinct states. Plain is the
exploration alone, on 8 threads; peak is the resident memory.

| | First spike | `gen2`, first version | `gen2`, final |
|---|---|---|---|
| Lines generated | 461 | 2,150 in one file | 946 in one file; 1,495 in 31 files with headers |
| Node / Event / Message / NodeOut | 152 / 48 / 48 / 200 B | 19 / 6 / 6 / 25 B | 19 / 6 / 6 / 25 B |
| Plain, 3 runs | 2.08 s, 601–649 MB | 2.56–2.58 s, 135–145 MB | 1.53–1.56 s, 135–145 MB |
| `step` against `Step`, 86,256 pairs | — | 10.3 s, 0 disagreements | 9.3 s, 0 disagreements |
| Successor sets against `tla-rs` | — | 341 s, 0 disagreements | 301 s, 176 MB, 0 disagreements |

All three columns use `ultrastate_sweep` at `0e3d247`. Every run reached 3,085,868 states and
15,662,382 steps plus the initial state, as `tla-rs` does, at depth 58. In the final crate's
successor check each side has 15,662,381 edges.

- **What made the final version faster:** binding `MaxVoteBal(s)` once and turning the
  least-witness CHOOSE into a `find` took `MaxVoteDec` from O(N³) to O(N). The cluster also walks
  the network's set bits instead of all 204 messages.
- **The buggy controls** were generated from `Buggy = TRUE` and checked against the correct
  specification. `step` against `Step` stopped at 2,000,000 states with 198 disagreements among
  52,546 pairs. The successor-set check stopped at 20,000 states with 20 disagreeing states:
  105,019 edges in the Rust cluster against 104,999 in the specification.
- **Both layouts** pass `cargo clippy -D warnings` under the workspace's lint table, and the crate
  builds for `thumbv7em-none-eabihf`.

## Open

- **Field-wise integer sizing** (T4): one `Int` for all fields today.
- **LET as `let` in general**: the generator inlines a LET at every use and binds only repeated
  calls on the function's parameters; binding every LET at its position needs the resolver to keep
  the LET's place in the tree.
- **Constant operators of record type** (`NoVote`) stay functions; a `const` needs a struct literal
  with stored field types.
- **Enum fields are public**, as Rust requires, so a caller can build an event outside `Event`;
  `step` stays total on it, but only T3's domain covers its result.
- **The crate's extra lints** (`indexing_slicing`, `as_conversions`) are crate attributes. Ultra
  Style keeps one lint table for the workspace; they move there once the other crates comply.
- **`make check-generated` in CI**: the regeneration needs the generator binary, which lives
  outside the repository until the generator becomes a crate; until then CI runs only the hash
  check.
- **The generator itself** is a spike: one 1,800-line file in the scratchpad. It becomes a crate
  under the openspec change `add-tla-generation`.

## Sources

- Ansys, [*Efficient Development of Safe Avionics Software with DO-178C Objectives Using SCADE
  Suite*](https://www.Ansys.com/content/dam/content-creators/creative/source-files/assets-for-mvp/products/embedded/aeronautics-handbook-do-178c-scade-suite.pdf),
  and [the forum summary](https://innovationspace.ansys.com/knowledge/forums/topic/efficient-development-of-safe-avionics-software-with-do-178c-objectives-using-scade-suite/)
- Ansys, [*Generating efficient code from a Swan model*](https://innovationspace.ansys.com/knowledge/forums/topic/generating-efficient-code-from-a-swan-model/)
- [arXiv 2209.11138](https://arxiv.org/pdf/2209.11138)
- G. Berry, [Collège de France lecture, 23 April 2013](https://www.college-de-france.fr/media/gerard-berry/UPL9185028255611736393_BP_CollegeDeFrance_23_avril_2013.pdf)
- [TASE 2017 paper on SCADE](https://www.di.ens.fr/~pouzet/bib/tase17.pdf) (Pouzet et al.)
- A. Chapoutot, [ENSTA lecture slides on Scade 6 generated code](https://perso.ensta-paris.fr/~chapoutot/teaching/rob301/slides/lecture4.pdf)
- Vélus: [PLDI 2017](https://www.di.ens.fr/~pouzet/bib/pldi2017.pdf),
  [POPL 2020](https://www.di.ens.fr/~pouzet/bib/popl20.pdf),
  [EMSOFT 2023](https://www.di.ens.fr/~pouzet/bib/emsoft23a.pdf),
  [LICS 2025 preprint](https://www.ti.inf.uni-due.de/misc/lics2025/preprints/Bourke-Jeanmaire-Pouzet.pdf)
- [*Trustworthy Runtime Verification via Bisimulation*](https://arxiv.org/pdf/2607.01363)
- MathWorks, [MISRA C:2023 compliance tables for Embedded Coder](https://www.mathworks.com/help/ecoder/ug/misra-c2023-compliance-information-summary-tables.html)
  and [developing a model that complies with MISRA](https://www.mathworks.com/help/ecoder/ug/develop-a-model-that-complies-with-the-misra-standard.html)
- G. Holzmann, [*The Power of Ten*](https://www.cs.otago.ac.nz/cosc345/resources/nasa-10-rules.pdf),
  and [its summary](https://en.wikipedia.org/wiki/The_Power_of_10:_Rules_for_Developing_Safety-Critical_Code)
- [Safety-Critical Rust Coding Guidelines](https://rustfoundation.github.io/safety-critical-rust-coding-guidelines)
- [Ferrocene](https://www.github.com/ferrocene/ferrocene)
- Rust blog, [*What does it take to ship Rust in safety-critical?*](https://blog.rust-lang.org/2026/01/14/what-does-it-take-to-ship-rust-in-safety-critical)
- Rust Cookbook, [safety-critical recipes](https://rust-lang-nursery.github.io/rust-cookbook/safety_critical.html)
- This repository: `../../../ULTRA_STYLE.md`, `TIGER_STYLE.md`, `AGENTS.md`
