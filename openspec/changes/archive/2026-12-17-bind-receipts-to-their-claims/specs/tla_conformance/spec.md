## ADDED Requirements

### Requirement: A receipt is current by content
A receipt SHALL count as current only when:
- its last line holds the SHA-256 of every byte above that line;
- the configuration and each module it names have the SHA-256 it names;
- the committed core has the SHA-256 it names;
- it names the `tla-rs` version that the workspace pins;
- `conformance/refused/checks.txt` has the SHA-256 it names.

The core's SHA-256 SHALL cover the path of `Cargo.toml` and of each file below `src/` and `tests/`, and the code
below each one's header, computed from the files. It SHALL NOT cover the check crate.

The SHA-256 of a specification's file SHALL cover the whole file, comments included.

`make check-receipts` SHALL compare every receipt, and SHALL name each one that is not current, what differs and the
command that writes it again. It SHALL fail when a receipt is edited, or when the receipt of a committed crate is not
current. It SHALL run no check, build nothing, and read only files in the
checkout: no git history and no commit of this repository. Where a receipt's core is not committed, it SHALL compare
everything else and report the core as not committed.

A receipt whose own SHA-256 differs or is missing SHALL be reported as edited, whatever else it names.

#### Scenario: A receipt edited by hand
- **WHEN** someone changes a count in a committed receipt
- **THEN** `make check-receipts` fails and reports the receipt as edited

#### Scenario: A change to a check crate
- **WHEN** the generator writes other code for a check crate and the same core
- **THEN** every receipt stays current

#### Scenario: A change to one core
- **WHEN** the code of Raft's committed core changes
- **THEN** `make check-receipts` fails, names Raft's receipt and its core, and reports every other receipt as current

#### Scenario: A change to a model's configuration
- **WHEN** `MCSynodClusterLarger.cfg` changes
- **THEN** the receipt of `paxos_single_larger` is not current, and that of `paxos_single` is

#### Scenario: A changed comment
- **WHEN** only a comment of `SynodPriest.tla` changes
- **THEN** the receipts of `paxos_single` and `paxos_single_larger` are not current

#### Scenario: A new header
- **WHEN** a core is generated again and only its headers change
- **THEN** its receipt stays current

#### Scenario: A checkout without history
- **WHEN** `make check-receipts` runs on files without a git repository
- **THEN** it gives the same result

#### Scenario: A check that was too weak
- **WHEN** a check is corrected, and the error that got through is planted and listed
- **THEN** every receipt is not current until its checks run again

### Requirement: The errors the checks refuse are listed
`conformance/refused/checks.txt` SHALL name each error that the tests plant and that a check a receipt rests on must
refuse, with that check and the crate whose tests plant it. These checks are:
- those of the check crates, the bug control included, in `ultrastate_codegen`;
- the reading of the core's source, in `ultrastate_reads`;
- the obligations and the model check, in `ultrastate_tla`;
- the exploration, in `ultrastate_sweep`.

The tests of each crate SHALL fail on a planted error the list does not name, on a name of theirs without a planted
error, and on an error its check does not refuse.

A correction that makes a check refuse what it accepted before SHALL plant and list that error.

Each check crate SHALL hold the SHA-256 of the list its generator was built with. A receipt run SHALL be given the list
of the checkout, and SHALL neither write nor verify a receipt without it or when its SHA-256 is another.

#### Scenario: A lint fix
- **WHEN** the code of a check changes and it refuses the same errors
- **THEN** the list does not change, and every receipt stays current

#### Scenario: A weakened check
- **WHEN** a change lets a listed error pass
- **THEN** a test fails and names the error

#### Scenario: A hole in the obligations
- **WHEN** the obligations of `ultrastate_tla` are corrected to refuse a specification they accepted, and it is planted
  and listed
- **THEN** every receipt is not current until its checks run again

#### Scenario: A check crate older than the list
- **WHEN** the list gained an error after a check crate was generated
- **THEN** the check crate writes no receipt, and says to generate it again

#### Scenario: A check crate outside the examples
- **WHEN** a check crate in a scratch folder runs a receipt and is given the repository's list
- **THEN** it compares that list, wherever the crate lies

## MODIFIED Requirements

### Requirement: A receipt for every core
Beside each generated crate, in `out/<core>.receipt.md`, a receipt SHALL record:
- the model;
- each claim and how it is established: proved by TLAPS, model-checked by `tla-rs` within stated
  bounds, held by construction, or explored;
- the bounds;
- the distinct states, steps, pairs checked and edges compared;
- the disagreements, which must be none;
- what it does not claim: what lies outside the bounds, the gaps the checks state, and what the
  claims assume, including that `tla-rs` checked the configuration's `NodeOut` where the
  configuration replaces it, with the outbox's capacity said to come from the specification's
  `NodeOut` or, where that reads a replaced definition, from the replacement; and each other
  definition the configuration replaces, as `X <- Y`, `X <-[M] Y` or `X = value`, and whether the
  generated core follows the replacement too or does not read the definition;
- the obligations' budget of evaluations a check;
- what its claims depend on: the SHA-256 of the configuration and of each module, the SHA-256 of the core,
  `tla-rs`'s pinned version and the SHA-256 of the list of the errors the checks refuse;
- for information, with the run's threads and times: the SHA-256 of the check crate, and the generator, parser,
  inputs and obligations the generated files' headers name.

It SHALL name no commit of this repository. Its last line SHALL hold the SHA-256 of every byte above that line.

The receipt SHALL be generated by the checks, not written by hand: one command of the check
binary runs `tla-rs`'s model check of the cluster spec, the check of α, the obligations, step
agreement on their pairs and on every reachable pair, the successor sets on every reachable
state, and the bug control, and writes the receipt from their results. It SHALL claim that the
cluster spec's invariants and properties hold for the generated cluster through the
bisimulation only from equal initial states, equal successor sets, and α one-to-one on the
reachable states: each state given back by decoding its α, and the generated cluster's distinct
states as many as `tla-rs`'s. `tla-rs`'s search SHALL explore the oracle's `Init` and `Next`
themselves, so its states generated less the initial ones SHALL equal the successors `Next` gives
on the states compared. A property SHALL be called a refinement of a module `M` only when it is
`I!D` with `I == INSTANCE M` and `D`'s initial predicate and action `[][A]_v` are `M`'s.
A run in which any check fails SHALL write no receipt, exit
non-zero and print the failures. Everything but the information about the run and the receipt's own
SHA-256 SHALL depend only on the checks' results and the files they read, and a verifying run, made on
demand, SHALL fail unless it reproduces the committed receipt apart from these.

#### Scenario: Receipt after a passing run
- **WHEN** the conformance checks pass on `paxos_single`
- **THEN** the receipt lists `TypeOK`, Consistent, OutcomeChosen and the refinement of `Voting` as model-checked within 3 priests, ballots 0–1 and decrees 0–1, and holding for the generated cluster through the bisimulation

#### Scenario: Replaced definitions
- **WHEN** the configuration of `rich` sets `NodeOut <- MCNodeOut` and `Kind <- MCKind`
- **THEN** the receipt states both, and that the generated core and `tla-rs` both follow `Kind`'s
  replacement; the receipt of a model without a replacement states none

#### Scenario: A replaced definition the core does not read
- **WHEN** the Synod model sets `Ballot <-[Voting] MCBallot`, for the refinement of `Voting`
- **THEN** the receipt states it, and that the generated core does not read that `Ballot`

#### Scenario: A failing check
- **WHEN** a check of a receipt's run fails, or the bug control passes a check
- **THEN** the run writes no receipt, exits non-zero and prints the failures

#### Scenario: A specification other than Init and Next
- **WHEN** the configuration's `SPECIFICATION` steps by a relation other than `Next`, even one
  that reaches the same states
- **THEN** the run writes no receipt and names the initial predicate and the next-state relation
  `tla-rs` explored

#### Scenario: A receipt that the checks do not reproduce
- **WHEN** a count of the committed receipt differs from the one a verifying run finds
- **THEN** the verifying run fails, naming the lines that differ
