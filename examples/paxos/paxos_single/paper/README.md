# Single-decree Paxos: the paper

[`lamport-paxos.pdf`](lamport-paxos.pdf): Leslie Lamport, *The Part-Time Parliament*, ACM Transactions on Computer Systems 16(2), May
1998, 133–169; minor corrections 29 August 2000.

[`TRACEABILITY.md`](TRACEABILITY.md) traces each section and claim to the specification, the generated code and the checks.

## Sections in scope

| Section     | Content                                                          |
|-------------|------------------------------------------------------------------|
| §1.2        | Requirements: consistency of the ledgers                         |
| §2.1        | Mathematical results: B1–B3, the Lemma, Theorems 1 and 2         |
| §2.2–§2.4   | The preliminary, basic and complete Synod protocols              |
| Appendix A1 | The basic Synod protocol in algorithmic notation                 |
| Appendix A2 | Proof of consistency, with the messages in transit as a multiset |

Out of scope: §3 (the multi-decree Parliament, the example [`../../paxos_multi`](../../paxos_multi)) and §4 (the
relation to computer science); liveness.

## Claims to prove

| Where                     | Claim                                                                   |
|---------------------------|-------------------------------------------------------------------------|
| §2.1                      | B1(𝓑), B2(𝓑) and B3(𝓑) hold of every reachable cluster. B3 is **false** as stated; see below |
| §2.1, Lemma and Theorem 1 | two successful ballots are for the same decree                          |
| §2.1, Theorem 2           | a new ballot whose quorum meets every earlier ballot's quorum (`Q ∩ B_qrm ≠ ∅`) keeps B1–B3 |
| Appendix A2               | whenever `outcome[p]` and `outcome[q]` are both written, they are equal |

B3 requires a ballot's decree to be that of the greatest earlier vote among its quorum, and step 3 of §2.3 chooses the
decree so. Start Polling of A1 does not: the president chooses as quorum `Q` any majority of the priests who reported,
and takes the decree of the greatest vote in `prevVotes[p]`, which a priest outside `Q` may have reported. A2 argues
that I4 keeps B3 across Start Polling, but I4 constrains each reported vote and not the choice among them.
`MCSynodClusterB3.cfg` of [`../spec/config`](../spec/config) reaches such a state in 38 steps: priest 2 polls `{0, 2}`
in ballot 2 for decree 1, that of priest 1's vote in ballot 1, though the greatest vote of `{0, 2}` is priest 2's in
ballot 0, for decree 0.

The protocol stays consistent. The Lemma's argument reads the quorum twice: it meets every earlier quorum, and its
greatest earlier vote is for the ballot's decree. Any majority serves for both in the quorum's place, and the priests
who reported are a majority whose greatest vote Start Polling takes. The proofs of [`../proof`](../proof) state that
in place of B3 (`Safe` of `SynodInvariant.tla`) and prove the consistency for every number of priests.
[`../../paxos_multi`](../../paxos_multi) polls every legislator who reported, so its quorum is that majority.

## State kept across a crash

Each priest's ledger, as appendix A1 lists it: `outcome`, `lastTried`, `prevBal`, `prevDec`, `nextBal`. The slip of
paper is lost in a crash.

## The deliberate bug

A priest votes in a ballot numbered below `nextBal`, the ballot he last promised to join: `Buggy = TRUE` in
[`../spec/config/MCSynodClusterBuggy.cfg`](../spec/config/MCSynodClusterBuggy.cfg). The proofs of [`../proof`](../proof) assume
`Buggy = FALSE`, so they claim nothing of the priest with the bug, and none fails. The model
check of `MCSynodClusterBuggy` finds `VotingSpec` violated, and `make check-synod-bug` generates the priest with the bug
and holds it to [`../spec/config/MCSynodCluster.cfg`](../spec/config/MCSynodCluster.cfg): step agreement fails at the first step that
shows the bug, and the successor sets differ, both within 20,000 states.

## Departures from the paper

Every place where the model differs from the paper,
with its reason. A departure not listed here is a defect of the model.

| Paper | Model | Reason |
|---|---|---|
| Ballot numbers are unbounded (§2.2, A1) | `Ballot` is `0..MaxBallot`, `MaxBallot = 1` in the model. A `TryNewBallot` event whose `b` is not above `lastTried` or not the priest's changes nothing, so once no owned ballot is left, Try New Ballot changes nothing | A domain is bounded |
| `owner(b)`: ballot numbers partitioned among the priests, the partition left open (A1) | `Owner(b) == b % N` | Any partition will do; a remainder needs no table |
| The priests: a set of any size | `Priest` is `0..(N - 1)`, `N = 3` in the model | A domain is bounded |
| A decree: any decree | `Decree` is `0..MaxDecree`, `MaxDecree = 1` in the model | A domain is bounded; two decrees let two ballots propose different ones |
| −∞, below every ballot number; BLANK | `NoBallot` and `NoDecree`, both −1; `OptBallot` and `OptDecree` add them to `Ballot` and `Decree` | Every ballot and decree is at least 0, so −1 lies below every ballot and outside `Decree` |
| `prevVotes[p]`, a set of votes | `[Priest -> VoteSlot]`, indexed by the vote's priest `v_pst`: a slot holds `got`, whether his `LastVote` arrived, and his vote's `bal` and `dec` | Every vote in the set is for ballot `lastTried[p]`, and a priest sends one vote in all his `LastVote(b)` messages: he sends one only while `nextBal = b > prevBal`, and `prevBal` then changes only to `b`, which disables the send for good. A second `LastVote` from one priest replaces his vote with the same vote |
| `decree[p]`, meaningless unless `status[p] = polling` | `NoDecree` until Start Polling, and again after Try New Ballot and Forget | The node holds no meaningless value |
| Try New Ballot sets `prevVotes[p]` to ∅ (A1) | It also sets `quorum`, `voters` and `decree` to their initial values (`Blank` in [`../spec/SynodPriest.tla`](../spec/SynodPriest.tla)), as Forget does | The three are read only while `status[p] = polling`, which only Start Polling enters, and Start Polling sets all three; resetting them keeps the slip of an abandoned ballot out of the state |
| The history variable 𝓑, the ballots with their quorums and voters, updated by Start Polling and Receive BeginBallot | `votes`, a variable of the cluster, not of the node: `votes[p]` holds the ⟨ballot, decree⟩ of every vote `p` cast, added when Receive BeginBallot changes `prevBal`; Start Polling adds nothing | The cluster refines Lamport's `Voting`, whose `votes` this is; a priest keeps only his last vote |
| A priest takes an action and makes its choices: a ballot `b`, a set `Q`, a decree `d`, "any priest" to send to | Each local action is an event of `LocalEvent`, its choices the event's fields: `TryNewBallot` with `b`, `StartPolling` with `q` and `d`, `SendNextBallot`, `SendBeginBallot` and `SendSuccess` with `to`; each Receive action's event is its message | `Step(s, e)` is a function of the state and an event; the cluster's `Next` offers every choice |
| An action not enabled does not happen | Its event changes nothing: `Step` returns `Quiet(s)`, the same state and no message | `Step` is defined on every event, and the cluster may give any |
| Send NextBallot enabled when `status[p] = trying`; Send BeginBallot when `polling`; Succeed when `polling`, `quorum[p] ⊆ voters[p]` and `outcome[p] = blank` | Also `lastTried # NoBallot` on `SendNextBallot` and `SendBeginBallot`, and `decree # NoDecree` on `SendBeginBallot` and `Succeed` | The status implies each on every reachable state: only Try New Ballot enters `trying`, setting `lastTried` to a ballot, and only Start Polling enters `polling`, setting `decree` to a decree. The obligations check every arm on every type-admitted node, where the status and these fields may disagree |
| Start Polling: `v` the maximum vote in `prevVotes[p]`; `d = v_dec` if `v_bal ≠ −∞`, else any decree | The event's `d` when no vote has a ballot, or when the greatest has no decree; among votes of one ballot, the lowest-numbered priest's | The paper leaves the choice open. Votes of one ballot are for its one decree, and every `LastVote` carries a ballot and a decree together |
| A messenger carries a message to a priest | A message names its destination `to`; delivered, the message itself is the priest's event, `to` included | The node does not deliver; the cluster's `Next` delivers a message to its `to` |
| `M`, the multiset of messages in transit: a Receive action removes one, and actions of their own lose and duplicate them (A2) | `net`, the set of every message ever sent; a delivery takes a message from `net` and keeps it there | A kept message can be delivered again, later, or never, which models duplication, reordering and loss without actions of their own |
| `p`, the priest who takes every action | A durable state field `me : Priest` | A node knows its identity; a crash keeps it, though it is not part of the paper's ledger |
