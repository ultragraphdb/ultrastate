## ADDED Requirements

### Requirement: A core written in Lean
`ultrastate_graph` SHALL provide, in the Lake package
`UltrastateGraph` in the crate's directory, `Core`, a language embedded
in Lean for an algorithm's or a protocol's core: domains, `bool`, records,
fixed arrays, bounded sequences `Seq T N` with `len`, `get`, `set`, `last`,
`push`, `truncate`, `take`, `drop` and `append`, `Option`, enumerations
whose variants carry fields of any of these types, tokens and a bounded
outbox; expressions with Rust's meaning for every operator, `/` and `%` on
unsigned domains, and lexicographic comparison of records of domains;
`let`, `let mut` locals, assignment to locals, to the state's fields and to
elements of its arrays and sequences, `for` over the values of a domain
whose body may assign to locals declared before it, `emit` into the
outbox, and calls without recursion. A state field MAY be declared
`durable`, kept across a crash, or `ghost`, kept for proofs only; a ghost
field SHALL be read and assigned only by ghost updates and theorems, SHALL
NOT be generated, written by the codec, compared by the replay or digested
by the explorer, and the library SHALL prove that erasing ghost fields
leaves every other field's run unchanged. `Core.check` SHALL
type a program, decidably, and `Core.eval` SHALL give every program that
checks its meaning as a total Lean function; a core's theorems SHALL be
proved about `Core.eval`, directly or through a function proved equal to
it. A chart SHALL be expressible in `Core` with every construct of the
notation, its guards and actions `Core` functions, and its rules a
decidable predicate. The package SHALL depend on nothing but Lean's core
library, on a pinned toolchain, and SHALL be left out of the crate's Cargo
package.

#### Scenario: A core proved
- **WHEN** a core is written in `Core` and an invariant of every run of it is proved about `Core.eval`
- **THEN** `lake build` checks the proof, and the theorem depends on no axiom beyond `propext`, `Classical.choice` and
  `Quot.sound`

#### Scenario: A proof that trusts more than the kernel

- **WHEN** a theorem or an obligation of a core depends on `sorryAx`, on an axiom of `native_decide`, or on an axiom the
  model declares
- **THEN** the build fails, naming the theorem and the axiom, and nothing is generated

#### Scenario: A quorum counted

- **WHEN** a function counts, in a `let mut` local assigned inside a `for` over the node domain, the nodes whose vote it
  holds
- **THEN** `Core.check` accepts it, and the generated Rust iterates the domain's constant array of values with no
  construction and no unwrap

#### Scenario: A ghost field read by the protocol

- **WHEN** a `Core` action that is not a ghost update reads a ghost field
- **THEN** `Core.check` refuses it, naming the action and the field

#### Scenario: A program that does not type
- **WHEN** a `Core` function assigns a record to a field of an enumeration's type
- **THEN** `Core.check` refuses it, naming the function and the field, and nothing is generated

### Requirement: Domains, tokens and records
Every domain SHALL be declared with a lower bound, an upper bound and a
predicate in `Core`'s predicate language (comparisons between its
variables and with constants, `%` by a constant, `&&`, `||`, `!`); a domain
without both bounds, or whose bounds no Rust integer type holds, SHALL be
refused. A domain SHALL be generated as a newtype of the narrowest Rust
integer type that holds its bounds, with a private field and one
constructor returning `None` outside the domain. A domain bounded by
another value SHALL be a token whose only constructor is a method of that
value's type, carrying that value's identity, which the methods taking it
SHALL check, and lying within a fixed outer domain. Fields in a relation
SHALL form a record whose constructor checks the relation and whose every
assignment in `Core` is proved to keep it. Each generated constructor SHALL
be held to its Lean meaning over every value of a representation of up to
16 bits, and above that over its edges and 10,000 values drawn from a
recorded seed.

#### Scenario: A domain and its newtype
- **WHEN** a group's size is declared as `1 ≤ n ≤ 7` with `n % 2 = 1`
- **THEN** a `u8` newtype is generated whose constructor accepts exactly 1, 3, 5 and 7, which a check over all 256 values confirms

#### Scenario: An unbounded domain
- **WHEN** a domain is declared with no upper bound
- **THEN** it is refused, naming the domain and the missing bound

#### Scenario: A token of another owner
- **WHEN** a token minted by one configuration is passed to a method of another
- **THEN** the method refuses it

### Requirement: Size parameters

A core's theorems and obligations SHALL be proved for every value of each
of its size parameters' outer domains. A core MAY declare size parameters,
each with an outer domain; array lengths, sequence capacities and domains
MAY depend on them. The emitter SHALL print one module for each value
an example instantiates, and each SHALL be explored and replayed on its own.

#### Scenario: A theorem for every size

- **WHEN** a protocol's cluster size `n` is declared with `1 ≤ n ≤ 7` and `n % 2 = 1`
- **THEN** its safety theorem is proved for every such `n`, and the modules for the sizes the example instantiates are
  generated and checked separately

### Requirement: Obligations discharged before generation
The emitter SHALL print a core only when Lean has proved, for every
function, over every input of its domains and every state its records
admit: that every intermediate value lies within the representation
printed for it; that every index lies within its array; that every divisor
and modulus is not zero; that every shift is narrower than its operand;
that every value assigned to a domain or a record lies in it; that every
operation on a sequence keeps within its length and capacity, and the
outputs one step can emit fit the outbox; and that every `match` is
exhaustive. A core with an obligation unproved SHALL NOT be generated, and
the emitter SHALL name the obligation and the function.

#### Scenario: An overflow not ruled out
- **WHEN** a function adds two values whose domains allow a sum beyond the representation printed for it
- **THEN** the obligation that the sum fits cannot be proved, and the emitter refuses the core, naming the function and the obligation

#### Scenario: A log appended past its capacity

- **WHEN** an action pushes an entry onto a `Seq` whose length its guard does not bound below the capacity
- **THEN** the obligation that the push fits cannot be proved, and the emitter refuses the core, naming the action and
  the obligation

#### Scenario: Proved for every input
- **WHEN** the rotation `(v + g) % n` is written over a view, a group number and a group size whose domains bound the sum and exclude `n = 0`
- **THEN** its obligations are discharged from the domains, and the generated function needs no check at run time

### Requirement: A whole core generated as safe Rust
`lake exe emit` SHALL generate a core as one Rust module: its domains,
tokens, records and enumerations, its functions, its state with the
dispatch as a flat `match` on leaf and signal, its graph and coverage
marks, its trace codec and its exploration. The dispatch SHALL be the
library's flattening of the chart, proved in Lean equal to the notation's
hierarchical semantics for every chart that keeps the notation's rules.
The module SHALL forbid `unsafe`, allocate nothing, contain no `panic!`,
`unwrap`, `expect` or `unreachable!`, print every arithmetic operation and
shift in a form that cannot panic and that equals the mathematical result
where its obligation holds, index only where an obligation proves the index
in bounds, contain no path to a panic in its release object, pass the workspace's clippy lints,
be the same bytes on every host for the same core, and name on every item
the `Core` definition and the reference section it came from. It SHALL be
committed, held to the emitter's output on every pull request and
rewritten on request; a crate using it SHALL build and run its ordinary
tests without Lean. No Lean definition SHALL be generated from Rust. The
emitter SHALL also write the table from each reference section to its
`Core` definitions, generated items and theorems.

#### Scenario: A stale core
- **WHEN** a `Core` function is changed and the generated module is not written again
- **THEN** the check fails, naming the module, and `ULTRASTATE_REDRAW=1` writes it

#### Scenario: Safe and without failure paths
- **WHEN** the generated module of a core is compiled
- **THEN** it compiles under `#![forbid(unsafe_code)]`, and contains no allocation and no panicking construct

#### Scenario: A bounds check left in the binary

- **WHEN** the release object of a generated core refers to `panic_bounds_check`
- **THEN** the check fails, naming the core and the symbol

#### Scenario: Traced to the reference
- **WHEN** a reviewer looks up a section of the core's reference
- **THEN** the traceability table names the `Core` definitions implementing it, their generated items, and the theorems proving its claims

### Requirement: Explicit bounds and a generated exploration
A core SHALL declare in Lean the bounds it is explored within: its initial
states, the values of its size parameters and, for each field of its
events, a finite range inside its domain. Every choice the model leaves to
a node or its environment SHALL arrive as a field of an event, and a guard
SHALL refuse an event whose choice the protocol does not permit. Each
example's bounds SHALL be the largest that keep its default run exhaustive
within them and within its budget, as measured; an example MAY declare a
`full` tier of larger bounds, run on a schedule by `scripts/test-lean.sh
--full` and never on a pull request, only where coverage that matters needs
it, and its receipt SHALL name the tier of every line. The emitter SHALL generate an `ultrastate_sweep` model of the
generated core over those bounds, offering every event they allow from every state, with
the core's invariants, written as `Core` predicates and proved in Lean, as
`always` properties and its scenarios as `sometimes` properties.

#### Scenario: A choice as an event field

- **WHEN** Paxos's priest may start a ballot of any number above `lastTried`
- **THEN** the start event carries the ballot number, the explorer offers every number within the bounds, and the guard
  refuses those not above `lastTried` on both sides

#### Scenario: Within the budget

- **WHEN** an example's default run is made on a pull request
- **THEN** it is exhaustive within its declared bounds and finishes within its stated budget, and a `full` tier, if
  declared, does not run

#### Scenario: The bounds named
- **WHEN** a core is explored
- **THEN** the bounds it was explored within are those declared beside its model, and its receipt states them

### Requirement: A receipt for every core
Every generated core SHALL have a receipt, written by the emitter and the
replay: the core and its reference; each theorem and the axioms it depends
on; the obligations proved; the generator's version and the Lean
toolchain; the bounds explored, the states, the steps offered and
replayed, the outcomes covered and the mismatches; the Rust toolchain; and,
for each claim, whether it is proved, holds by construction, or was
explored within the bounds.

#### Scenario: A receipt read
- **WHEN** a core's back-to-back run passes
- **THEN** its receipt lists its theorems with only Lean's standard axioms, every obligation proved, as many steps replayed as offered, every outcome covered and no mismatch

### Requirement: Generated cores as fast as hand-written ones
A generated core's step SHALL be no slower, at the median of five runs,
than the same core written by hand in the same shape, measured first on
the spike's machine and recorded in `bench/results/`.

#### Scenario: Measured against hand-written
- **WHEN** the spike's machine is generated and its step benchmarked against its hand-written form
- **THEN** the generated step's median is no greater than the hand-written one's

### Requirement: The dispatch of hand-written machines held to the Lean semantics
The crate SHALL hold the dispatch `statechart!` generates for machines
declared in Rust to the Lean semantics. Its test machines that together use
every construct of the notation SHALL be written in `Core` and their
declarations emitted for the macro; random walks of each, dispatched with
a context that answers guards at random and records the guards asked and
the actions run, SHALL be replayed by the Lean semantics, which SHALL ask
the same guards in the same order, run the same actions, give the same
labels and reach the same leaf and history memory, which a machine SHALL
give read-only.

#### Scenario: The same steps in both
- **WHEN** the walks of the test machines are replayed by the Lean semantics
- **THEN** no step differs, and an outcome of every construct was taken

#### Scenario: A semantic difference
- **WHEN** the macro's dispatch is changed to run an entry action before the transition's action
- **THEN** the replay fails at the first step that takes such a transition, naming it and the actions each side ran

### Requirement: Protocols as clusters of cores
A protocol SHALL be modelled in Lean as a cluster: its network a `Core`
model with bounded domains (messages in flight as a bounded multiset,
delivered in any order, lost, duplicated or delayed, and lost when sent
while the network holds its bound; partitions; a node's crash, keeping only
its `durable` fields, and its restart, which sets every other field to its
declared initial value and enters the chart's declared restart state);
ghost fields of the cluster holding the history its theorems need;
and the cluster's step, one node's step on one delivered message or timer
with its outputs put in flight, or one network fault, defined from the
nodes' cores and the network. A protocol's theorems SHALL be proved over
every cluster the step can reach. Where a protocol declares its nodes
interchangeable, a theorem SHALL show that the cluster's step commutes with
renaming them. The network SHALL be generated as a core is, and the
cluster's bounds declared in Lean beside it.

#### Scenario: A protocol's safety proved over the cluster

- **WHEN** Paxos's Synod protocol is modelled among three priests over a lossy, reordering network with crashes
- **THEN** the theorem that no two different decrees are chosen is proved over every reachable cluster

#### Scenario: A send to a full network

- **WHEN** a node sends while the network holds its bound of messages
- **THEN** the message is lost, the protocol's safety theorems still hold, and the obligation that the send fits is
  proved

#### Scenario: Durable state declared
- **WHEN** a core's state has fields it does not declare durable
- **THEN** a crash in the cluster's step resets those fields, and a theorem that relied on them fails to prove

### Requirement: The big three generated from their papers

Paxos, Raft and Viewstamped Replication SHALL each be written in `Core` from
its paper (*The Part-Time Parliament* §2, §3 and its
appendix; *In Search of an Understandable Consensus Algorithm* §5; *Viewstamped Replication Revisited* §4), with a
traceability table from
each section in scope to its `Core` definitions, generated items and
theorems, and a list of every departure from the paper with its reason. A
value that a step would take past its domain's bound SHALL be an outcome of
its own that changes nothing and emits nothing, listed as a departure. Each
paper's safety claims SHALL be proved over every reachable cluster: for
Paxos, B1–B3 and the consistency of the Synod and of the Parliament; for
Raft, the five properties of its Figure 3; for Viewstamped Replication, the
claims of its §8.1 and §8.2. Each node SHALL keep across a crash exactly the
state its paper keeps. Each protocol SHALL be generated into the crate
generated, explored within declared bounds, replayed, and given a
receipt. Each protocol SHALL be an example in `examples/<protocol>/` with
three folders: `paper/` holding the publication, its scope, its claims and
its departures; `proof/` holding the Lean package; and `code/` holding the
generated crate, which SHALL build and test without Lean.

#### Scenario: An example followed from paper to code

- **WHEN** a reader opens `examples/raft/`
- **THEN** `paper/` holds the publication and the claims of its Figure 3, `proof/` the Lean package proving them, and
  `code/` the generated Rust with a traceability table that leads from each section back to `paper/` and forward to the
  generated items

#### Scenario: A paper's claim proved

- **WHEN** Raft's model is built
- **THEN** State Machine Safety is proved over every reachable cluster, and the traceability table names Figure 3 as the
  claim and §5.4 as the sections it rests on

#### Scenario: A departure not listed

- **WHEN** a model bounds a paper's term, ballot or view number
- **THEN** the bound and the outcome taken at it appear in the protocol's list of departures, and the obligation that
  the number stays in its domain is proved

#### Scenario: A bug of the paper's own kind

- **WHEN** Raft's generated core is changed to grant a vote to a candidate whose log is behind the voter's
- **THEN** its back-to-back run fails at the first such vote, and the model with the same change fails to prove Leader
  Completeness

## MODIFIED Requirements

### Requirement: Coverage outside the machine's state
A table beside the machine and outside its state SHALL count every state
entered, every initial transition and history followed, every
transition, internal transition and branch taken, and every signal no
state handled by the leaf it arrived in, safe across threads, with a
call to read it and one to reset it. Its counters SHALL be kept in
shards, one a thread up to a fixed number, each on cache lines of its
own, summed when read and cleared when reset, exact and allocating
nothing, so that threads counting at once do not contend: a thread SHALL
hold a shard no other live thread holds from its first count until it
exits, while one is free, and share one otherwise. Counting SHALL be
compiled only with the crate's `cover` feature, which users turn on for
their tests, and SHALL cost no instruction otherwise, nor in explored
builds (`--cfg ultrastate_explore`); the crate SHALL say whether it is on.
Counts SHALL be read only by coverage runs, processes of their own that
run their models one after another, since the table is one a machine
type in a process: a test target of its own, or, where the models are
written for a harnessed test binary, a test of it not run with the others
that another test runs the binary again to run alone.

#### Scenario: Counted in a checked build
- **WHEN** a machine dispatches in a build with the `cover` feature
- **THEN** the table counts each state entered and each outcome taken, and each signal ignored by the leaf it arrived in

#### Scenario: Nothing in production
- **WHEN** a machine is built without the `cover` feature
- **THEN** its dispatch's code has no reference to the counters, and the bench refuses to measure with the feature on

#### Scenario: Many threads counting
- **WHEN** eight threads dispatch one machine type with the `cover` feature
- **THEN** a dispatch costs at most twice what it costs on one thread, and the counts read are the exact sum of every thread's

#### Scenario: Nothing counted in an exploration
- **WHEN** a machine is built with the `cover` feature under `--cfg ultrastate_explore`
- **THEN** its dispatch counts nothing, the crate says counting is off, and a coverage run fails, saying why

#### Scenario: A shard a thread

- **WHEN** sixteen threads count at once, and then a seventeenth with sixteen others
- **THEN** the sixteen hold sixteen shards, the seventeenth shares one, and a thread's shard is free again once it exits
