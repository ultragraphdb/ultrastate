# tla_conformance Specification

## Purpose
How a generated crate is held to its specification: agreement of single steps, equal sets of successors,
deliberate bugs that must be caught, and the receipt that records the results.
## Requirements
### Requirement: An injective abstraction to TLA+ values
For each generated type, the generator SHALL also generate α, which maps a Rust value to its
`tla-rs` value. α SHALL be injective: each Rust field maps to one TLA+ field, and distinct Rust
values of a type map to distinct TLA+ values. The generator SHALL also generate α's inverse,
which builds a struct through its checked constructor and refuses a value that is α of no value
of the type. Decoding α of each value of a type with a domain of at most 2¹⁶ values SHALL give
the value back.

#### Scenario: α on the initial state
- **WHEN** α is applied to `init_node(p)` for every priest `p`
- **THEN** each result equals `tla-rs`'s evaluation of `InitNode(p)`

#### Scenario: A type the configuration replaces
- **WHEN** the configuration replaces `Kind`, a set of strings a message field holds
- **THEN** α and its inverse are checked over every value of `Kind`, `Message` and `Event`, without
  looking `Kind`'s values up in the set: the oracle calls no replaced definition by name, though
  it follows the replacement in every definition that reads it

#### Scenario: Injectivity
- **WHEN** α is applied to every value of a generated type with a domain of at most 2¹⁶ values
- **THEN** no two values map to the same TLA+ value

#### Scenario: A broken α
- **WHEN** α maps two values of a type to one, maps a value outside the type's set where the
  specification names it, or differs from `InitNode(p)` for some `p`
- **THEN** the check of α fails, naming the type and both values, the value and the set, or `p`
  and both values

#### Scenario: A broken inverse
- **WHEN** decoding α of a value gives another value or refuses it
- **THEN** the check of α fails, naming the type, the value, and what decoding gave

### Requirement: Step agreement
The generated `step` and `tla-rs`'s evaluation of `Step` SHALL agree, for each distinct
reachable pair of node and event that the cluster exploration applies, through α on the next state and
the outbox. The generated `step` SHALL give the Rust value that decodes `Step`'s result on each pair of node and event on which the obligations evaluate an
arm of `Step`, with their default settings but the budget of evaluations a check that `gen` ran
with:
- each pair of an arm's joint check: the fields the arm reads at every value, the other fields at
  the first value of their domain, times every event of its tag;
- each of these pairs again with the other fields at a second value, which differs from the first in
  every part that can take two values;
- for an arm whose calls the obligations abstract, which evaluates no node: for each tuple of the
  calls' values that some node gives, the least such node in the joint check's order, with the
  other fields the arm reads at every value, times every event. A tuple of values from the result
  sets that no node gives has no pair. Where the fields the calls read and the arm's other fields
  are disjoint, each class of the abstracted check that some node realizes has exactly one pair;
- each random whole node of the check of an arm's read set, and its copy with the fields the arm
  does not read drawn again, with the event drawn for them.

For an arm whose calls the obligations abstract, the generated `step` SHALL besides run on every
value of the fields the arm reads, every event of its tag and both values of the other fields. Its
result SHALL equal the outcome `tla-rs` gives for the node's class, the nodes on which the calls and
the fields read both in a call and outside take the same values; a field the arm keeps SHALL equal
the node's own.

Each such pair SHALL be decoded into the generated types by α's inverse, and α of the decoded
values SHALL give the pair back. The oracle SHALL share no code with the generator beyond
`tla-rs`'s parser. A run SHALL fail on the first disagreement and name the state, the event and
both results, and on the first pair that does not decode or that α does not give back. A run
SHALL also fail unless it checked as many distinct pairs as the exploration applied, or as many
pairs as the obligations admit, and, observing an exploration, unless it was shown every action
the exploration's expanded states offer.

#### Scenario: The Synod priest agrees
- **WHEN** step agreement runs on the Synod cluster with 3 priests, ballots 0–1 and decrees 0–1
- **THEN** all 86,256 distinct pairs agree

#### Scenario: The Synod priest agrees on the obligations' pairs
- **WHEN** step agreement runs on the pairs the obligations admit at 3 priests, ballots 0–1 and
  decrees 0–1
- **THEN** all 666,838 pairs agree: 53,419 of the joint checks, 53,419 of these again with the other
  fields at second values, and 560,000 of the read-set checks

#### Scenario: An abstracted arm
- **WHEN** the obligations admit pairs at 5 priests, ballots 0–3 and decrees 0–2, where they
  abstract StartPolling's calls of `Senders` and `MaxVoteDec`
- **THEN** 36,000 representative pairs stand for the 36,864 pairs of StartPolling's abstracted
  check, and the generated `step` runs on every value of the fields StartPolling reads

#### Scenario: A run that checked fewer pairs than it applied
- **WHEN** the oracle is skipped for some pairs
- **THEN** the run fails and reports the counts

#### Scenario: A run shown fewer actions than the exploration offers
- **WHEN** the observer passes over some of a state's actions
- **THEN** the run fails, naming the actions shown and those the exploration offered

#### Scenario: A pair that the inverse of α does not give back
- **WHEN** decoding a pair the obligations admit gives a value whose α differs from the pair
- **THEN** the run fails, naming the arm, the value, the decoded value and its α

#### Scenario: A field that is not reset
- **WHEN** the generated `TryNewBallot` does not clear `quorum`
- **THEN** the run fails on a pair whose unread fields hold their second values

#### Scenario: An operator wrong for one value
- **WHEN** the generated step of an abstracted arm is wrong for one value of the fields it reads and
  one event
- **THEN** the run fails, naming the node, the event and both results

### Requirement: Equal successor sets
For each reachable state of the generated cluster, the generated successors through α SHALL equal,
as a set of values, `tla-rs`'s successors of α of the state under the cluster spec's `Next`.
Values SHALL be compared by `tla-rs`'s equality, not as printed text. A disagreement SHALL fail
the run and name the state and the side with the extra successor. The initial states SHALL
correspond under α; a disagreement there SHALL fail the run and name each side's extra initial
state. A state on which the oracle cannot evaluate `Next` SHALL fail the run and name the state.
The run SHALL report each side's successor count with and without repeats: `tla-rs` generates a
step once for each disjunct of its guard that holds. Decoding α of each state compared by α's
inverse SHALL give the state back; otherwise the run SHALL fail and name the state. The run SHALL
fail unless it compared every state the exploration visited.

A receipt's run SHALL compare the sets in `tla-rs`'s own search, on each state it expands, with the
successors that search computed. The generated state compared SHALL be an initial state of the
generated cluster or a generated successor of a state compared before, and its α SHALL equal the
state expanded. The run SHALL fail when the search expands a state that no generated state maps
to, when two generated states share a fingerprint, or when the states compared are not as many as
`ultrastate_sweep` explores. For the successors, the search MAY take `Step`'s result from an
earlier evaluation by `tla-rs` on an equal node and event, and from nothing else; the invariants
and properties SHALL be evaluated on the specification as written.

#### Scenario: The Synod cluster
- **WHEN** the successor sets are compared on the Synod cluster
- **THEN** all 3,085,868 reachable states agree, with 15,662,381 edges on each side, 14,692,913 of
  them distinct

#### Scenario: A run that compared fewer states than it visited
- **WHEN** the observer passes over some states
- **THEN** the run fails, naming the states compared and those the exploration visited

#### Scenario: A state of the search that no generated state maps to
- **WHEN** the generated successors of some states are not kept
- **THEN** the receipt's run fails on the first state expanded without a generated state, naming it

#### Scenario: A state the inverse of α does not give back
- **WHEN** decoding α of a reachable state gives another state
- **THEN** the run fails, naming the state and its α

#### Scenario: A wrong initial state
- **WHEN** the generated `init` starts each node of a fixture cluster with the other node's id
- **THEN** the run fails at the initial states, naming the state only the generated cluster has
  and the state only `tla-rs` has

### Requirement: Deliberate bugs must be caught
Each example SHALL generate a control: a deliberate bug of its paper's kind, built into the
generated code and not into the spec. The control SHALL generate the core and its check crate
from a model configuration that enables the bug into a scratch folder, never committed, and run
the check binary with the model configuration of the committed crate. Both step agreement and the
successor-set check SHALL fail on it; held to its own model, both SHALL pass. One command SHALL
run the control and fail unless both checks fail.

#### Scenario: The Synod bug
- **WHEN** the priest is generated with `Buggy = TRUE` and held to the spec with `Buggy = FALSE`
- **THEN** step agreement reports a priest that promised ballot 1 voting in ballot 0, and the
  successor sets differ within the first 20,000 states, the generated cluster having the
  successor in which he voted

### Requirement: Scripted runs
A paper's own scenarios SHALL be replayed as ordinary tests, each a list of events applied from
the initial state, with the expected states and messages. The scripts come from the paper, not
the spec, so they are written by hand in a crate beside the generated ones, which the generator
does not write. Each event SHALL be applied as the generated cluster's action that names it,
through its `next`, and each step SHALL also be checked through α against `tla-rs`: the node's
step against `Step`, and the next state against the successors under `Next`. A step that is no
action, that changes nothing, or that the spec does not take SHALL fail the script.

#### Scenario: One Synod ballot
- **WHEN** the scripted run for one ballot end to end is replayed
- **THEN** each step's state and messages are those the paper prescribes

#### Scenario: A second ballot keeping the decree
- **WHEN** a priest has voted for decree d in a ballot that did not succeed, and a higher ballot
  learns that vote through LastVote while Start Polling offers another decree
- **THEN** the higher ballot's decree is d, as B3 requires, and it succeeds with d

#### Scenario: A script that asserts what the code does
- **WHEN** the generated step departs from `Step` and the script's expectation follows the code
- **THEN** the script fails at that step, naming the node, the event and both results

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

### Requirement: The reads of the generated step
The check of the obligations' pairs SHALL find the fields of the node each arm of the generated
`step` reads, in the source files of the core, and SHALL fail unless each arm reads only fields that
the same arm of `Step` reads. An expression the analysis does not follow SHALL count as a read of the
whole node. The analysis SHALL share no code with the generator.

The analysis SHALL refuse a source that it would misread, naming the form: an item, attribute, macro or
implemented trait that generated cores do not use, `unsafe` code, an import that renames, takes every name
or comes from the standard library, a module without a file among those given, and a root file without
`no_std`. Source written to deceive the analysis is out of scope.

The check SHALL fail unless each struct and variant of the core has exactly the fields α reads, each
method with the name of a field gives that field, `case` gives the variant held, and each conversion
into `Event` keeps the variant and its fields.
The check of α SHALL fail unless `init_node(p)` is the Rust value that decodes `InitNode(p)`.

With the pairs of step agreement, the reads decide that `step` and `Step` agree on every node of
`Node` and every event of `Event`. The receipt SHALL state this as a claim of its own, with the two
analyses named as trusted. `docs/PROOF_TRANSFER.md` SHALL give the argument: each lemma, the check
that establishes each fact, what the calling program must do, and what is trusted.

#### Scenario: The four examples
- **WHEN** the reads of the generated Synod, Multi-Paxos, Viewstamped Replication and Raft are found
- **THEN** every arm is followed, and reads only fields its arm of `Step` reads

#### Scenario: A read that no compared pair shows
- **WHEN** an arm of `step` reads a field its arm of `Step` does not, and agrees with it on every pair
- **THEN** the check fails, naming the arm and the field

#### Scenario: A form no generated core uses
- **WHEN** a file of the core holds an attribute, a macro or an item that is not a known one
- **THEN** the check fails, naming the file and the form

#### Scenario: A file that is compiled and not read
- **WHEN** a file of the core holds `mod x;` and no file of that module was given
- **THEN** the check fails, naming the module

#### Scenario: A field α does not read
- **WHEN** a struct of the core has a field that α does not read
- **THEN** the check fails, naming the struct

#### Scenario: A getter that changes what it gives
- **WHEN** a method with the name of a field gives anything but the field
- **THEN** the check fails, naming the type and the method

#### Scenario: A function that moves items
- **WHEN** an arm writes an item of an array through a function other than the known one
- **THEN** the arm counts as reading the whole node, and the check fails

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

### Requirement: Regeneration on another root
`scripts/check-generated.py` SHALL take `--root`, whose default is UltraState's root. Below another root it SHALL check
the generated crates of every specification it finds by its `config.path`, and run each crate's recorded command from
that root.

#### Scenario: A crate of another repository
- **WHEN** `check-generated.py --root <repo>` runs on a repository that holds one generated component
- **THEN** it checks that component's files and none of UltraState's

#### Scenario: UltraState unchanged
- **WHEN** the script runs without `--root`
- **THEN** it reports what it reported before this change

