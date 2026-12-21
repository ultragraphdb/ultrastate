# ultrastate_receipts Specification

## Purpose
`ultrastate_receipts` reads, writes and compares the receipts and proof records that decide what UltraState checks
again, as a library and a binary that another repository can install from a pinned commit.
## Requirements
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
and the lists of refused errors from that root. It SHALL read the pinned commits of tla-rs and tlapm from the root's
`conformance/pins` where that file exists, else from the places UltraState holds them, and print them with `pins`. A pin
the root does not have SHALL be reported, not fail the comparison.

#### Scenario: Run from another checkout
- **WHEN** the binary runs with `--root` set to a repository that holds one specification with a receipt
- **THEN** it compares that receipt with that repository's files and none of UltraState's

#### Scenario: A repository without a tlapm pin
- **WHEN** the root pins no tlapm and holds no TLAPS proof
- **THEN** `check` reports no proof records and does not fail for the missing pin

#### Scenario: A root that states its pins
- **WHEN** the root holds `conformance/pins` with both commits, and a proof record that names them
- **THEN** `check` compares the record with them and reports it current

