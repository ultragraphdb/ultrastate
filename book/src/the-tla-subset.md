# The TLA+ Subset

TLA+ is a language for describing systems, not for programming them. A set may be infinite, a variable needs no type,
and a step may be any relation between two states, so that one state can have many successors or none. This freedom is
what makes TLA+ good for specifications, and it is also why TLA+ in general cannot be compiled. UltraState therefore
generates Rust from a subset, which the repository calls *TLA-core*: a part of the language in which every construct has
a direct Rust counterpart that is finite, deterministic, allocates nothing and cannot panic.

This chapter states the rules of the subset, explains why each one exists, and shows what the generator does with a
specification that breaks one. The authoritative statement is the
[subset's specification](https://github.com/ultragraphdb/ultrastate/blob/main/openspec/specs/tla_core/spec.md), together
with those of the
[generator](https://github.com/ultragraphdb/ultrastate/blob/main/openspec/specs/tla_generator/spec.md) and the
[obligations](https://github.com/ultragraphdb/ultrastate/blob/main/openspec/specs/tla_obligations/spec.md).

## Two modules, two kinds of rules

A specification that UltraState accepts consists of two modules, as the election in Part 1 did. The node module defines
`Node`, `Message`, `Event` and `Step`, and becomes the crate's core, the part your program runs. The cluster module
joins the nodes to a network, defines `Init` and `Next`, and states the claims; it becomes the generated cluster that
the checks explore.

The rules differ between the two because the modules serve different ends. The node module is translated construct by
construct, so it must stay within the subset throughout. The cluster module is translated as a whole, so it must keep a
fixed shape, while its claims may use the full language. The generator translates each invariant of the model that it
can into a Rust predicate, such as `consistent` in the Paxos crate, and names every claim it leaves to `tla-rs` in the
crate's documentation: for Paxos, `TypeOK`, `OutcomeChosen` and the property `VotingSpec`. Proofs are not translated at
all and may use whatever TLAPS accepts.

## Every field has a finite type

TLA+ has no types; a field ranges over whatever set the specification names. The generator derives a Rust type from that
set, so the set must be finite and built from parts that have a Rust counterpart. A field of `Node` may range over:

- an integer range with both bounds declared, such as `0..MaxBallot`;
- an enumeration of strings, such as `{"idle", "trying", "polling"}`;
- a record of such fields;
- a function over a finite domain, such as `[Priest -> VoteSlot]`;
- the subsets of a finite domain, such as `SUBSET Priest`;
- a sequence with a declared capacity, written `BSeq(S, n)`.

TLA+'s own sequences have no length limit, so the subset adds `BSeq(S, n)`, the sequences over `S` of length at most
`n`, defined in the library module `BoundedSeq`. A specification copies that module unchanged into its `lib` folder, and
the generator refuses one that defines `BSeq` differently, because it recognizes `BSeq` by name and relies on its
meaning. Raft's log is such a sequence: `log : BSeq(Entry, MaxLog)`.

A field that needs a value for "none" declares a sentinel outside its domain, since TLA+ has no `Option`:

```tla
NoBallot == -1
OptBallot == Ballot \cup {NoBallot}
```

Each set becomes the smallest Rust type that holds it:

| TLA+ | Rust |
|---|---|
| an integer range | the narrowest signed integer that holds the model's integers, computed in a type wide enough for every intermediate result |
| a set over a domain of at most 64 values | a bit set |
| a set of messages or of another tagged union | a bit set over the union's index, for at most 2²⁰ values |
| a function over at most 65,536 values | a fixed array |
| `BSeq(S, n)` | an array of `n` elements with a length |
| a record | a `struct` with private fields, getters and a checked constructor |
| a union of tagged records | a `struct` around an `enum` with one variant per tag |
| a domain with a sentinel | an `Option`, or the sentinel as a constant |

The generator refuses a set it cannot size and names the field and its location. A field declared as `vote : Nat`, the
set of all natural numbers, produces:

```text
gen: ElectionNode.tla:10:17: the field vote ranges over Nat, which has no upper bound
```

## Events are tagged records

Every event is a record with a field `tag`, and `Event` is a finite union of record sets, each with its own tag. A
message received is an event of the same shape as the message, so a node handles a message and a local event alike. The
tags must be distinct, because each becomes a variant of a Rust `enum`; the generator names a tag that occurs twice.

## The step is a pure, total, deterministic function

`Step(s, e)` takes a node and an event and returns `[node |-> s2, out |-> m]`: the next node, which must lie in `Node`,
and a sequence of messages to send. The step must have exactly one result for every event in every node, and an event
whose action is not enabled returns the node unchanged with no messages, which is what `Quiet(s)` does in every example.
These three properties are what make the step a Rust function: purity, because the function computes a value and the
program around it owns the state; totality, because a `match` must return on every input; determinism, because a
function has one result.

`Step` is a `CASE` whose arms each test `e.tag` against a literal, and the arms together must cover every tag of
`Event`. Within an arm, the step may use:

- `IF`, `CASE` and `LET`;
- record and function update with `EXCEPT`;
- `\A` and `\E` over declared finite domains, which become loops;
- set operations on bounded sets;
- `CHOOSE` over a declared domain, when it picks the least or greatest element that satisfies its condition.

It may not use unbounded quantifiers, recursion, `ENABLED`, temporal operators or primed variables. A prime would make
the step a relation between two states rather than a function of one, and the generator refuses it, naming the construct
and its location.

Where a paper leaves a choice open, such as which majority to ask, the choice belongs in the event, not in the step:
`StartPolling` carries the majority `q` and the decree `d` as fields, `Next` offers one event for each choice, and the
model checker tries them all. The [Paxos chapter](single-decree-paxos.md#let-the-event-carry-the-papers-choices) shows
the technique.

By default a step sends at most one message, and the generated step returns an `Option<Message>`. A protocol whose step
sends more declares the capacity in its result type. Multi-Paxos does so because a leader sends a proposal to every
legislator in one step:

```tla
NodeOut == [node : Node, out : BSeq(Message, N)]
```

The outbox then becomes an array of `N` messages with a length, so the step still allocates nothing.

## What the generator proves before it writes

The rules above are syntactic. The generator also checks a set of *obligations* that no syntax can express, on every
node that the types admit, reachable or not, and with every event of each arm:

- the arm evaluates without error: no `CHOOSE` without a witness, no function applied outside its domain, and no
  `EXCEPT` at a key outside the domain it updates, which TLA+ would silently ignore;
- the next node lies in `Node`;
- the arm sends at most the outbox's capacity of messages, each in `Message`.

Nothing is written until every obligation holds, and a failure names the arm, the node and the event. In [Generating the
Rust](generating-the-rust.md), a vote for `e.from + 1` failed this way, on a node and an event that no election
produces. The obligations matter for the Rust because they are what allows the generated code to read arrays and narrow
integers without a path to a panic: every index and every narrowing is proved in range before the code exists.

Checking every node would be infeasible for large types, so the obligations, like `obligation_steps`, vary only
the fields that an arm reads and keep the others fixed. An arm whose read fields still have too many combinations is
checked through the results of the operators it calls, within a budget of 2 × 10⁸ evaluations per check by default,
which `gen --obligation_budget=<n>` changes. An arm that fits within neither stops generation, and the generator names
the arm and the size that exceeded the budget.

## The cluster has one shape

The cluster module must follow the shape that the election's `ElectionCluster` and Paxos's `SynodCluster` share, with
the names taken from the specification:

- the network `net` is a set of messages that holds every message ever sent;
- a delivery reads a message from `net` without removing it, which models loss, duplication and reordering at once;
- a crash is an event of the node, not an action of the cluster;
- a history variable may record what a claim needs and no node keeps, such as every vote ever cast;
- `Init` assigns each variable once;
- `Next` lets some node take a local event or a message addressed to it, through one action;
- that action binds `Step(nodes[p], e)` with `LET`, excludes steps that change no node and send nothing new, replaces
  node `p`, adds the messages sent to `net`, and assigns each history variable once.

The generator refuses any other shape and names the construct. A delivery that removes its message, `net' = net \ {e}`,
is refused, because it would model a network that delivers each message at most once, which no real network promises.

The fixed shape is what the rest of UltraState relies on. The generated cluster, its `actions` and `next`, and the
comparison `edges` all assume it, and the argument in
[Why a Proof Carries Over to the Rust](why-a-proof-carries-over.md) maps every behavior of a real network onto a `net`
that only grows.

## Every bound is a constant of the model

Every bound in the specification, such as `N`, `MaxBallot` or `MaxLog`, is a `CONSTANT` that the model's configuration
fixes. The generator reads the configuration that `tla-rs` checks, so the generated crate and the checked model share
their constants, and the crate's `constants.rs` holds the values that were checked. A crate for other values needs a new
model, a new generation and new checks, though, if the specification is proved, no new proof.

## What the subset buys

The subset restricts what you can write in the node module, and in exchange the generated core has properties that no
hand-written core can be relied on to keep. It is `no_std`, allocates nothing, forbids `unsafe` code, contains no
`panic!`, `unwrap` or `expect`, passes the workspace's lints with warnings denied, and builds for a bare-metal target.
Its release object is checked to hold no path to a panic at all.

Most protocols fit the subset with a few habits, each of which the examples use:

| You want | Write |
|---|---|
| an optional value | a sentinel outside the domain, such as `NoBallot == -1` |
| a choice the protocol leaves open | a field of the event, one event per choice |
| a counter without limit | a bounded range with a constant, recorded as a departure from the paper |
| a queue or a log | `BSeq(S, n)` with a constant capacity |
| a map | a function over a finite domain |
| a fact that no node keeps but a claim needs | a history variable in the cluster |
| several messages from one step | an outbox declared in `NodeOut` |
