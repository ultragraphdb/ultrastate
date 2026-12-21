## ADDED Requirements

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
- **THEN** `rocq-known` exits 0 and the gate does not compile it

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
