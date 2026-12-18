# How the Comparison Works

In Part 1 you ran five checks on your election, saw each of them pass, and planted two errors that some of them caught
and others missed. This chapter explains what each check establishes and why, taken together, they justify the claim
that the generated Rust does exactly what the specification says. The [next chapter](why-a-proof-carries-over.md)
builds on this to show why a proof about the specification also holds for the Rust.

## What "the same" means

The specification and the crate live in different worlds. `tla-rs` evaluates the specification on TLA+ values: records,
sets, functions and unbounded integers. The crate computes on Rust values: structs, bit sets packed into a `u8`, and
integers of eight bits. Before the two can be compared, every Rust value needs a meaning in TLA+.

That meaning is a function called **α**, which the generator writes into the check crate. It maps a struct to a
record, an array to a function, a bit set to a set, and an integer to itself, so that α of the node
`Node { me: 0, vote: 0, backers: 1, leader: false }` is the record `[me |-> 0, vote |-> 0, backers |-> {0},
leader |-> FALSE]`. Its inverse, `decode`, turns a TLA+ value back into the Rust value that stands for it. Every
comparison in this chapter runs through α: a Rust result agrees with a TLA+ result when α maps the one onto the other.

This places a burden on α itself, because a comparison through α can only see what α sees. If α ignored a field, two
Rust nodes that differ in that field would look identical in TLA+, and an error confined to that field would pass
every comparison unnoticed. So α must be *one-to-one*: no two Rust values may have the same image. The check `alpha`
establishes this for every type small enough to enumerate, up to 2¹⁶ values; in the election, that includes `Node`
with its 192 values and `Event` with its 23. It builds every value of each such type, structs and unions through the
crate's own checked constructors, maps each through α, and confirms that no two images coincide, that the images
number exactly as many as the TLA+ set the type stands for, that each image lies in that set, and that `decode` gives
back the value it started from. It also confirms that α of `init_node(p)` is `InitNode(p)` for every node, so the two
sides start from the same place.

Larger types, such as the state of a whole cluster, cannot be enumerated. For them, `edges` confirms on every reachable
state that `decode` gives the state back from its image, so no two reachable states share one. For values of these
types that no reachable state holds, the receipt lists one-to-one as unchecked.

Since the constructors are tried with candidates outside the type as well, the count also catches a constructor that
admits a value the specification does not, such as a campaign that asks node 3.

## Comparing the reachable states

Three checks work on the states that the cluster can reach, exploring them as the model checker did.

**`plain`** explores the generated cluster on its own, with `ultrastate_sweep`, and evaluates your claims, compiled to
Rust, in every state. It involves no TLA+ at all. It shows that the Rust cluster satisfies the claims, but not that it
agrees with the specification, which is why the planted error in Part 1, a vote that replaced the earlier ones, passed
it: losing votes never produces a second leader.

**`steps`** compares single steps. Whenever the exploration applies `step` to a node and an event, the check asks
`tla-rs` to evaluate `Step` on α of the same node and event, and compares the results through α, both the next node
and the messages sent. It does so once for each distinct pair; in the election, 417 pairs cover every step the
exploration takes. This is where the planted vote error failed, at the first node that held a vote and received
another.

**`edges`** compares whole states. The cluster around the nodes is generated too, with its network and its rule for
delivering messages, and a step of the cluster is more than a step of one node. So for every reachable state, the check
computes the successors of the generated cluster, maps them through α, and compares that set with the successors that
`tla-rs` computes from α of the state under `Next`. It also compares the initial states.

Equal initial states and equal successor sets in every reachable state have a strong consequence. By induction over the
distance from the start, every state the Rust cluster reaches is the image of a state the specification reaches, and
the reverse; and every transition of the one is the image of a transition of the other. The two reachable state graphs
are the same graph, seen through α. Every claim checked on the specification therefore holds of the Rust cluster within
the model, and this holds for claims about whole behaviors as well as for invariants.

The comparison runs in both directions on purpose. A Rust cluster with *fewer* transitions than the specification, one
in which some event is silently ignored, could satisfy every safety claim and still be wrong, and the claims would hold
of it only because it can do less. Equality rules out such an omission as firmly as it rules out a forbidden step.

Both explorations recognize a state by a fingerprint, a 64-bit hash, so a collision could make one of them drop a
reachable state. A collision on one side only would leave the two sides with different numbers of states, and the
receipt records that the numbers are equal. Collisions on both sides at once could go unnoticed, and the receipt states
that it assumes they do not occur.

## Comparing the states nobody reaches

The reachable states run out in two situations. Some protocols have too many states to explore at all, and a proof,
the subject of the [next chapter](why-a-proof-carries-over.md), speaks of every size, including sizes that no
exploration reaches. In both cases nobody can compute which nodes are reachable, so what is needed is that `step`
equals `Step` on *every* node and every event, reachable or not.

**`obligation_steps`** establishes exactly that. The difficulty is the number of nodes. The election's `Node` has 192
values and 23 events, which is easily enumerated, but a single-decree Paxos crate for three nodes, 50 ballots and two
decrees has 7.5 × 10¹⁵ nodes, and no computer visits them all. The check succeeds anyway because an arm of `Step` does
not look at the whole node.

Take the arm `Win`. It reads `backers` and nothing else, and the fields it does not read, `me`, `vote` and `leader`, it
can only treat in two ways: keep a field as it was given, or overwrite it with a value computed from the event and
`backers` alone. It cannot compute anything from the unread fields, because it never looks at them. The same holds of
every arm, on both sides. Fix the event and the values of the fields an arm reads, and everything else the arm does is
fixed too: which messages it sends, and, for each part of each unread field, whether it keeps that part or writes a
value that is now a constant, and which constant.

That observation reduces the infinite-looking question to a finite one. For each arm, the check enumerates every value
of the fields the arm reads and every event of the arm, and for each it runs the comparison on *two* nodes whose unread
fields differ in every part that can take two values. If `step` and `Step` agree on both nodes, they agree on every node
with the same read fields:

| `step` | `Step` | Agreement on both nodes means |
|---|---|---|
| keeps the part | keeps the part | the same result on every node |
| writes constant *c* | writes constant *d* | *c* = *d*, so the same on every node |
| keeps the part | writes constant *d* | both nodes hold *d* in that part, impossible since they differ |
| writes constant *c* | keeps the part | impossible for the same reason |

One node would not be enough. Suppose the Rust `Crash` forgot to reset `leader`. On a node whose `leader` is already
`FALSE`, keeping the field and resetting it give the same answer, and the error hides; the second node, with `leader`
set to `TRUE`, exposes it.

The argument depends on one premise: that each arm of `step` reads no field that the same arm of `Step` does not read.
The second planted error in Part 1 broke this premise, letting `Win` read `me` and `vote`, and it passed every
comparison on reachable states, because on those states the extra condition always held. So the check establishes the
premise separately, with two independent programs. One finds the fields each arm of `Step` reads, from the parsed
specification. The other finds the fields each arm of `step` reads, from the generated source. Both err on the safe
side, counting anything they do not recognize as a read of the whole node, and the check fails if the Rust reads more
than the specification.

Reading the source as ordinary Rust is sound only if the source means what it appears to mean. The analysis therefore
refuses source in which that reading could be wrong, for example `unsafe` code, statics, foreign functions, conditional
compilation, macros other than assertions, traits, renaming imports, and getters that do not return their field. A
generated crate contains none of these. As a further cross-check, each arm runs on 20,000 random nodes with the unread
fields drawn twice: the arm must give the same result on both draws, and `step` must agree with `Step` on both.

An arm that reads many fields can still be too large to enumerate, such as Paxos's `StartPolling`, whose votes take
3,652,264 values at 50 ballots. For such arms the check evaluates `Step` once per class of values that the specification
cannot tell apart, but still runs the Rust `step` on every value, so nothing is assumed about the Rust. The full
argument is in [Why the proof holds for the
Rust](https://github.com/ultragraphdb/ultrastate/blob/main/docs/PROOF_TRANSFER.md#lemma-2-why-finitely-many-comparisons-decide-every-node).

## The checks together

Each check answers a different question, and the gaps of one are covered by another:

| Check | The question it answers | It covers | It alone would miss |
|---|---|---|---|
| `alpha` | Does α show every difference between Rust values, and do both sides start alike? | every value of each small type | everything about steps |
| `plain` | Do the claims hold of the Rust cluster? | every reachable state | a wrong step that breaks no claim |
| `steps` | Does each step the exploration takes agree with `Step`? | every pair the exploration applies | a wrong cluster around correct steps |
| `edges` | Does the Rust cluster have exactly the specification's transitions? | every reachable state | a wrong step on a node no execution reaches |
| `obligation_steps` | Does `step` equal `Step` everywhere? | every node and every event at the crate's size | an error in the generated cluster around `step`, such as its network |

None of these checks trusts the generator. They examine its output, crate by crate, and a generator error that
changes what `step` or the cluster computes fails that crate's checks. This is why a changed specification or a
changed model needs a new run, and why a crate checked for three nodes says nothing yet about a crate generated for
five.

The receipt ties the results to the files. It records the SHA-256 of each module the model reads and of the generated
core, so `make check-receipts` can tell, without running any check, whether the committed files still match those that
were checked. It compares hashes only: a receipt is trusted to have been written by a passing run, unless you run the
checks again.

## What the comparison relies on

The checks are programs, and some things they take on trust: that `tla-rs` evaluates `Step` and `Next` correctly, that
the two read analyses find every read, that the check crate itself has not been edited by hand, and that the compiler
builds the checked source and the running program alike. The checks look for the mistakes a generator could make, not
for Rust written to deceive them.

## Check your understanding

<details>
<summary>Why must α be one-to-one, and what could go wrong if it were not?</summary>

The comparisons see the Rust only through α. If two Rust values had the same image, a step that produced the wrong one
of them would agree with the specification, and the error would pass every comparison.

</details>

<details>
<summary><code>edges</code> passes on every reachable state. Why is <code>obligation_steps</code> still
needed?</summary>

`edges` says nothing about nodes that no execution of the model reaches. Those matter for a crate too large to explore,
and for a proof, which speaks of every size. The second planted error in Part 1 passed `edges` and failed
`obligation_steps`.

</details>

<details>
<summary>An arm reads no field at all. How many comparisons does <code>obligation_steps</code> make for it, per
event?</summary>

Two: one for each filling of the unread fields. The values of the read fields are fixed, since there are none, so the
two fillings decide every node.

</details>

## What comes next

The comparison shows that the Rust does what the specification says, at the crate's size. The next chapter shows how
that fact, together with a proof about the specification, extends to every execution of a program built on the crate.

