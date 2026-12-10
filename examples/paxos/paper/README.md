# Paxos: the paper

[`paxos.pdf`](paxos.pdf): Leslie Lamport, *The Part-Time Parliament*, ACM Transactions on Computer Systems 16(2), May
1998, 133–169; minor corrections 29 August 2000.

## Sections in scope

| Section     | Content                                                          |
|-------------|------------------------------------------------------------------|
| §1.2        | Requirements: consistency of the ledgers                         |
| §2.1        | Mathematical results: B1–B3, the Lemma, Theorems 1 and 2         |
| §2.2–§2.4   | The preliminary, basic and complete Synod protocols              |
| §3.1–§3.2   | The multi-decree Parliament and its properties                   |
| Appendix A1 | The basic Synod protocol in algorithmic notation                 |
| Appendix A2 | Proof of consistency, with the messages in transit as a multiset |

Out of scope: §3.3 (further developments: the law, choosing the president, learning decrees) and §4 (the relation to
computer science); liveness.

## Claims to prove

| Where                     | Claim                                                                   |
|---------------------------|-------------------------------------------------------------------------|
| §2.1                      | B1(𝓑), B2(𝓑) and B3(𝓑) hold of every reachable cluster                  |
| §2.1, Lemma and Theorem 1 | two successful ballots are for the same decree                          |
| §2.1, Theorem 2           | a new ballot with a quorum disjoint from earlier ones keeps B1–B3       |
| Appendix A2               | whenever `outcome[p]` and `outcome[q]` are both written, they are equal |
| §1.2, §3.2                | no two ledgers hold different decrees under the same number             |

## State kept across a crash

Each priest's ledger, as appendix A1 lists it: `outcome`, `lastTried`, `prevBal`, `prevDec`, `nextBal`. The slip of
paper is lost in a crash.

## The deliberate bug

A priest votes in a ballot numbered below `nextBal`, the ballot he last promised to join. The proof must fail, and the
back-to-back run of the
generated code must fail at the first step that shows the bug.

## Departures from the paper

Every place where the model in [`../proof/`](../proof) differs from the paper,
with its reason. A departure not listed here is a defect of the model.

| Paper | Model | Reason |
|-------|-------|--------|
