# Multi-Paxos: the paper

[`lamport-paxos.pdf`](lamport-paxos.pdf): Leslie Lamport, *The Part-Time Parliament*, ACM Transactions on Computer Systems 16(2), May
1998, 133–169; minor corrections 29 August 2000.

## Sections in scope

| Section   | Content                                                                                       |
|-----------|-----------------------------------------------------------------------------------------------|
| §1.2      | Requirements: consistency of the ledgers                                                      |
| §2.1–§2.4 | The single-decree Synod protocol each decree number runs, as in [`../../paxos_single`](../../paxos_single) |
| §3.1      | The multi-decree Parliament: one ballot's first two steps serve every decree number; `NextBallot(b, n)`; the olive-day decree |
| §3.2      | The ordering of decrees (§3.2.1) and the exchange behind closed doors (§3.2.2)                 |
| A1–A2     | The basic Synod protocol's actions and its messages in transit, which the legislator follows for each number |

Out of scope: §3.3 (further developments: choosing the president, long ledgers, bureaucrats, learning the law,
dishonest legislators, new legislators), §3.2.2's BeginBallot combined with an earlier Success, §4 (the relation to
computer science), and liveness.

## Claims to prove

| Where      | Claim                                                                                                                       | In `spec/` |
|------------|-----------------------------------------------------------------------------------------------------------------------------|------------|
| §1.2, §3.1 | No two ledgers hold different decrees under the same number                                                                 | `Consistent` |
| §3.1       | Each decree number runs the Synod protocol, so its votes and promises refine Lamport's `Voting`                             | `VotingSpec0`, `VotingSpec1`; Voting's invariant `VotingInv0`, `VotingInv1` |
| §3.1       | A decree written in a ledger was chosen by its number's votes                                                               | `OutcomeChosen` |
| §3.2.1     | While a president polls a new important decree under number `k` in ballot `b`, no important decree is chosen under a number at or above `k` in a ballot below `b` | `Ordering` |
| §3.2.1     | Within one ballot, a president proposes each new important decree under a number above those of the important decrees he proposed before | `OrderingInBallot` |
| §3.2.1     | As stated: "If decrees A and B are important and decree A was passed before decree B was proposed, then A has a lower decree number than B." **False**; see below | `OrderingAsStated` |

§3.2.1 argues that a president learns every passed decree before he proposes a new one. He learns them from the
LastVote replies, which can predate the passing: a president still polling an old ballot proposes a new decree under
a number that a later ballot has filled since. The protocol keeps the claim for decrees passed before the proposing
ballot began, which `Ordering` implies: such a decree was chosen in a lower ballot, because the quorum of a higher
ballot had promised it before the proposing ballot began and never answers it. `OrderingInBallot` covers
the rest: the decrees the proposing ballot itself passed. `spec/README.md` gives the counterexample to the claim as
stated.

"Passed" is "first written in a ledger" (§3.2.1); a written decree was chosen (`OutcomeChosen`). "Proposed" is chosen
by the president in step 3 when B3 does not fix the decree.

## State kept across a crash

A crash is the event `Forget` (A2). Each legislator's ledger: `outcome`, the decree written under each number; `lastTried`; `nextBal`; and, under each
number, `prevBal` and `prevDec`, his last vote. The slip of paper is lost in a crash: `status`, `senders`,
`quorum`, and, under each number, `maxVote`, `decree` and `voters`.

## The deliberate bug

A legislator's LastVote leaves out the decrees in his ledger above `n`, and his votes for them: he treats the decree
numbers in his own ledger as if they were in the president's (`Buggy = TRUE`). A president who has not learned such
a decree then finds that number free and proposes another decree for it. `Ordering` and `Consistent` must fail, and
the back-to-back run of the generated code must fail at the first step that shows the bug.

[`TRACEABILITY.md`](TRACEABILITY.md) traces the sections and the claims to the specification, the generated code and
the checks, and every definition back.

## Departures from the paper

Every place where the model differs from the paper, with its reason. A departure not listed here is a defect of the
model. The Synod departures of [`../../paxos_single/paper`](../../paxos_single/paper/README.md) carry over where they
apply; this table repeats them.

| Paper | Model | Reason |
|---|---|---|
| Ballot numbers are unbounded | `Ballot` is `0 ..= MaxBallot`. A Try New Ballot with no ballot the legislator owns above `lastTried` changes nothing | A domain is bounded |
| `owner(b)`: ballot numbers partitioned among the legislators, the partition left open | `Owner(b) = b % N` | Any partition will do |
| The legislators: a set of any size | `Legislator` is `0 ..= N - 1` | A domain is bounded |
| Decree numbers: unbounded, the ledger growing without end | `Number` is `0 ..= MaxNumber`; the ledger `outcome` is a function from `Number` | A domain is bounded; a function keeps a gap in the ledger, which §3.1 allows |
| A decree: any decree; "the ides of February is national olive day" | `Decree` is `0 ..= MaxDecree`; `OliveDay` is decree 0, every other decree is important | A domain is bounded; §3.1 and §3.2.1 single out the olive-day decree |
| −∞, below every ballot number; BLANK | `-1` (`NoBallot`, `NoDecree`, `NoNumber`), and `NoVote` for a vote of neither | A sentinel beside a bounded domain |
| One instance of the complete Synod protocol for each decree number | Per number: `outcome`, `prevBal`, `prevDec`, `maxVote`, `decree`, `voters`. Shared by all numbers: `lastTried`, `nextBal`, `status`, `senders`, `quorum` | §3.1: one NextBallot and one LastVote serve every instance, so one promise `nextBal` and one ballot `lastTried` serve them all |
| `prevVotes[p]`, the LastVote replies; `v` the maximum vote among them | `senders`, the legislators who replied, and `maxVote[k]`, the greatest vote reported for number `k`, folded in as each reply arrives; between votes of one ballot, the first to arrive | Step 3 reads only the senders and the greatest vote. Votes of one ballot under one number are for the one decree its president proposed |
| Start Polling: the president chooses any majority `Q` of the legislators who replied, for each instance, whenever he likes | The LastVote that makes `senders` a majority starts polling, and `quorum` is `senders` then, for every number of the ballot | The choice of quorum and of the moment multiplied the model's states beyond what `tla-rs` checks in minutes. The model keeps every quorum of the smallest majority size, two of three legislators, and loses larger quorums, each of which passes a decree only where every smallest majority inside it has voted too |
| A president is elected (§3.1, §3.3.1) | Any legislator may begin a ballot he owns at any time | §3.3.1 leaves the election open; concurrent presidents are what §3.2.1 discusses |
| A citizen's request for a decree | The event `Propose{num, d}`: `d` is the request | A machine's step is a function of its state and an event; the cluster offers every request |
| Step 3: the decree B3 fixes; for a gap below a passed or proposed decree, the olive-day decree; for a request, the lowest number still free | `Propose{num, d}` does nothing if `num` is in the ledger or this ballot already proposed a decree for it. Otherwise it proposes `maxVote[num]`'s decree if it has one; else `OliveDay` if a higher number is taken (B3 fixes it, it is in the ledger, or this ballot proposed for it); else `d` if `d` is important and every lower number is taken; else nothing | §3.1 states the three rules in prose |
| `NextBallot(b, n)` to some set of legislators | Try New Ballot sends `NextBallot(b, n)` to every legislator at once, with `n` from the ledger then | Every message stays in the network, so a NextBallot never delivered is one never sent. A later `n` would only shorten the replies |
| Receive `NextBallot(b)` when `b ≥ nextBal`, then Send `LastVote` while `nextBal > prevBal` (A1) | One step: a `NextBallot(b)` with `b > nextBal` sets `nextBal` and sends the reply; a second copy changes nothing | §3.1's reply depends on the message's `n`; a separate step would keep `n` on the slip. In A1 every reply to one ballot is the same message. Here a second reply would differ only in the decrees learned since, which reach the president by `Success` anyway, and each such reply multiplied the model's states |
| LastVote reports the decrees above `n` in the replier's ledger and his votes for the others; he asks for the decrees up to `n` he lacks | `vote[k]`: nothing at or below `n`, nothing for a number in his ledger, else `[bal \|-> prevBal[k], dec \|-> prevDec[k]]`; `known[k]`: nothing at or below `n`, else `outcome[k]`. While he is trying, the president writes each known decree into his ledger; a reply after polling starts changes nothing. The request for missing decrees is not modelled | Every passed decree is sent to every legislator when it passes (below), and the network keeps it |
| BeginBallot to each legislator in the quorum | `Propose` sends `BeginBallot(b, q, num, d)` to every legislator; one outside `q` ignores it | One step instead of one for each member. The legislators outside `q` change nothing |
| Receive `BeginBallot`, then Send `Voted` (A1) | One step: the vote and the reply | The reply depends only on the vote, which no later step changes until the next vote |
| Receive `Voted`, then Succeed; Send `Success` to any legislator | The `Voted` that completes the quorum writes the decree and sends `Success` to every legislator; no other step sends `Success` | §3.2.2 (5): the president sends Success to every legislator. Every written decree first passed this way, so every Success is already in the network. A president who abandons the ballot between the last Voted and Succeed reaches the state of one whose last Voted never arrived |
| §3.2.2: BeginBallot for one decree combined with Success for an earlier one | Not modelled | An optimization, out of scope |
| The history variable 𝓑 | `votes[p][k]`, in the cluster, for each number `k` | 𝓑 belongs to the cluster, as a ghost field |
| "Passed before proposed" (§3.2.1) | `Ordering` reads the votes, `OrderingInBallot` and `OrderingAsStated` the step that proposes | The legislators keep no record of when a decree passed |
| A legislator takes an action and makes its choices: a ballot `b`, a decree `d`, a number | Each local action is an event of `LocalEvent`, its choices the event's fields: `TryNewBallot` with `b`, `Propose` with `num` and `d`; each Receive action's event is its message | `Step(s, e)` is a function of the state and an event; the cluster's `Next` offers every choice |
| §3.1: the president performs step 3 at once for each number whose decree B3 determines, then serves requests | `Propose` takes the numbers in any order: a request may get a number above one whose B3 decree is not yet proposed | When he performs a step is left open, as for every action. The choice of each number's decree is the same in either order |
| §3.2.1: a decree is proposed when the president chooses it in step 3 | `Proposed` and `Ordering` leave out a decree B3 fixes | Such a decree may have been proposed, or passed, in an earlier ballot: the ordering concerns the ballot that first proposes it |
| `decree[p]`, meaningless unless `status[p] = polling` | `decree[k]` is `NoDecree` until `Propose` sets it, and again after Try New Ballot and Forget | The node holds no meaningless value |
| Send BeginBallot enabled when `status[p] = polling`; Succeed when `quorum[p] ⊆ voters[p]` and `outcome[p] = blank` | Also `lastTried # NoBallot` in `Propose`, and `decree[num] # NoDecree` in `Voted` | Each holds on every reachable state where the action is enabled. The obligations check every arm on every type-admitted node, where these fields may disagree |
| A messenger carries a message to a legislator | A message names its destination `to`; delivered, the message itself is the legislator's event, `to` included | The node does not deliver; the cluster's `Next` delivers a message to its `to` |
| `M`, the multiset of messages in transit: a Receive action removes one, and actions of their own lose and duplicate them (A2) | `net`, the set of every message ever sent; a delivery takes a message from `net` and keeps it there | A kept message can be delivered again, later, or never, which models duplication, reordering and loss without actions of their own |
| An action not enabled does not happen | Its event changes nothing | A machine handles every event it is given |
| `p`, the legislator who takes every action | A durable state field `me : Legislator` | A node knows its identity |
| Try New Ballot | It also returns the slip to its initial values, as Forget does | The slip of an abandoned ballot stays out of the state |
