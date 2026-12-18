# Beyond the Bounds: Proof

The director has read the list of gaps and asks the obvious question: "We are going to run five servers. You checked
three. How do you know it works with five?"

The check visited all 18,182,118 states of its model and found no violation. Every one of those states has three
servers, two rounds and a list of one line. The theater will run five servers, hundreds of rounds and thousands of
lines. About those, the check says nothing.

This is the gap the last chapter deferred, and the most serious one. This chapter closes it: by the end, VSR is shown
never to lose a sale for any odd number of servers and any number of rounds and lines, without exploring a single
further state.

## Why a larger model does not help

The [VSR chapter](viewstamped-replication.md) showed how far a larger model gets. With three servers, a third round and
two servers that may crash, the exploration had used 34 GB of memory after 70 seconds and was not finished. Five
servers allow far more interleavings.

Even with unlimited hardware, a model ends somewhere and the theater does not. Five servers and three rounds say nothing
about a fourth round, or about the seven servers the theater may want next year. The flaw in the paper lay just outside
a model of 115 million states. Exploring more states only moves the boundary. What is needed is an argument about
states that were never visited.

## Induction over steps

The argument is induction over the steps of a behavior. To show that a predicate *I* holds in every reachable state,
show two things:

1. **Initiation.** *I* holds in every initial state.
2. **Consecution.** For *any* state in which *I* holds, and *any* step that `Next` allows from it, *I* holds afterwards.

Every reachable state is then covered, however long the behavior that reaches it. Unlike a model check, the argument
never follows a behavior. It looks at one step, the state before and the state after, and counts neither rounds nor
lines nor, if the argument is written well, servers.

## First attempt: prove the claim directly

Take the claim that matters to the director. The specification calls it `CommittedSurvives`: a line that was committed
is on the list of every server that works normally in a later round.

Initiation is immediate: nothing has been committed. For consecution, take five servers in this state:

- Ann's line is on the lists of servers 0, 1 and 2, a majority, so it is committed.
- Server 3 is about to lead a later round. It holds the letters (`DoViewChange`) of servers 2, 3 and 4, and all three
  report an empty list.

`CommittedSurvives` holds here: nobody works in the later round yet, so nobody there lacks Ann's line. Now take one
step: server 3 starts its round from the three letters, with an empty list. The claim is false afterwards, and
consecution fails.

No real execution reaches this state. Server 2 has Ann's line and would have put it in its letter. But nothing in the claim says
so. Consecution quantifies over *every* state that satisfies *I*, reachable or not, and here *I* says nothing about
what letters contain. The state is a *counterexample to induction*: the claim is invariant, but not
inductive.

## Strengthen the invariant

The remedy is to prove more. A stronger invariant is harder to establish, but it gives every step more to rely on. The
missing fact, "server 2 would have put it in its letter", is exactly such a strengthening.

For VSR, three conjuncts carry most of the weight:

1. **A server that has confirmed a line never falls behind the round in which it did so.** This is the promise.
2. **A letter contains every line its sender ever confirmed,** except lines that can no longer commit.
3. **When a round starts, its list contains every line from earlier rounds that committed or can still commit.**

A line can no longer commit when enough servers have moved to later rounds without confirming it that no majority
remains for it. This is the idea from Paxos: what matters is not only what has been decided, but what still *can* be.

Retry the step. Server 3 holds letters from a majority, and Ann's line was confirmed by a majority. The two majorities
share a server, here server 2, and by the second conjunct its letter contains Ann's line. Server 3 cannot start with an
empty list, the third conjunct survives the step, and `CommittedSurvives` follows from it.

The number of servers never entered the argument. It needs only that two majorities share a server, which holds for
three, five or seven.

An invariant that satisfies initiation and consecution is an *inductive invariant*. Finding it is the real work of a
proof. No tool finds it for you, and writing it down amounts to understanding why the protocol works.

## The flaw in the paper, once more

Apply the invariant to the paper's version, in which a server forgets its round in a crash. Which conjunct breaks?

The first, immediately. Server 2 has confirmed a line in round 5, crashes, and comes back believing it is in round 0.
No other step is needed. In the proof, the conjunct reads:

```tla
  /\ m.tag = "PrepareOk" =>
       /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ m.to = Primary(m.v)
       /\ ns[m.i].view >= m.v
       /\ ns[m.i].view = m.v => ns[m.i].status # "viewChange"
```

`PrepareOk` is the message by which a server confirms a line. The third row says that its sender `m.i` is at least
in the round `m.v` the message names. After the crash, the sender is in round 0 and the message says 5.

Compare the model check. To expose the flaw, it needed two crashing servers and a long behavior, and a model without the
second crash did not find it at all. The proof fails at a *single* crash, in a single step. It does not report that a
seat will be sold twice, only that this conjunct no longer holds. But it points at the exact place, and it raises the
right question: what ensures that a server still knows its round?

A failed proof step does not mean the protocol is wrong; the invariant may be. The two tools fail in opposite ways. A
model check produces concrete counterexamples but misses what lies outside its bounds. A proof misses nothing, but a
failure may reflect a weak invariant rather than a bug. Use both, the model check first, because it answers in minutes.

## Let a machine check it

A proof on paper can be wrong. "An informal discussion" was where the trouble with VSR began. So the proof is written as
precisely as the specification, and the TLA+ proof system, TLAPS, checks it against the same modules that the model
checker reads.

[`VsrProof.tla`](https://github.com/ultragraphdb/ultrastate/blob/main/examples/vsr/proof/VsrProof.tla) states initiation
and consecution as lemmas:

```tla
LEMMA InitHolds == Init => VsrInv
LEMMA NextHolds == VsrInv /\ [Next]_vars => VsrInv'
```

`VsrInv` is the inductive invariant, all conjuncts together. `VsrInv'` is the same formula evaluated in the state after
the step. The two lemmas yield the theorem, where `[]` means "always":

```tla
THEOREM VsrInvariant == Spec => []VsrInv
BY InitHolds, NextHolds, PTL DEF Spec
```

`PTL` invokes propositional temporal logic, which turns initiation and consecution into `[]VsrInv`. Nearly all the
remaining work is in `NextHolds`, which must be shown for every kind of event: a request, a letter, a crash. The
proof runs to about 3,000 lines, for a specification of a few hundred. A person writes it step by step; TLAPS discharges
each step through its back-end provers and names any it cannot.

You need TLAPS only to write or recheck a proof. The
[proof's README](https://github.com/ultragraphdb/ultrastate/blob/main/examples/vsr/proof/README.md) explains how to
install it.

## Read the assumptions

"For every number of servers" is what the director wants to hear. It is not what the theorem says. Every proof rests on
assumptions, and this one states them at the top:

```tla
ASSUME Constants == /\ N \in Nat
                    /\ N % 2 = 1
                    /\ MaxView \in Nat
                    /\ MaxLog \in Nat
                    /\ MaxOp \in Nat
                    /\ MaxNonce \in Nat
                    /\ DiskView = TRUE
                    /\ Buggy = FALSE
```

`DiskView = TRUE` is the repair, as expected. The second row is the surprise: `N % 2 = 1` requires an *odd* number of
servers.

VSR sizes its quorums for groups of three, five or seven. With five, two may fail, and three suffice for a commit. With
four, the specification computes that one may fail and that **two** suffice. Partition the network down the middle.
Servers 0 and 2 sell seat 12 to Ann; servers 1 and 3 start a new round and sell it to Ben. Two of four is not a
majority, and the two pairs share no server.

This matters to a theater moving from three servers to five. A cautious colleague suggests going one at a time: a
fourth server first, then a fifth. That leads straight into the one size VSR was not built for. No model of VSR has
four servers, so no check would have warned you. The proof did, because without this assumption it cannot show that two
quorums intersect.

Read the assumptions before the theorem; they mark where it ends.

Raft and Multi-Paxos have no such restriction. Their quorums are strict majorities, so with four servers they require
three. That is safe, but the fourth server buys nothing: as with three, only one may fail.

## When a proof only looks like one

A machine checks the proof. You can still deceive yourself:

- Omit a hard step and mark it to return to later.
- Cite a theorem that nobody has proved. TLAPS accepts the citation.
- Assume something unsatisfiable. Assume that `N` is both odd and even, and you can prove *anything*, including that
  every seat is sold twice.

The last is the most dangerous, because every step checks. The repository therefore runs every proof through a gate. It
refuses omitted steps and unproved theorems, compares the assumptions with a short list that a person can review in a
minute, and has `tla-rs` evaluate each assumption to confirm that it can be satisfied. To confirm the gate itself, the
repository plants such errors on purpose and checks that the gate refuses them.

## What the theater gets

The answer to the director: not that every five-server execution was examined, but that no single step can break the
invariant, whatever the number of servers, provided it is odd.

For the Rust, one step remains, as the last chapter showed. The proof covers the specification. Generate the crate for
five servers and let `obligation_steps` compare it with the specification. If that passes, the proof holds for the
crate as well: a new comparison, not a new proof.

Each improvement on the list changes the specification, so each needs the proof again, though not all of it. The
conjuncts show where the work lies:

| Improvement | What happens to the proof |
|---|---|
| Write the list to disk as well | A conjunct already says that a returning server rejoins only with everything it ever confirmed. It stays; only the way the server gets there is new. |
| Shorten the list | Every conjunct about a line counts from the start of the list. Each must instead speak of a checkpoint and the lines after it. This is the most work. |
| Change the group | "Two majorities share a server" no longer holds by itself once two groups exist. A new conjunct must say what the old group hands to the new one. |
| Repeated requests, safe reads | Nothing. They stand beside the list and have proofs of their own, as with Raft. |

So before building anything, you can tell which change is cheap and which is expensive. That alone repays writing the
invariant down.

When should the proof start? Not on the first day. While the protocol changes weekly, the model check is the better
tool: it is fast, and it shows what goes wrong. The proof earns its cost once the design has settled, and before anyone
relies on it.

## Know whom you still trust

A proof does not remove trust. It concentrates it in a few places:

- **The claim.** The proof shows that a committed line is never lost. Whether that is what the theater needs is your
  judgment.
- **The specification.** What it omits, the proof omits. That was the whole last chapter.
- **The tools.** TLAPS and its back-end provers, `tla-rs`, which reads the specification for the comparison, and the
  Rust compiler.
- **The program around the crate.** It must keep the rules the proof takes for granted, above all: store first, then
  send.

And one thing no proof in this book claims: that Ann ever gets an answer. Every theorem here is a safety property.
Whether something happens at all, you have to measure.

## Check your understanding

<details>
<summary>A model check has visited all states and found no violation. Why is this not a proof for a larger
group?</summary>

Every state it visited belongs to the small group. A larger group has states that the small one cannot contain, such as
two servers crashing while three others carry on. The check is exhaustive, but only for its own model.

</details>

<details>
<summary>Your claim holds in every state of the model, but consecution fails. Is the protocol wrong?</summary>

Not necessarily. Consecution starts from any state that satisfies the invariant, reachable or not. Inspect the state
where it fails. If it is reachable, you have found a bug. If it is not, ask *why* not: the answer is the conjunct your
invariant is missing.

</details>

<details>
<summary>Seven servers are to become six, to save the cost of one machine. What do you say?</summary>

Not with VSR as specified here. With six servers, the specification allows two to fail and takes three for a commit,
and two groups of three need not share a server. Take five instead: it tolerates as many failures as six would, and
saves one more machine.

</details>

<details>
<summary>A colleague has shortened the list in the specification. All models pass, and the proof is unchanged. May the
theater rely on the theorem?</summary>

No. The theorem is about the old specification. The models say something about the new one, but only within their
bounds. Until the proof is adapted, you know as much about the new version as you knew about VSR before it was proved.

</details>

## What comes next

The director has her answer. The protocol is safe for five servers and every evening to come, as it is written today;
each improvement must earn that again. The crate does what the protocol says, once compared. But it still sends nothing,
stores nothing, and has never run on a cluster.

The next part builds what is missing around it: a program, five machines, and someone who breaks them on purpose.
