# Receipts and proof records in another repository

A check of a generated crate runs for hours and a TLAPS proof for minutes, so UltraState runs
neither again while nothing it rests on changed. A receipt or a proof record names each file it
rests on by its SHA-256 and ends in a line `Content: <sha256>` over the text above it. Comparing
these hashes with the checkout tells which checks and proofs are due, without running any of them.

The binary `ultrastate_receipts` does this comparison and writes the records. UltraState's
`make check-receipts` and `scripts/proof-gate.py` call it, and another repository can install it
from a pinned commit and run it on its own checkout with `--root`.

[Generating a component in another repository](another_repository.md) shows the steps before it.

## Installing it

```sh
cargo install --locked --git https://github.com/ultragraphdb/ultrastate \
    --rev <commit> ultrastate_receipts
```

Pin the commit as you pin tla-rs: a newer binary may read a record differently, so the
repositories that share records should run the same one. The crate depends on `sha2` and the
internal pure-Rust AST checker `ultrastate_reads` (zero `tla-tools-*`), and builds in seconds.

## What the root holds

`--root` names the repository's root. Without it, the root is the nearest folder at or above the
current one that holds a folder `conformance`. Paths on the command line start at the current
folder.

| File                              | What the binary reads from it                                                                                           |
|-----------------------------------|-------------------------------------------------------------------------------------------------------------------------|
| `conformance/receipts.tsv`        | the receipts it compares: tab-separated columns `file`, `write`, `verify`, `push`, one line per receipt                 |
| `makefile`                        | the targets the list names, each of which must exist                                                                    |
| `<example>/config.path`           | one per specification: the folders `spec`, `config`, `lib`, `paper` and `out`, from the file's own folder               |
| `conformance/refused/checks.txt`  | the errors the checks refuse; a crate's receipt names its SHA-256                                                       |
| `conformance/refused/proofs.txt`  | the errors the proof gate refuses; a proof record names its SHA-256                                                     |
| `conformance/refused/rocq.txt`    | the errors the Rocq gate refuses; a Rocq proof record names its SHA-256                                                |
| `conformance/refused/rust.txt`    | the errors the Rocq core gate refuses; a Rocq core receipt names its SHA-256                                           |
| `conformance/refused/cluster.txt` | the errors the Rocq cluster gate refuses; a Rocq cluster receipt names its SHA-256                                     |
| `rocq-version`                    | the version of Rocq, on one line                                                                                       |
| `rocq-axioms.txt`                 | the axioms a Rocq proof, core, or cluster may rest on; each record names its SHA-256                                   |
| `rocq/lib/`                       | the shared `UltraState` Rocq library, unless `--library` names another folder                                          |
| `rocq/step/`                      | the shared `UltraStep` Rocq library for core and cluster receipts (or sibling `step/` beside `--library`)              |
| `rocq/cluster/`                   | the shared `UltraCluster` Rocq library for cluster receipts (or sibling `cluster/` beside `--library`)                 |
| `conformance/pins`                | the commits of the tools, one line `tla-rs = <commit>` and one `tlapm = <commit>`                                       |
| `Cargo.toml`                      | without `conformance/pins`, the tla-rs commit, from its lines `tla-tools-<name> = { ..., rev = "<commit>" }`, which must name one commit |
| `scripts/proof-gate.py`           | without `conformance/pins`, the tlapm commit, from its line `TLAPM_REV = "<commit>"`                                    |

The Rocq entries are read only for a Rocq proof record (`rust.txt` and `rocq/step/` for core and cluster receipts; `cluster.txt` and `rocq/cluster/` for cluster receipts). The tlapm commit is read only for a specification with a folder `proof/`. UltraState has no
`conformance/pins`; another repository writes its own from the UltraState checkout it uses, with
`ultrastate_receipts pins --root <ultrastate> > conformance/pins`, and copies the two lists of
refused errors from there.

In the list, `write` is the make target that writes the receipt again and `verify` the one that
checks it against a current receipt, or `-`. The column `push` is `fails` for the receipt of a
committed crate and `reports` for any other: a stale receipt of the first kind fails the check, of
the second it is only reported.

A receipt the root lacks a pin for is reported stale with the reason; the comparison goes on.

## The commands

| Command                                    | Does                                                                                         |
|--------------------------------------------|----------------------------------------------------------------------------------------------|
| `check`                                    | prints the status of every receipt and proof record and what differs; exits 1 on a failure   |
| `stale [--targets stale\|all\|proofs\|rocq\|cores\|clusters]` | prints one line of JSON, `[{"name", "target", "file"}, ...]`, for a workflow's matrix        |
| `stale --rows`                             | prints each scheduled row without a current entry in the receipt of the scheduled models     |
| `adopt FOLDER`                             | takes over each receipt or record kept in FOLDER that is current where the checkout's is not, and a receipt of the scheduled models with fewer stale rows |
| `status FILE`                              | prints the status of one receipt or record, then one line for each problem                   |
| `write proof EXAMPLE [--module NAME]... [--print]` | seals the proof record of EXAMPLE from the text on standard input                            |
| `write named FILE SOURCE...`               | seals FILE, or standard output for `-`, from the text on standard input                      |
| `seal FILE`                                | seals the text on standard input as it is into FILE, or standard output for `-`              |
| `names model EXAMPLE CONFIG [--core NAME=PATH]` | prints the named lines of a receipt or exploration of the model CONFIG of EXAMPLE        |
| `names scheduled`                          | prints the named lines of the receipt of the scheduled models: those above the entries, then for each scheduled row `## <id>` and its entry's, or `! <why>` |
| `names rocq FOLDER`                        | prints the named lines of what the comparison of the translation in FOLDER is computed from  |
| `gate [FOLDER]... [--only NAME...]`        | proves in Rocq what the record of each FOLDER, or of every Rocq proof, does not know, and records it; see [The Rocq gate](#the-rocq-gate) |
| `gate --self-test`                         | shows that the gate refuses the errors listed in `conformance/refused/rocq.txt`              |
| `gate --core FOLDER --files DIR [--rustc PROG]` | verifies the generated Rust core of FOLDER against `Spec.v` and writes `rocq/core.receipt.md` |
| `gate --core --self-test`                  | shows that the core gate refuses the errors listed in `conformance/refused/rust.txt`         |
| `gate --covering FOLDER --files DIR`       | verifies `UltraCluster` covering lemmas for FOLDER (no receipt written)                      |
| `gate --covering --self-test`              | runs covering self-test cases from `conformance/refused/cluster.txt`                         |
| `gate --states FOLDER --files DIR [--explorer PROG \| --cargo PROG]` | verifies kept exploration states for FOLDER in Rocq (no receipt written) |
| `gate --states --self-test`                | runs state-comparison self-test cases from `conformance/refused/cluster.txt`                 |
| `gate --cluster FOLDER --files DIR [--cargo PROG]` | verifies covering lemmas (if declared) and kept states, writing `rocq/cluster.receipt.md` |
| `gate --cluster --self-test`               | runs cluster and read-back self-test cases from `conformance/refused/cluster.txt`            |
| `pins [NAME]...`                           | prints the commits the root pins, as `conformance/pins` holds them; those of NAME alone when given |

`check`, `stale`, `status`, `names rocq` and `gate` take `--library DIR`, the folder of the shared
Rocq library.

A status is `current`, `edited` (the last line does not hold the SHA-256 of the text), `stale`
(a file it names differs, is gone, or a file it should name is not named), `missing`, `unchecked`
(a `proof/` without a record) or `none` (no `proof/`). `status` gives the last two for `rocq/` too;
`check` leaves out a `rocq/` without a record.

`check` exits 1 when a receipt or record was edited, a receipt marked `fails` is stale or missing,
a proof record of either kind is stale, or the list leaves out a receipt or a committed crate or marks one
wrongly. `stale --targets stale` names the writing target of each receipt that is not current,
`--targets all` every receipt, by its verifying target where it is current,
`--targets proofs` each TLAPS proof record that is edited or stale, `--targets rocq` each Rocq
proof record, `--targets cores` each Rocq core receipt, and `--targets clusters` each Rocq cluster receipt (all with target `check-rocq-proofs`). Every command exits 1 on an error
it cannot report, such as an unreadable list, and 2 on a command line it does not take. `gate`
exits 0 when all is proved, 1 when something is not, and 2 when it could not run.

## Writing a record

The writer of a record keeps its prose; the binary adds the named lines and seals the text. The
text on standard input holds one whole line `{sources}`, which the binary replaces with one line
`` - <Kind> `<name>`: `<value>` `` per source, in order, before it appends the line `Content:`.

`write named` takes the sources on its command line:

| Source                     | Names                                                       |
|----------------------------|-------------------------------------------------------------|
| `--file KIND:NAME=PATH`    | the SHA-256 of the file at PATH                             |
| `--core NAME=PATH`         | the hash of the generated crate's core in the folder PATH   |
| `--value KIND:NAME=VALUE`  | VALUE as given                                              |
| `--text KIND:NAME=TEXT`    | the SHA-256 of TEXT                                         |
| `--pin NAME`               | the commit the root pins of `tla-rs` or `tlapm`             |

A KIND is `Configuration`, `Module`, `Core`, `Proof`, `Library`, `Row`, `Version`, `Axioms` or
`Refused errors`.
The core hash leaves out each file's leading comment and blank lines, so that a regenerated header
does not change it. A file is written whole or not at all: the binary writes `<file>.partial` and renames it.

`write proof` finds what the proofs rest on by itself: each `.tla` and `.cfg` file of `proof/` and
its `assumptions.txt`, the modules of the specification that `--module` names (found in `proof/`,
then `spec`, then `lib`), both pins and the list of refused proof errors. With `--print` it prints
the record instead of writing `proof/proof.receipt.md`.

```sh
printf '# Receipt of `m`\n\n{sources}\n' | ultrastate_receipts write named model/out/m.receipt.md \
    --file Configuration:M.cfg=model/spec/M.cfg --file Module:M.tla=model/spec/M.tla \
    --core m=model/out/m --pin tla-rs \
    --file 'Refused errors:conformance/refused/checks.txt=conformance/refused/checks.txt'
ultrastate_receipts check
```

## The record of a Rocq proof

A Rocq proof lies in a folder `rocq/`, beside a specification's `spec/` and `proof/`, and its record
is `rocq/rocq.receipt.md`. The command `gate` writes it, again after each claim that Rocq accepts. The section `## Claims` holds one line for each thing Rocq accepted,
the comparison first, the lemmas by name, the theorem last:

```text
- Comparison of 3 `InitNode`, 1200 `Step`: Configuration `MCToy.cfg`; Module `Lib.tla`, `Toy.tla`; Proof `ToyInvariant.tla`, `out/Exec.v`, `out/Spec.v`, `proof.txt`
- Lemma `A_Tick` by `out/attempt1/A_Tick.v`: Proof `out/Spec.v`, `out/Tactic.v`, `out/inv/A.v`
- Theorem `safety` by `out/Safety.v`: Proof `out/Spec.v`, `out/Tactic.v`, `out/attempt1/A_Tick.v`, `out/inv/A.v`
```

The files a claim rests on follow the colon, by kind; the file after `by` counts among them.
A lemma and the theorem name every file they require, directly or through another. The section
`## Sources` gives each file's SHA-256 once, as named lines:

| Kind             | Name                                              | Counts for                                             |
|------------------|---------------------------------------------------|--------------------------------------------------------|
| `Configuration`  | a file of the folder `config`                     | the comparison                                         |
| `Module`         | a module of the specification, found in `rocq/`, then as for a model | the comparison                      |
| `Proof`          | a file, by its path in `rocq/`                    | the claims that name it                                |
| `Library`        | each `.v` file of the shared library, by its path there | every claim                                      |
| `Version`        | `rocq`                                            | every claim                                            |
| `Version`        | `tla-rs`                                          | the comparison                                         |
| `Axioms`         | `rocq-axioms.txt`                                 | every claim                                            |
| `Refused errors` | `conformance/refused/rocq.txt`                    | every claim                                            |

A claim is known while everything that counts for it is as the record names it, and no library file
was added. The record is current while all its claims are known and one of them is the comparison.
Without the theorem it can be current, and says `not proved`. Without a library, or without one of
the files in the root that count for every claim, it is stale with that reason.

A line `source rocq` in `rocq/proof.txt` declares that the specification is the Rocq text. The
record then says that no TLA+ specification was compared, holds no comparison and names no
`tla-rs`; its theorem also rests on `proof.txt`, and on `Witness.v`, which shows that some constants
satisfy the assumptions and that a state other than an initial one is reachable. A folder that says so is refused
where it, or the `spec/` beside it, holds a `.tla` file.

Two `.v` files of one name below `rocq/`, or one named like a library file, are refused, as Rocq
could then read another file than the record names. Only the files that may prove one lemma share a
name: those directly in `hand/` and in each `out/attempt<n>/`.

## The Rocq gate

`gate` decides the claims of a proof: each lemma, the theorem and, for a translated specification,
the comparison. It skips what the record knows, and starts no program where that is everything.
Otherwise it copies the files into the build folder, compiles them there in the order `rocq dep`
gives, and writes nothing beside a source but the record.

For each claim the gate writes a file of its own, which states what the claim says and proves it by
the proof's file. Rocq refuses it where the two differ. `Print Assumptions` at its end shows what the
proof rests on: only a proof without axioms, or with those of `rocq-axioms.txt` alone, is recorded.

| Outcome                  | Meaning                                                                               |
|--------------------------|---------------------------------------------------------------------------------------|
| `known`                  | the record holds it, and nothing it rests on changed                                  |
| `proved`                 | Rocq accepted it, and the record holds it now                                         |
| `refused`                | Rocq refused a file, or the file proves something else than the gate states           |
| `open`                   | it rests on an unfinished proof or an axiom that is not listed                        |
| `memory cap`, `time cap` | a run passed its cap: whether the claim holds is unknown                              |
| `not tried`              | something it needs was not accepted or is missing, or the cases are not of this specification |

A lemma's files in `out/attempt<n>/` are tried in the order of their numbers up to the first that is
accepted; one in `hand/` takes their place.

| Option          | Gives                                                              | Without it                |
|-----------------|--------------------------------------------------------------------|---------------------------|
| `--only NAME...` | the claims to decide: lemmas, `theorem` or `comparison`; comes last | every claim               |
| `--build DIR`   | the build folder                                                   | `target/rocq` of the root |
| `--cases DIR`   | the cases of the comparison, for one FOLDER                        | `cases/` in the proof's build folder |
| `--rocq PROG`   | the program                                                        | `rocq` of the `PATH`      |
| `--jobs N`      | how many runs at a time                                            | half the cores            |
| `--memory-mb N`, `--seconds N` | the caps of each run                                | 4096 MB, 300 s            |

`rocq --version` must give the version in `rocq-version`, and the root's `conformance/refused/rocq.txt`
must be the one with which the gate was built. Else it exits 2 before it compiles anything.

The gate does not run `rocq_gen`. The folder of the cases must hold those that `rocq_gen --cases`
writes and, in `sources.txt`, what `names rocq` printed before. `scripts/rocq-gate.sh` runs these
steps in order.

## The receipt and gate of a Rust core

A generated Rust core paired with a Rocq specification carries `rocq/core.txt` (`crate <name>` and
one `instance <expr>` line) and is sealed by `rocq/core.receipt.md`. The receipt records `Crate`,
`Instance`, `Cases` (the sum of Rocq-evaluated `Lib.lib_case_count`, `length Init.init_cases`, and
each `Cases_<Arm>.cases_<Arm>_count`), `Lemmas` (the count of verified lemma statements across gate
probes, counting each lemma in `Domain_read.v` and `Step_index.v` individually), and the
SHA-256 of the core crate (`core_sha256`), `rocq-version`, `rocq/core.txt`, `Spec.v` (or
`out/Spec.v`), `rocq-axioms.txt`, `conformance/refused/rust.txt`, every `.v` file under
`rocq/core/hand/`, and every `.v` file under `rocq/lib/` and `rocq/step/`. `check` reports a core
receipt stale if any sealed input changes, if `<crate>/build.rs` or `build = ...` in `Cargo.toml`
appears after sealing, or while its sibling `rocq/rocq.receipt.md` is not current. `check`
discovers existing `rocq/core.receipt.md` files only and never requires them in
`conformance/receipts.tsv`.

`gate --core FOLDER --files DIR [--rustc PROG]` skips all work when `rocq/core.receipt.md` is
current, refuses to run while `rocq/rocq.receipt.md` is not current, refuses a second `instance`
line in `rocq/core.txt`, and refuses `--only` and `--cases`. It reads pre-generated lemma files
from `DIR/lemmas/` (never invoking `rust_gen` or `rust_gen --check`) and applies overrides from
`rocq/core/hand/` while enforcing the generated lemma statements as contracts. Before running
`rustc`, it audits `Cargo.toml` and the crate root: non-optional, dev, build, `[target.*]`,
`[patch.*]`, and `[replace]` dependencies, `build.rs` / `build = ...`, `proc-macro = true`, and
non-standard `[lib]`/`[[bin]]` paths (requiring default `src/lib.rs` and exactly one of `src/bin/check.rs` or `src/bin/check/main.rs`) are forbidden; at most optional `ultrastate_sweep` gated
strictly behind `[features] explore` is allowed (`workspace = true`, a `path` resolving canonically to `<library_parent>/crates/ultrastate_sweep`, or `git = "https://github.com/ultragraphdb/ultrastate.git"` paired with a 40-hex `rev`; never enabled during the core check).

The gate then compiles `src/lib.rs` and the check binary (`src/bin/check.rs` or `src/bin/check/main.rs`) into `--build` in two `rustc` steps
with `-O -C overflow-checks=on`, runs `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs`
and reachable library modules (requiring `#![forbid(unsafe_code)]`, bijective
`snake_case`/`PascalCase` to `camelCase` mapping, and `rust_reads(Arm) ⊆ Step_reads_<Arm>`), runs
the compiled `check` binary under `Caps` to emit `Lib.v`, `Init.v`, and `Cases_<Arm>.v` (plus optional sharded `Cases_<Arm>_<digits>.v` files compiled in parallel), prints
`Spec.v` declarations via pinned `rocq`, and compiles gate-owned probes at `core.txt`'s exact
`instance` proving `@Proof.Spec.Assumptions`, `Names` soundness, `Step_closed`, `Domain_read`,
`Step_index`, `Step_reads_<Arm>`, `Lib`, `Init`, `Cases_<Arm>`, and `Cover_<Arm>` (`cover1` or
`cover2`), checking `Print Assumptions` against `rocq-axioms.txt`.

`gate --core --self-test` verifies that `conformance/fixtures/rocq/lease` passes (using pre-generated
`conformance/fixtures/core/lease/lemmas/`) and that all 11 planted-error fixtures under
`conformance/fixtures/core/` fail with the exact claim and outcome listed in
`conformance/refused/rust.txt` (and the diagnostic substring in `CORE_CASES`). `scripts/rocq-gate.sh` builds `ultrastate_rust` (honoring `ULTRASTATE_RUST_GEN`), runs all five self-tests under `--self-test`, generates files with
`rust_gen --lemmas-only --files=target/rocq/<folder>/core` (at most once per folder per run), and runs `gate --core --files` and (for cluster specs) `gate --cluster --files`;
without folders it queries `stale --targets rocq`, `stale --targets cores`, and `stale --targets clusters`,
deduplicating folders already handled with their specification or core.

## The receipt and gate of a cluster

A cluster specification declares `cluster <Name>` (and optionally `set <Var>`, `search full | covering`,
`covered <Property>`, and `still proved | still computed`) in `rocq/core.txt`, and is sealed by
`rocq/cluster.receipt.md`. The receipt records `Search`, `Crate`, `Instance`, `StatesKept`, `StateFiles`,
`Successors`, `Sweep` (without elapsed wall-time), `Conditions`, the status of each property in `proof.txt`
(`explored`, `covered by <Lemma>`, `not covered`, or `not explored`), `rocq-version`, and the SHA-256 of
`rocq/core.txt`, `rocq/proof.txt`, `Spec.v`/`out/Spec.v`, `Exec.v`/`out/Exec.v`, every `.v` under
`rocq/cluster/hand/`, every `.v` under `rocq/lib/`, `rocq/step/`, and `rocq/cluster/`, `core_sha256` (with
`<crate>/build.rs` and `build = ...` absence checks), `rocq-axioms.txt`, and `conformance/refused/cluster.txt`,
sealed with `Content: <sha256>`. `check` discovers existing `rocq/cluster.receipt.md` files only and reports a
cluster receipt stale when any sealed input changes or while its sibling `rocq/core.receipt.md` is not current.

`gate --covering FOLDER --files DIR` verifies `UltraCluster` covering lemmas (`Covers`, `Covers_refl`,
`Covers_trans`, `Next_covers`, `Still`, and `<Property>_covered`) against gate-owned definitions without writing
a receipt. `gate --states FOLDER --files DIR [--explorer PROG | --cargo PROG]` checks `states/` hygiene,
summed counts, zero violated properties, and gate-owned `Text`, `Start`, and `States_<k>` probes; unless reading
pre-written fixture `states/`, it runs `--explorer` or stages a copy of `out/<crate>/` under `<build>/explorer_src/`
and copies `Text.v` into `<build>/states/<label>/states_work/Text.v` so `out/<crate>/` and `--files` stay read-only.
`gate --cluster FOLDER --files DIR [--cargo PROG]` forbids `--explorer`, skips when `rocq/cluster.receipt.md` is
current, refuses while `rocq/core.receipt.md` is not current, runs covering verification (when `search covering`)
and state verification, cross-checks `states.txt` `conditions`/`covered` lines against proved covering claims,
re-snapshots every input and sibling `core.receipt.md`, and writes `rocq/cluster.receipt.md`.

`gate --covering --self-test`, `gate --states --self-test`, and `gate --cluster --self-test` enforce exact 1:1
agreement (including alphabetical sorting) across `conformance/refused/cluster.txt`, `conformance/fixtures/cluster/`
(4 clean bases and 26 overlays), and `CLUSTER_CASES`, stripping all three receipt files inside temporary copies
and verifying `unseen-state-read-back` against committed `conformance/fixtures/rocq/counter/out/counter_core`.

External repositories need only the three Rust binaries (`rocq_gen`, `rust_gen`, `ultrastate_receipts`), with no
Python or shell scripts copied from UltraState:

```sh
cargo install --git https://github.com/ultragraphdb/ultrastate.git --rev <REV> \
    ultrastate_rocq ultrastate_rust ultrastate_receipts
rust_gen --manifest=standalone --sweep-rev <REV> --files=target/rocq/core \
    --root . --library <UL>/rocq/lib spec/rocq
ultrastate_receipts gate --core    --root . --library <UL>/rocq/lib --files target/rocq/core spec
ultrastate_receipts gate --cluster --root . --library <UL>/rocq/lib --files target/rocq/core spec
ultrastate_receipts check          --root . --library <UL>/rocq/lib
```

## In UltraState

`scripts/check-receipts.sh` keeps the options of `make check-receipts` and the nightly workflows,
`--adopt FOLDER`, `--targets` and `--root`, and calls the binary. `scripts/proof-gate.py` asks it
for each record's status and sources, and has it seal the record from the gate's text.
`scripts/conformance-gate.py` asks it which scheduled rows have no current entry and what an entry
names, and `scripts/example-explore.py` what an exploration depends on; both have it seal the text
they write. All run `ULTRASTATE_RECEIPTS` when that names a binary, and else build the workspace's
debug build; the Python scripts through `scripts/receipt_binary.py`. `scripts/rocq-gate.sh`, which
`make check-rocq-proofs` runs, builds the release instead.
