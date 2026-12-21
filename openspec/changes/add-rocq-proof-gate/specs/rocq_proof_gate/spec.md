## ADDED Requirements

### Requirement: Unchanged lemmas never run again
The gate SHALL skip every lemma for which an attempt file is recorded as proved with its current SHA-256, the current
SHA-256 of every file of the shared Rocq library, and the installed Rocq version, and SHALL NOT start Rocq for it.

#### Scenario: Nothing changed
- **WHEN** the gate runs on a proof folder whose every lemma is recorded with current hashes and version
- **THEN** it starts no `rocq compile`, reports every lemma as `known`, and exits 0

#### Scenario: One lemma changed
- **WHEN** one lemma file's text changed since it was recorded
- **THEN** the gate runs only that lemma and reports the others as `known`

#### Scenario: The library changed
- **WHEN** a file of the shared library is changed, added or removed
- **THEN** the gate runs every lemma of the folder

### Requirement: Attempts in order
The gate SHALL try a lemma's attempt files in the numeric order of their folders `attempt<n>`, SHALL stop at the first
attempt Rocq accepts, and SHALL record only that attempt.

#### Scenario: A later attempt proves the lemma
- **WHEN** `attempt1/L.v` is refused and `attempt2/L.v` is accepted
- **THEN** the record holds `attempt2/L.v` and the lemma is reported `proved`

#### Scenario: A recorded later attempt
- **WHEN** `attempt2/L.v` is recorded with its current hash
- **THEN** the gate runs neither `attempt1/L.v` nor `attempt2/L.v`

### Requirement: Capped runs over the process tree
The gate SHALL run each `rocq compile` in its own process group, SHALL kill the whole group when its resident memory
exceeds the memory cap or its run exceeds the time cap, and SHALL kill every running group when it is interrupted.

#### Scenario: A lemma exceeds the memory cap
- **WHEN** a lemma's compilation exceeds the memory cap
- **THEN** its process group is killed, the lemma is reported `capped-memory`, and it is not recorded

#### Scenario: The gate is interrupted
- **WHEN** the gate receives SIGINT while lemmas are compiling
- **THEN** no process of any of their groups is left running after the gate exits

### Requirement: Only closed proofs are recorded
The gate SHALL record a lemma only when `rocq compile` exits 0 and `Print Assumptions` on the lemma reports it closed
under the global context or resting only on axioms listed in `rocq-axioms.txt`.

#### Scenario: An Admitted lemma
- **WHEN** a lemma file compiles but the lemma ends in `Admitted`
- **THEN** the lemma is reported `open` and is not recorded

#### Scenario: A capped or refused lemma
- **WHEN** a lemma is refused by Rocq or capped
- **THEN** the record does not change for that lemma

### Requirement: Pinned Rocq version
The gate SHALL compare the installed Rocq version with the version in `rocq-version` at the root before running any
lemma, and SHALL exit 2 without running anything when they differ.

#### Scenario: Version mismatch
- **WHEN** `rocq --version` reports a version other than the pinned one
- **THEN** the gate names both versions and exits 2

### Requirement: Planted errors are refused
`gate --self-test` SHALL run every Rocq case listed in `conformance/refused/proofs.txt` and SHALL fail unless each case
ends with the outcome the list names.

#### Scenario: A false lemma passes
- **WHEN** a weakened gate records the planted false lemma
- **THEN** `gate --self-test` fails and names the case

### Requirement: External repositories
With `--root DIR`, the gate SHALL take the proof folders, `rocq-version`, `rocq-axioms.txt`, the refused list and the
build folder from DIR, and SHALL write nothing outside DIR except where `--build` points.

#### Scenario: Longshore runs the gate
- **WHEN** the gate runs with `--root` set to a Longshore checkout and `--library` set to the pinned shared library
- **THEN** it reads and writes Longshore's records only

### Requirement: Build output outside the sources
The gate SHALL write every compiled file into the build folder and SHALL NOT write any file beside a lemma or library
source.

#### Scenario: After a run
- **WHEN** the gate has compiled lemmas
- **THEN** the proof folder holds no `.vo`, `.vok`, `.vos` or `.glob` file
