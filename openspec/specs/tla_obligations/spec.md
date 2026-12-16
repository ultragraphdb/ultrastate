# tla_obligations Specification

## Purpose
What each arm of a step must satisfy over every state its types admit before Rust is generated from it, and
how that is checked within a budget.

## Requirements
### Requirement: Each arm of the step is checked over every type-admitted state
Each arm of `Step`'s `CASE` SHALL, before generation, for every type-admitted state `s`,
reachable or not, and every event `e` of the arm's tag:
- evaluate without error: no `CHOOSE` without a witness, no function applied outside its
  domain, and no `EXCEPT` at a key outside the domain of the function or sequence it updates,
  which TLA+ leaves unchanged;
- keep the node in `Node`, which covers every narrowing;
- send at most the outbox's capacity of messages, each in `Message`. The capacity is that of
  `NodeOut` as the specification writes it, also where the model's configuration replaces
  `NodeOut`.

Nothing SHALL be generated until every obligation holds. A failure SHALL stop generation and name
the arm or operator, the state and the event.

#### Scenario: A replaced NodeOut
- **WHEN** the configuration replaces `NodeOut`, an outbox of three messages, by one of four, and
  an arm sends four
- **THEN** the check fails, naming four messages sent and the capacity of three

#### Scenario: All obligations of the Synod priest hold
- **WHEN** the obligations run on `SynodPriest.tla` with 3 priests, ballots 0–1 and decrees 0–1
- **THEN** every arm passes and generation proceeds

#### Scenario: A missing guard on an unreachable state
- **WHEN** the guard `s.lastTried # NoBallot` is removed from SendNextBallot
- **THEN** the check fails on a type-admitted node the cluster never reaches, naming the arm, the node and the event

#### Scenario: An EXCEPT past a sequence's length
- **WHEN** an arm returns `[s EXCEPT !.q[e.i] = 1]` without a guard that keeps `e.i` in `1..Len(s.q)`
- **THEN** the check fails on a node and event with `e.i` outside, naming the arm

### Requirement: An arm is checked over the fields it reads
The check SHALL collect the fields of `s` each arm reads, following operator calls into their
bodies, and SHALL vary only those fields, with the others fixed. Some uses of `s` SHALL NOT count
as reads:
- `s` passed whole to an operator;
- `s` kept by `EXCEPT`;
- `s` placed in the result.

#### Scenario: Reads are complete
- **WHEN** 20,000 random whole nodes are checked per arm with the unread fields changed
- **THEN** no arm's result changes

#### Scenario: A read removed by hand
- **WHEN** a field an arm reads is left out of its read set
- **THEN** the check that the reads are complete detects it

### Requirement: Operators abstracted by their results within a budget
The check SHALL abstract an arm's operator calls when the arm's product of read fields exceeds a
configured limit. Each outermost call in the arm whose only argument is `s` and whose body reads
fields of `s` is then checked on its own:
- over the fields it reads, it must evaluate without error;
- its distinct results form its result set.

The arm SHALL then be checked with those calls replaced by variables over their result sets. A
failure in an abstracted arm SHALL be confirmed by the joint check within the budget before it is
reported. An arm that fits neither check within the budget SHALL stop generation and name the arm
and the product that exceeded the budget. The budget is 2*10^8 evaluations a check by default;
`gen --obligation_budget=<n>` sets it, and the headers and the receipt record it.

#### Scenario: StartPolling at larger bounds
- **WHEN** the obligations run with 5 priests, ballots 0–3 and decrees 0–2
- **THEN** StartPolling is checked through the results of `Senders` and `MaxVoteDec`, and the whole priest's obligations finish within 60 s

#### Scenario: A spurious failure of the abstraction
- **WHEN** an abstracted arm fails on a combination of results no single state produces
- **THEN** the joint check runs, and the failure is reported only if it reproduces there

### Requirement: The arms cover every event
Each arm SHALL test `e.tag` against a literal. The tags of the arms SHALL be distinct and SHALL
cover `Event`.

#### Scenario: A tag without an arm
- **WHEN** `Event` holds a tag no arm tests
- **THEN** the check fails and names the tag

