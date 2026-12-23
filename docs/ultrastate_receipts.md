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
repositories that share records should run the same one. The crate depends on `sha2` alone and
builds in seconds.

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
| `rocq-version`                    | the version of Rocq, on one line                                                                                       |
| `rocq-axioms.txt`                 | the axioms a Rocq proof may rest on; a Rocq proof record names its SHA-256                                             |
| `rocq/lib/`                       | the shared Rocq library, unless `--library` names another folder                                                       |
| `conformance/pins`                | the commits of the tools, one line `tla-rs = <commit>` and one `tlapm = <commit>`                                       |
| `Cargo.toml`                      | without `conformance/pins`, the tla-rs commit, from its lines `tla-tools-<name> = { ..., rev = "<commit>" }`, which must name one commit |
| `scripts/proof-gate.py`           | without `conformance/pins`, the tlapm commit, from its line `TLAPM_REV = "<commit>"`                                    |

The four entries for Rocq are read only for a Rocq proof with a record. The tlapm commit is read only for a specification with a folder `proof/`. UltraState has no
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
| `stale [--targets stale\|all\|proofs\|rocq]` | prints one line of JSON, `[{"name", "target", "file"}, ...]`, for a workflow's matrix        |
| `stale --rows`                             | prints each scheduled row without a current entry in the receipt of the scheduled models     |
| `adopt FOLDER`                             | takes over each receipt or record kept in FOLDER that is current where the checkout's is not, and a receipt of the scheduled models with fewer stale rows |
| `status FILE`                              | prints the status of one receipt or record, then one line for each problem                   |
| `write proof EXAMPLE [--module NAME]... [--print]` | seals the proof record of EXAMPLE from the text on standard input                            |
| `write named FILE SOURCE...`               | seals FILE, or standard output for `-`, from the text on standard input                      |
| `seal FILE`                                | seals the text on standard input as it is into FILE, or standard output for `-`              |
| `names model EXAMPLE CONFIG [--core NAME=PATH]` | prints the named lines of a receipt or exploration of the model CONFIG of EXAMPLE        |
| `names scheduled`                          | prints the named lines of the receipt of the scheduled models: those above the entries, then for each scheduled row `## <id>` and its entry's, or `! <why>` |
| `pins [NAME]...`                           | prints the commits the root pins, as `conformance/pins` holds them; those of NAME alone when given |

`check`, `stale` and `status` take `--library DIR`, the folder of the shared Rocq library.

A status is `current`, `edited` (the last line does not hold the SHA-256 of the text), `stale`
(a file it names differs, is gone, or a file it should name is not named), `missing`, `unchecked`
(a `proof/` without a record) or `none` (no `proof/`). `status` gives the last two for `rocq/` too;
`check` leaves out a `rocq/` without a record.

`check` exits 1 when a receipt or record was edited, a receipt marked `fails` is stale or missing,
a proof record of either kind is stale, or the list leaves out a receipt or a committed crate or marks one
wrongly. `stale --targets stale` names the writing target of each receipt that is not current,
`--targets all` every receipt, by its verifying target where it is current, and
`--targets proofs` each TLAPS proof record that is edited or stale, and `--targets rocq` each Rocq
proof record. Every command exits 1 on an error
it cannot report, such as an unreadable list, and 2 on a command line it does not take.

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
is `rocq/rocq.receipt.md`. The Rocq gate writes the record through the library's `RocqRecord`; no
command of the binary does. The section `## Claims` holds one line for each thing Rocq accepted,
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
`tla-rs`; its theorem also rests on `proof.txt`. A folder that says so is refused
where it, or the `spec/` beside it, holds a `.tla` file.

Two `.v` files of one name below `rocq/`, or one named like a library file, are refused, as Rocq
could then read another file than the record names. Only the files that may prove one lemma share a
name: those directly in `hand/` and in each `out/attempt<n>/`.

## In UltraState

`scripts/check-receipts.sh` keeps the options of `make check-receipts` and the nightly workflows,
`--adopt FOLDER`, `--targets` and `--root`, and calls the binary. `scripts/proof-gate.py` asks it
for each record's status and sources, and has it seal the record from the gate's text.
`scripts/conformance-gate.py` asks it which scheduled rows have no current entry and what an entry
names, and `scripts/example-explore.py` what an exploration depends on; both have it seal the text
they write. All run `ULTRASTATE_RECEIPTS` when that names a binary, and else build the workspace's
debug build; the Python scripts through `scripts/receipt_binary.py`.
