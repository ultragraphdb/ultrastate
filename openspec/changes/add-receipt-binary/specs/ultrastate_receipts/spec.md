## ADDED Requirements

### Requirement: One implementation of the record format
`ultrastate_receipts` SHALL read and write the format of every receipt and record: a line
`- <kind> \`<name>\`: \`<value>\`` for each thing the record depends on, and a last line `Content: <sha256>` holding
the SHA-256 of every byte above it. It SHALL compute the SHA-256 of a file over its bytes, and the SHA-256 of a
generated crate's core as `scripts/receipts.py` does today: one line `<sha256>  <path>` for `Cargo.toml` and each file
below `src/` and `tests/`, in path order, each hash over the code below the file's header. It SHALL name the modules of
a specification that a model reaches as the `EXTENDS` and `INSTANCE` lines outside comments, minus the standard modules.

#### Scenario: A record written by the Python
- **WHEN** the crate reads any receipt or record committed before this change
- **THEN** it finds the same named things and the same own hash as `scripts/receipts.py`

#### Scenario: A core hashed
- **WHEN** the crate hashes the committed core of `paxos_single`
- **THEN** the hash equals the one its committed receipt names

### Requirement: Records stay as they are
Moving the logic to Rust SHALL leave every committed receipt and record byte for byte unchanged and current. `write`
SHALL reproduce each committed record exactly from the same inputs.

#### Scenario: The switch
- **WHEN** `make check-receipts` runs after the Python modules are removed
- **THEN** it reports the same status and the same differences for every record as before the change

#### Scenario: A record rewritten
- **WHEN** `write` seals the record of an example from the files the committed record names
- **THEN** the output equals the committed file

### Requirement: The comparison with a checkout
`check` SHALL compare every receipt in `conformance/receipts.tsv` and every proof record below the root with the
checkout, and report each as current, edited, stale or missing, with what differs and the make target that writes it
again. It SHALL fail on the conditions `make check-receipts` fails on today: an edited record, a stale or missing
receipt that the list marks `fails`, a stale proof record, or a list that leaves out or mislabels a receipt. It SHALL run
no check, build nothing and read no git history.

`stale` SHALL print one line of JSON for a workflow's matrix, with the choices `stale`, `all` and `proofs` that
`check-receipts.py --targets` offers.

#### Scenario: One core changed
- **WHEN** the code of Raft's committed core changes and `check` runs
- **THEN** it fails, names Raft's receipt and its core, and reports every other receipt as current

#### Scenario: A record edited by hand
- **WHEN** someone changes a count in a committed record and `check` runs
- **THEN** it fails and reports the record as edited

#### Scenario: Nothing to rerun
- **WHEN** every record is current and `stale --targets stale` runs
- **THEN** it prints an empty list and exits 0

### Requirement: A binary for another repository
The crate SHALL build a binary, `ultrastate_receipts`, that installs with `cargo install` from a pinned commit of this
repository. Every command SHALL take `--root`, find specifications by `config.path` below it, and read the receipt list
and the lists of refused errors from that root. A pin the root does not have SHALL be reported, not fail the comparison.

#### Scenario: Run from another checkout
- **WHEN** the binary runs with `--root` set to a repository that holds one specification with a receipt
- **THEN** it compares that receipt with that repository's files and none of UltraState's

#### Scenario: A repository without a tlapm pin
- **WHEN** the root pins no tlapm and holds no TLAPS proof
- **THEN** `check` reports no proof records and does not fail for the missing pin

### Requirement: Rocq proof records
A Rocq proof record SHALL hold one line per proved lemma, naming the lemma's file and the SHA-256 of its text, the
version of Rocq that proved it, the SHA-256 of every file of the shared Rocq library, and the SHA-256 of
`conformance/refused/proofs.txt`, sealed like every record. `rocq-known FILE --library DIR` SHALL exit 0 when the
file's SHA-256, the SHA-256 of every `.v` file below `DIR`, and the installed Rocq version are those the record holds,
and 1 otherwise. `rocq-record FILE` SHALL add or replace the file's line, drop the lines of lemma files that no
longer exist, and seal the record again. Only a lemma that Rocq accepted SHALL be recorded: no command records a failure
or a run stopped by a resource cap.

#### Scenario: An unchanged lemma
- **WHEN** a lemma file is unchanged since `rocq-record` recorded it, and Rocq's version is the same
- **THEN** `rocq-known` exits 0 and the driver does not compile it

#### Scenario: One tactic rule changed
- **WHEN** a rule of the tactic changes, and the tactic's text is part of every lemma file
- **THEN** `rocq-known` exits 1 for every lemma file, and each is proved again

#### Scenario: The shared library changed
- **WHEN** any file of the shared Rocq library changes, is added or is removed, and no lemma file changed
- **THEN** `rocq-known` exits 1 for every lemma file, and each is proved again

#### Scenario: A capped proof
- **WHEN** a lemma's compilation is stopped by the memory or time cap
- **THEN** its line is not added, and the next run tries it again

#### Scenario: Another Rocq version
- **WHEN** the installed Rocq version differs from the one the record names
- **THEN** `rocq-known` exits 1 for every lemma

#### Scenario: The proof list is stricter
- **WHEN** `conformance/refused/proofs.txt` gains a line
- **THEN** every Rocq proof record is stale
