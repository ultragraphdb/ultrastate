## ADDED Requirements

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

## MODIFIED Requirements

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
