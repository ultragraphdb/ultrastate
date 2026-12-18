# Writing the Specification

In this chapter, you write the election's specification from an empty file: first what one node does, then
how the nodes and the network act together. The chapter explains each piece of TLA+ when the protocol needs
it, and [a table at the end](#the-notation) collects the notation.

TLA+ describes a system by its *behaviors*: sequences of states, where a state assigns a value to each variable. A
specification is a formula that says which behaviors are allowed, through an initial condition and a relation between
each state and the next. The language is untyped set theory and first-order logic, with a little temporal logic to join
the two.

Create a folder `my-election` in the repository for your files, and run every command from the repository's
folder.

## Start a module

A TLA+ file holds one module of the same name. Create `my-election/ElectionNode.tla`:

```tla
---- MODULE ElectionNode ----
EXTENDS Integers, FiniteSets

CONSTANTS N, Buggy
====
```

`EXTENDS` imports modules: `Integers` for arithmetic, `FiniteSets` for counting. `N` is the number of nodes,
and `Buggy` switches on the deliberate bug. A model gives both their values later.

The line `====` ends the module. Add the following definitions above it, in order.

## Name the nodes

```tla
Id == 0..(N - 1)
NoVote == -1
```

`==` defines a name; a single `=` compares two values. `Id` is the set of node numbers, {0, 1, 2} for three
nodes. `NoVote` marks a node that has not voted: TLA+ has no `Option`, so a value outside `Id` replaces `None`.

## Describe a node

```tla
Node == [me : Id,
         vote : Id \cup {NoVote},
         backers : SUBSET Id,
         leader : BOOLEAN]
```

TLA+ has no types; sets replace them. `Node` is the set of all records with these four fields:

- `me` is the node's own number.
- `vote` is the node it voted for, or `NoVote`. `\cup` joins two sets.
- `backers` holds the nodes whose votes it has received. `SUBSET Id` is the set of all subsets of `Id`, so
  `backers` is itself a set.
- `leader` says whether the node leads.

Three nodes allow 3 × 4 × 8 × 2 = 192 different records. UltraState needs finite sets, because it derives the
Rust types from them.

Every node starts without votes:

```tla
InitNode(p) == [me |-> p, vote |-> NoVote, backers |-> {}, leader |-> FALSE]
```

Do not confuse `:` with `|->`. After `:` stands the set of a field's possible values, as in a Rust `struct`
definition. After `|->` stands one value, as in a `struct` literal.

## List the events

A node acts only on events. Every message is an event, and so is everything else that can happen to a node:

```tla
Message == [tag : {"Ask", "Grant"}, to : Id, from : Id]
LocalEvent == [tag : {"Campaign"}, to : Id] \cup [tag : {"Win", "Crash"}]
Event == LocalEvent \cup Message
```

In Rust, `Event` would be an `enum`, and `tag` names the variant:

| Event | Meaning |
|---|---|
| `Ask` | node `from` asks for a vote |
| `Grant` | node `from` grants its vote |
| `Campaign` | the node asks node `to` for a vote |
| `Win` | the node counts its votes |
| `Crash` | the node crashes and restarts |

List the failures too. If the specification omits crashes, no check can find what a crash breaks.

## Decide each step

Start with three helpers:

```tla
IsMajority(q) == 2 * Cardinality(q) > N

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]
```

`Cardinality` counts a set's elements, and `<<…>>` encloses a sequence. `Quiet` and `Send` build the result of
a step: the next node and the messages it sends, here none or one.

`Step` takes a node `s` and an event `e` to that result. It holds the whole protocol:

```tla
Step(s, e) ==
  CASE e.tag = "Campaign" ->
         IF s.vote = NoVote \/ s.vote = s.me
         THEN Send([s EXCEPT !.vote = s.me, !.backers = @ \cup {s.me}],
                   [tag |-> "Ask", to |-> e.to, from |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Ask" ->
         IF s.vote = NoVote \/ s.vote = e.from
         THEN Send([s EXCEPT !.vote = e.from],
                   [tag |-> "Grant", to |-> e.from, from |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Grant" ->
         Quiet([s EXCEPT !.backers = @ \cup {e.from}])
    [] e.tag = "Win" ->
         IF IsMajority(s.backers) THEN Quiet([s EXCEPT !.leader = TRUE])
         ELSE Quiet(s)
    [] e.tag = "Crash" ->
         Quiet([s EXCEPT !.vote = IF Buggy THEN NoVote ELSE @,
                         !.backers = {}, !.leader = FALSE])
```

`CASE` works like `match`, and `[]` separates the arms. `\/` means "or". `[s EXCEPT !.vote = s.me]` copies `s`
with a new `vote`, like `Node { vote: s.me, ..s }` in Rust. `@` stands for the field's old value.

The arms say:

- **Campaign.** A node that has not voted votes for itself and asks node `to`. A node that voted for itself
  may campaign again, to ask another node.
- **Ask.** A node that has not voted grants its vote. Asked again by the same node, it repeats the grant, since
  the network may have lost the first.
- **Grant.** The node records the vote.
- **Win.** With a majority, the node leads.
- **Crash.** The node keeps its vote, which it has stored, and loses the rest. With the bug, it loses the vote
  too.

`Step` must answer every event in every state. `Quiet(s)` answers where nothing should happen. `Step` is an ordinary
deterministic function, and it has to be: it becomes a Rust function.

## Try the step

You can run `Step` before you write the rest. Create `my-election/Try.tla`:

```tla
---- MODULE Try ----
EXTENDS ElectionNode, TLC

ASSUME PrintT(Step(InitNode(0), [tag |-> "Campaign", to |-> 1]))
ASSUME PrintT(Step(InitNode(0), [tag |-> "Win"]))
====
```

`PrintT` prints a value, and `ASSUME` makes `tla-rs` evaluate it. Set the constants in `my-election/Try.cfg`:

```text
CONSTANTS
  N = 3
  Buggy = FALSE
```

Then run the module:

```sh
tla-rs my-election/Try.tla
```

The output contains both results:

```text
[ node |-> [me |-> 0, vote |-> 0, backers |-> {0}, leader |-> FALSE],
  out |-> <<[tag |-> "Ask", to |-> 1, from |-> 0]>> ]
[ node |-> [me |-> 0, vote |-> -1, backers |-> {}, leader |-> FALSE],
  out |-> <<>> ]
```

On `Campaign`, node 0 votes for itself and asks node 1. On `Win`, it lacks a majority and changes nothing.

## Connect the nodes

The second module joins the nodes to a network. Create `my-election/ElectionCluster.tla`:

```tla
---- MODULE ElectionCluster ----
EXTENDS ElectionNode

VARIABLES nodes, net
vars == <<nodes, net>>
====
```

The variables hold the state of the whole system: `nodes` maps each id to its node, and `net` is the set of all
messages sent so far. Again, add the following definitions above `====`.

At the start, no node has voted and no message exists:

```tla
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
```

`/\` means "and". In a list like this one, the `/\` signs must align. `[p \in Id |-> InitNode(p)]` is a function
that maps each `p` in `Id` to the node `InitNode(p)`, and `nodes[p]` looks one up.

## Describe one step of the system

```tla
Range(sq) == {sq[i] : i \in DOMAIN sq}

Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
```

`Range` turns a sequence into a set; `DOMAIN sq` holds the sequence's indexes. `Take(p, e)` says that node `p`
takes event `e`. A prime marks the value after the step: `nodes` is now, `nodes'` is next. The three lines
say:

1. The step changes the node or sends a new message. `#` means "differs from", `~` means "not". This line
   excludes steps that change nothing.
2. Node `p` becomes `r.node`, and the other nodes stay the same.
3. The messages join `net`.

`Take` does not compute a next state. It is a predicate over two states, true when `nodes'` and `net'` relate to
`nodes` and `net` in this way. TLA+ calls such a predicate an *action*.

No message ever leaves `net`. That models the faulty network: any message may arrive late, out of order, twice
or never.

```tla
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars
```

`\E` means "there is". In each step, some node takes a local event or receives a message addressed to it.
`Next` leaves open which: it is the system's only source of nondeterminism, and the model checker follows every
choice. `Spec` sums up the system. `[][Next]_vars` means `[](Next \/ UNCHANGED vars)`: every step satisfies `Next` or
leaves all variables unchanged. A step of the second kind is called *stuttering*. Allowing it lets a more detailed
specification implement a simpler one, which the [Paxos chapter](single-decree-paxos.md) relies on.

## State the claims

```tla
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message

OneLeader == \A p, q \in Id :
               (nodes[p].leader /\ nodes[q].leader) => p = q
```

`TypeOK` replaces the compiler's type check: every node is a `Node`, and every message a `Message`.
`[Id -> Node]` is the set of all functions from `Id` to `Node`.

`OneLeader` states the protocol's promise. `\A` means "for all", and `=>` means "implies": if `p` and `q` both
lead, they are the same node.

UltraState checks only what you claim. Neither claim says that an election finds a leader, and it may not: if
every node votes for itself, none can win.

## Choose a model

The specification covers any number of nodes, but a check needs a fixed one. Create the model
`my-election/ElectionCluster.cfg`:

```text
CONSTANTS
  N = 3
  Buggy = FALSE
SPECIFICATION Spec
INVARIANT TypeOK OneLeader
```

`SPECIFICATION` names the system to explore, and `INVARIANT` the claims that must hold in every state. Run the
check:

```sh
tla-rs my-election/ElectionCluster.tla
```

```text
Model checking completed. No error has been found.
175582 states generated, 16415 distinct states found, 0 states left on queue.
```

[*Getting Started*](getting-started.md) gave the same numbers: you have written the same protocol. Set
`Buggy = TRUE` and run the check again to see the second leader return, then set it back.

## Keep to the subset

UltraState generates Rust from a subset of TLA+, with these main rules:

- Every field of a node or message has a finite set of values.
- Each kind of event has its own tag.
- `Step` gives exactly one result for every event in every state. It uses no primes and no recursion.
- The cluster has the shape of `Init`, `Take` and `Next` above, and `net` keeps every message.

The generator refuses a specification that breaks a rule, and names the place. For `vote : Nat`, the set of all
natural numbers, it answers:

```text
gen: ElectionNode.tla:10:17: the field vote ranges over Nat, which has no upper bound
```

The [full rules](https://github.com/ultragraphdb/ultrastate/blob/main/openspec/specs/tla_core/spec.md) describe
the subset.

## The notation

| TLA+ | Meaning | Closest Rust |
|---|---|---|
| `Name == …` | definition | `const` or `fn` |
| `a = b`, `a # b` | equal, different | `a == b`, `a != b` |
| `/\`, `\/`, `~` | and, or, not | `&&`, `\|\|`, `!` |
| `=>` | implies | `!a \|\| b` |
| `{1, 2}`, `0..2` | set, set of integers | `HashSet`, `0..=2` |
| `\in`, `\subseteq`, `\cup` | element of, subset of, union | `contains`, `is_subset`, `union` |
| `SUBSET S` | set of all subsets of `S` | |
| `{f(x) : x \in S}` | set of every `f(x)` | `iter().map(…)` |
| `[a : S]` | set of records | `struct` definition |
| `[a \|-> 1]` | record | `struct` literal |
| `[r EXCEPT !.a = 2]` | changed copy | `R { a: 2, ..r }` |
| `[p \in S \|-> v]`, `f[p]` | function, its value at `p` | map or array, `f[p]` |
| `<<a, b>>` | sequence | `Vec` |
| `CASE … [] …` | choice | `match` |
| `LET … IN …` | local definition | `let` |
| `\A x \in S : …` | for all | `iter().all(…)` |
| `\E x \in S : …` | there is | `iter().any(…)` |
| `x'` | value after the step | |
| `[]P` | `P` holds in every state of a behavior | |
| `[][A]_v` | every step satisfies `A` or leaves `v` unchanged | |

## What comes next

Your specification passes its check. The next chapter examines what the check covers, and how to read its
answer when a claim fails.
