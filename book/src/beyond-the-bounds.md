# Beyond the Bounds: Proof

The director has read your list of gaps, and she has a question. "We are going to have five servers. You told me that
you checked what happens with three. How do you know that it works with five?"

It is the best question anyone has asked so far. Your check visited every state there is, 18,182,118 of them, and found
no mistake. But every one of these states has three servers, two rounds and a list with one line. Your theater will have
five servers, hundreds of rounds and many thousands of lines. What does the check say about that? Strictly speaking,
nothing.

This is the gap that the last chapter put off, and the most serious one. This chapter closes it. At the end, you will
know that VSR never loses a sale, for any odd number of servers and any number of rounds and lines, and you will not
have tried a single further combination.

## First attempt: check five as well

Could you not simply choose a bigger model? You saw in the [chapter on VSR](viewstamped-replication.md) how far that
gets you. With three servers, a third round, and two servers that may crash, the exploration had used 34 GB of memory
after 70 seconds and was not finished. With five servers, there are far more orders in which things can happen.

But suppose you had a computer that could do it. Then you would know about five servers and three rounds. And the fourth
round? Next year, the theater wants seven servers. However large the model is, it ends somewhere, and the theater does
not. The mistake in the paper lay just outside a model with 115 million states.

So looking at more states does not help. You need a way to say something about states that you have never looked at.

## Hand over the till in order

Every evening, the cashiers hand over the till. Nobody can go back over every sale since the theater opened. How can
they be sure that the till is in order?

They check two things. On the first day, the till was in order. And nothing that a cashier does during a shift can bring
a till that is in order out of it: not a sale, not a refund, not a break. If both are true, then the till is in order
tonight. It was in order on the first day, so also on the second, so also on the third. **It does not matter how many
days there were.** You never had to look at them.

This is called a proof by *induction*, and it works for a protocol in the same way:

1. **At the beginning,** the sentence is true.
2. **No step makes it false.** Take *any* state in which the sentence is true, and let *any* one thing happen: a message
   arrives, a server crashes, somebody loses patience. Then it is still true afterwards.

Look at how little is needed. A model check follows whole stories, from the beginning to the end. A proof looks at a
single step, at the state before and the state after. The rounds are not counted, and neither are the lines.

## Second attempt: prove the claim

Then let us try it with the sentence that matters to the director. In the specification it is called
`CommittedSurvives`: a line that was sold is on the list of every server that works normally in a later round.

At the beginning, nothing has been sold, so it is true. Now for the step. Take five servers in this state:

- Ann's line is on the lists of servers 0, 1 and 2. That is a majority, so she has her ticket.
- Server 3 is about to lead a later round. It has the letters of servers 2, 3 and 4 on its desk, and all three say: "My
  list is empty."

Is our sentence true here? Yes. Nobody works in the later round yet, so nobody there can lack Ann's line. Now let one
thing happen: server 3 reads its three letters and begins its round, with an empty list. The sentence is false, and the
proof has failed.

"But that can never happen!" you will say. "Server 2 *has* Ann's line. It would have put it in its letter." You are
right. But where does it say so? Our sentence says nothing about letters. The proof may start from *any* state in which
the sentence is true, even from one that no group of servers ever reaches. It knows only what you have told it.

So the claim is true, and still it is too weak to carry itself from one step to the next.

## Say more to prove less

The way out sounds wrong at first: if you cannot prove a sentence, try to prove a *stronger* one. The more you claim,
the more you may rely on before each step. What you just answered, "server 2 would have put it in its letter", is
exactly such a sentence.

For VSR, these three do most of the work:

1. **A server that has confirmed a line never falls back behind the round in which it did so.** That is the promise.
2. **A letter contains every line that its sender ever confirmed,** except for those that can never be sold any more.
3. **When a round begins, its list contains every line from earlier rounds that was sold or can still be sold.**

When can a line never be sold any more? When so many servers have moved on to later rounds without confirming it that no
majority is left for it. You know this idea from Paxos: what counts is not only what has been decided, but also what
still *can* be.

Now try the step once more. Server 3 has the letters of a majority. Ann's line was confirmed by a majority. Two
majorities share a server, here it is server 2, and by the second sentence its letter contains Ann's line. So server 3
cannot begin with an empty list, and the third sentence stays true. From it follows what the director wants to hear.

Did you notice what did *not* come up? How many servers there are. The argument needs two majorities that share a
server, and it does not care whether the server is one of three, five or seven.

A sentence that is true at the beginning and that no step can break is called an *inductive invariant*. Finding it is
the real work of a proof. No machine does it for you, and whoever finds it has understood the protocol.

## The mistake in the paper, once more

Let us put the sentences to the test with the version from the paper, where a server forgets its round in a crash. Which
of them breaks?

The first one, and immediately. Server 2 has confirmed a line in round 5. It crashes, and believes that it is in round
0. Nothing else has to happen. In the proof, this sentence looks like this:

```tla
  /\ m.tag = "PrepareOk" =>
       /\ Started(B, m.v) /\ m.n <= Len(L[m.v]) /\ m.to = Primary(m.v)
       /\ ns[m.i].view >= m.v
       /\ ns[m.i].view = m.v => ns[m.i].status # "viewChange"
```

`PrepareOk` is the message with which a server confirms a line. The third row says that its sender `m.i` is now at least
in the round `m.v` that the message names. After the crash, the sender is in round 0 and the message says 5.

Compare that with the model check. To find the mistake, it needed two servers that crash, and a story of many steps, and
a model without the second crash did not find it at all. The proof gets stuck at a *single* crash, in a single step. It
does not tell you that a seat will be sold twice. It only tells you that this sentence can no longer be relied upon. But
it points at the exact spot, and it asks the right question: who makes sure that the server still knows its round?

This does not mean that the protocol is wrong whenever a proof gets stuck. You may have chosen the wrong sentence. The
model check and the proof fail in opposite ways: a model shows you a mistake and overlooks others, and a proof overlooks
nothing, but it cannot always say what is wrong. That is why you should use both, and the model first. It answers within
minutes.

## Let a machine check it

A proof on paper can be wrong. "An informal discussion" was the beginning of the trouble with VSR. So the proof is
written down as precisely as the specification, and a program checks it, the proof system TLAPS. It reads the same
modules as the model checker.

In [`VsrProof.tla`](https://github.com/ultragraphdb/ultrastate/blob/main/examples/vsr/proof/VsrProof.tla), you will
recognize the two questions about the till:

```tla
LEMMA InitHolds == Init => VsrInv
LEMMA NextHolds == VsrInv /\ [Next]_vars => VsrInv'
```

`VsrInv` is the invariant, all sentences together. The first line says that it is true at the beginning. In the second,
the prime in `VsrInv'` means "after the step": if the invariant is true now, and one step happens, then it is true
afterwards. Together they give the theorem, where `[]` means "always":

```tla
THEOREM VsrInvariant == Spec => []VsrInv
BY InitHolds, NextHolds, PTL DEF Spec
```

Those are the lines that fit on a page. Nearly all of the rest belongs to `NextHolds`, because every kind of event has
to be gone through: a request, a letter, a crash. The whole proof is about 3,000 lines long, for a specification of a
few hundred. A person writes it, step by step, and TLAPS checks that each step follows from those before it. If one does
not, TLAPS names it.

You need TLAPS only if you want to write a proof or check one again. The [README of the
proof](https://github.com/ultragraphdb/ultrastate/blob/main/examples/vsr/proof/README.md) tells you how to install it.

## Read the small print

"For every number of servers" is what the director would like to hear. It is not what the theorem says. Every proof
starts from assumptions, and this one states them at the top:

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

`DiskView = TRUE` is the repair, and it is no surprise. But look at the second row. `N % 2 = 1` means that the number of
servers must be *odd*. Why?

VSR is made for groups of three, five or seven. In a group of five, two may be missing, so three are enough for a sale.
With four servers, the specification computes that one may be missing, and it takes **two** to be enough. Now the
network breaks in the middle. Servers 0 and 2 can still reach each other, and they sell seat 12 to Ann. Servers 1 and 3
can reach each other as well. They begin a new round, and sell the seat to Ben. Two of four are no majority, and these
two pairs share no server.

This matters to your theater, because it is on its way from three servers to five. A cautious colleague suggests taking
it slowly: first a fourth server, then the fifth. It sounds sensible, and it leads straight into the one size for which
VSR was not made. None of our models of VSR has four servers, so no check could have warned you. The proof did, because
without this row, it cannot show that two majorities share a server.

So read the assumptions before you read the theorem. They say where it ends.

Raft and Multi-Paxos do not have this restriction. They count more than half of the group, so with four servers they ask
for three. That is safe, but the fourth server gains you nothing: just as with three servers, only one may be missing.

## When a proof only looks like one

A program checks the proof. Can you then still fool yourself? Unfortunately, yes, and in several ways:

- You leave out a difficult step and mark it as omitted, to come back to it later.
- You rely on a theorem that nobody has proved. TLAPS accepts that.
- You assume something that can never be true. Assume that `N` is odd and even at once, and you can prove *anything*,
  even that every seat is sold twice.

The last one is the most dangerous, because every step is correct. That is why our repository has a gate that every
proof must pass. It refuses steps that were left out and theorems without a proof. It compares the assumptions with a
list that a person can read in a minute. And it has `tla-rs` evaluate each of them, to see that it can be true at all.
To make sure that the gate does its job, we plant such errors on purpose and watch it refuse them. You will hardly be
surprised by that any more.

## What the theater gets from it

Now you can answer the director. How do you know that it works with five? Not because you have looked at everything that
can happen with five servers. Because no single step can break it, no matter how many servers there are, as long as
their number is odd.

For the Rust, one step is missing, and you know it from the last chapter. The proof speaks about the specification.
Generate the crate for five servers, and let `obligation_steps` compare it with the specification. If that passes, the
proof holds for this crate as well. You do not need a new proof for it, only a new comparison.

And the improvements on your list? Each of them changes the specification, so each of them needs the proof again. Not
all of it. Look at which sentences it touches:

| Improvement | What happens to the proof |
|---|---|
| Write the list to the disk as well | There is already a sentence about a server that comes back: it takes part again only with everything that it ever confirmed. It stays. Only the way in which the server gets there is new. |
| Shorten the list | Every sentence about a line counts from the beginning of the list. They all have to speak of a state and the lines after it. This is the most work. |
| Change the group | "Two majorities share a server" is no longer true by itself once there are two groups. A new sentence has to say what the old group hands over to the new one. |
| Repeated requests, safe reads | Nothing. They stand beside the list and have proofs of their own, as with Raft. |

So before you start to build, you can tell which change is cheap and which is expensive. That alone is worth having
written down the sentences.

When should you begin with the proof? Not on the first day. As long as the protocol changes every week, the model check
is the better tool. It is quick, and it shows you what goes wrong. The proof is worth its price once the design has
settled, and before the theater relies on it.

## Know whom you still trust

A proof does not remove trust. It moves it to a few places, and you should know them:

- **Your sentence.** The proof shows that a sold line is never lost. Whether this is what the theater needs, you decide.
- **The specification.** What it leaves out, the proof leaves out too. This was the whole last chapter.
- **The tools.** TLAPS and the provers it calls, `tla-rs`, which reads the specification for the comparison, and the
  Rust compiler.
- **The program around the crate.** It has to keep the rules that the proof takes for granted, above all: store first,
  then send.

And one thing that no proof in this book claims: that Ann ever gets an answer. We have shown that nothing false happens.
That something happens at all, you have to measure.

## Check your understanding

<details>
<summary>A model check has visited all states and found no mistake. Why is this not a proof for a larger
group?</summary>

Because every state it visited belongs to the small group. A larger one has states that do not occur in the small one at
all, such as two servers that crash while three others carry on. The check is complete, but only for its own model.

</details>

<details>
<summary>Your claim is true in every state of the model, but the step of the proof fails. Is the protocol
wrong?</summary>

Not necessarily. The step starts from any state in which your sentence is true, including states that never occur. Look
at the one in which it fails. If it can really occur, you have found a mistake. If it cannot, ask yourself *why* not.
The answer is the sentence that you are missing.

</details>

<details>
<summary>Seven servers are to become six, because one machine is too expensive. What do you say?</summary>

Not with VSR as it is specified here. With six servers, two may be missing according to the specification, and three are
enough for a sale. Two groups of three need not share a server. Take five instead: it tolerates just as many failures as
six would, and saves one more machine.

</details>

<details>
<summary>A colleague has shortened the list in the specification. All models pass, and the proof is still the old one.
May the theater rely on the theorem?</summary>

No. The theorem speaks of the old specification. The models say something about the new one, but only within their
limits. Until the proof has been adapted, you know as much about the new version as you knew about VSR before it was
proved.

</details>

## What comes next

The director has her answer. The protocol is right, for five servers and for every evening to come. That holds for the
protocol as it is written today, and each improvement still has to earn it. The crate does what the protocol says, as
soon as it has been compared. But it still sends nothing and stores nothing, and it has never seen a cluster.

The next part builds what is missing around it: a program, five machines, and somebody who breaks them on purpose.
