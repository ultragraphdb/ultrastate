# tla_core Specification

## Purpose
The executable subset of TLA+ in which a protocol's implementation and its cluster are specified, so that
Rust can be generated from them: a node as one value of a finite record type, events as a finite set of tagged
records, and a pure, total step.

## Requirements
### Requirement: A node is one value of a finite record type
An implementation specification SHALL define a set `Node` of records that gives the node's type.
Each field's domain SHALL be finite and built from:
- declared integer ranges with both bounds;
- enumerations of strings;
- records;
- functions over finite domains;
- subsets of finite domains;
- sequences with a declared capacity, written `BSeq(S, n)`: the sequences over `S` of length at
  most `n`, defined in the library module `BoundedSeq`. A spec SHALL copy the module unchanged
  from `crates/ultrastate_tla/tla/BoundedSeq.tla` into its `lib/` folder; `n` SHALL be a constant.

A domain that needs "none" SHALL declare a sentinel beside it, such as `NoBallot == -1` with
`OptBallot == Ballot \cup {NoBallot}`.

#### Scenario: The Synod priest's type
- **WHEN** the subset checker reads `examples/paxos/paxos_single/spec/SynodPriest.tla`
- **THEN** it accepts `Node` and reports each field with its domain and bounds

#### Scenario: An unbounded field
- **WHEN** a field of `Node` ranges over `Nat`
- **THEN** the checker refuses the module and names the field and its domain

#### Scenario: A redefined BSeq
- **WHEN** a spec defines `BSeq` other than as `BoundedSeq` does
- **THEN** the checker refuses the module and names the definition

### Requirement: Events are a finite set of tagged records
An implementation specification SHALL define `Event` as a finite union of record sets, each
tagged by a distinct string `tag`. A received message SHALL be an event of the same shape as the
message.

#### Scenario: Tags are distinct
- **WHEN** two record sets in `Event` carry the same tag
- **THEN** the checker refuses the module and names the tag

### Requirement: The step is a pure, total, deterministic operator
`Step(s, e)` SHALL return `[node |-> s2, out |-> m]`, with `s2` in `Node` and `m` a sequence of at
most the outbox's capacity of messages. The capacity is `n` when the step's result type
`NodeOut == [node : Node, out : BSeq(Message, n)]` declares it, and one otherwise. A model's
configuration may replace `NodeOut` for `tla-rs`; the types and the capacity come from `NodeOut`
as the specification writes it, and every other replacement is followed. It SHALL have exactly one result for every event in every
state. An event whose action is not enabled SHALL return the state unchanged with no messages.
The step SHALL use only:
- `IF`, `CASE` and `LET`;
- record and function update;
- `\A` and `\E` bounded by declared domains;
- set operations on bounded sets;
- `CHOOSE` over a declared domain, picking its least or greatest element.

It SHALL NOT use unbounded quantifiers, recursion, `ENABLED`, temporal operators or primed
variables.

#### Scenario: A primed variable in the step
- **WHEN** `Step` or an operator it calls contains a primed variable
- **THEN** the checker refuses the module and names the construct and its location

#### Scenario: Composition in a cluster
- **WHEN** a cluster spec applies `Step` to `nodes[p]` with `EXCEPT`
- **THEN** `tla-rs` checks the cluster without any change to the node spec

### Requirement: A cluster spec in TLA-core
A cluster specification SHALL be in `TLA-core`:
- the network is a subset of the finite `Message` set, holding every message ever sent;
- a delivery reads a message without removing it, which models loss, duplication and reordering;
- a crash is an event of the node;
- a history variable records what the protocol spec needs and a node does not keep;
- a step that changes no node and sends no new message is left out.

The cluster SHALL have the shape `SynodCluster.tla` writes, its names taken from the spec:
- `Init` assigns each variable once;
- `Next == \E p \in <node ids> : \/ \E e \in <local events> : <A>(p, e) \/ \E m \in net : m.to = p /\ <A>(p, m)`,
  the addressee field named by the spec;
- the action `<A>(p, e)` binds `Step(nodes[p], e)` by `LET`, guards on
  `r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)`, and assigns
  `nodes' = [nodes EXCEPT ![p] = r.node]`, `net'` the union of `net` and `Range(r.out)`, and
  each other variable once, unprimed on the right.

The checker SHALL refuse any other shape, naming the construct and its location.

#### Scenario: The Synod cluster
- **WHEN** the checker reads `SynodCluster.tla`
- **THEN** it accepts the module, and `net` has a finite domain whose size it reports

#### Scenario: A delivery that removes its message
- **WHEN** the action assigns `net' = net \ {e}`
- **THEN** the checker refuses the cluster and names the update and its location

### Requirement: Size parameters are constants fixed per instance
Every bound SHALL be a `CONSTANT` fixed by the model's configuration. The checker SHALL take the
constants from the config `tla-rs` checks, so the generated code and the checked model share them.

#### Scenario: Constants from the checked model
- **WHEN** the generator runs on `MCSynodCluster.cfg`
- **THEN** the generated constants are `N = 3`, `MaxBallot = 1`, `MaxDecree = 1`, as `tla-rs` checked them

