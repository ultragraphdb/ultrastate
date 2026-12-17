-------------------------- MODULE ParliamentLedger --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Each step keeps what the invariant says of ledgers, slips of paper and  *)
(* new important decrees.                                                  *)
(***************************************************************************)
EXTENDS ParliamentStable

\* Legislator p takes event e in a state of the invariant.
Takes(p, e, n, O) ==
  /\ ParliamentInv /\ TypeOK'
  /\ p \in Legislator /\ e \in Event /\ (e \in LocalEvent \/ e \in net)
  /\ Moves(p, e, n, O)

LEMMA TakesGrow ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  /\ Grows /\ TypeOK /\ TypeOK' /\ p \in Legislator /\ e \in Event
         /\ nodes[p] \in Node /\ nodes'[p] = n /\ n \in Node
         /\ nodes \in [Legislator -> Node] /\ nodes' \in [Legislator -> Node]
         /\ net \subseteq Message /\ net' = net \cup O /\ O \subseteq Message
         /\ Acts(nodes[p], e, n, O) /\ n.me = nodes[p].me
         /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q] /\ votes'[q] = votes[q]
         /\ e.tag # "BeginBallot" => votes' = votes
BY MovesGrow DEF Takes, Moves, ParliamentInv, TypeOK

\* An event that comes from the network is a message in it.
LEMMA FromNet ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O),
         e.tag \in {"NextBallot", "LastVote", "BeginBallot", "Voted", "Success"}
  PROVE  e \in net /\ e \in Message
BY LocalTypes DEF Takes, ParliamentInv, TypeOK

-----------------------------------------------------------------------------
LEMMA LedgerKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  LedgerInv'
<1>. DEFINE s == nodes[p]
            L(q, x, vs) ==
              /\ x.me = q
              /\ x.lastTried # NoBallot => Owner(x.lastTried) = q
              /\ \A k \in Number :
                   /\ x.prevBal[k] <= x.nextBal
                   /\ x.prevBal[k] # NoBallot => <<x.prevBal[k], x.prevDec[k]>> \in vs[k]
                   /\ \A vt \in vs[k] : vt[1] <= x.prevBal[k]
                   /\ x.prevBal[k] = NoBallot => x.prevDec[k] = NoDecree
<1>1. \A q \in Legislator : L(q, nodes[q], votes[q])
  BY DEF Takes, ParliamentInv, LedgerInv
<1>2. SUFFICES L(p, n, votes'[p])
  BY <1>1, TakesGrow DEF LedgerInv
<1>3. L(p, s, votes[p])
  BY <1>1, TakesGrow
<1>4. CASE e.tag = "BeginBallot"
  <2>1. Casts(s, e, n, O)
    BY <1>4, TakesGrow DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets
  <2>2. /\ votes'[p][e.num] = votes[p][e.num] \cup {<<e.b, e.d>>}
        /\ \A k \in Number : k # e.num => votes'[p][k] = votes[p][k]
    BY <1>4 DEF Takes, Moves
  <2>3. /\ e.b \in Ballot /\ e.b \in Int /\ e.b # NoBallot /\ e.num \in Number
        /\ e.b = s.nextBal /\ e.b > s.prevBal[e.num] /\ n.nextBal = s.nextBal
        /\ n.lastTried = s.lastTried /\ n.me = s.me
        /\ n.prevBal[e.num] = e.b /\ n.prevDec[e.num] = e.d
        /\ \A k \in Number : k # e.num =>
             n.prevBal[k] = s.prevBal[k] /\ n.prevDec[k] = s.prevDec[k]
    BY <2>1, TakesGrow, BallotInt DEF Casts
  <2>4. ASSUME NEW vt \in votes[p][e.num] PROVE vt[1] <= e.b
    BY <1>3, <2>3, TakesGrow, BalsInt
  <2>. QED  BY <1>3, <2>2, <2>3, <2>4
<1>5. CASE e.tag # "BeginBallot"
  <2>1. votes'[p] = votes[p] /\ n.prevBal = s.prevBal /\ n.prevDec = s.prevDec /\ n.me = s.me
    BY <1>5, TakesGrow
       DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets, SameVotes
  <2>2. n.lastTried = s.lastTried \/ (n.lastTried = e.b /\ Owner(e.b) = s.me)
    BY TakesGrow DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets
  <2>3. \A k \in Number : s.prevBal[k] <= n.nextBal
    BY <1>3, TakesGrow, BalsInt, BalsIntNext DEF Grows
  <2>. QED  BY <1>3, <2>1, <2>2, <2>3
<1>. QED  BY <1>4, <1>5

-----------------------------------------------------------------------------
(***************************************************************************)
(* The slip of paper in the next state.                                    *)
(***************************************************************************)
HeldNext(q) ==
  nodes'[q].status # "idle" =>
    /\ nodes'[q].lastTried # NoBallot
    /\ \A a \in nodes'[q].senders : nodes'[a].nextBal >= nodes'[q].lastTried
    /\ \A k \in Number : nodes'[q].outcome[k] = NoDecree =>
         CoversNext(k, nodes'[q].senders, nodes'[q].lastTried, nodes'[q].maxVote[k])

PollsNext(q) ==
  nodes'[q].status = "polling" =>
    /\ IsMajority(nodes'[q].quorum)
    /\ nodes'[q].quorum = nodes'[q].senders
    /\ \A k \in Number :
         /\ nodes'[q].decree[k] # NoDecree =>
              SafeNext(k, nodes'[q].lastTried, nodes'[q].decree[k])
         /\ \A a \in nodes'[q].voters[k] :
              <<nodes'[q].lastTried, nodes'[q].decree[k]>> \in votes'[a][k]

LEMMA SafePrimed == \A k, b, d : Safe(k, b, d)' <=> SafeNext(k, b, d)
BY DEF Safe, Shows, SafeNext, Quorum

LEMMA SlipNext ==
  /\ \A q : Held(q)' <=> HeldNext(q)
  /\ \A q : Polls(q)' <=> PollsNext(q)
BY DEF Held, HeldNext, Covers, CoversNext, Polls, PollsNext, Safe, Shows, SafeNext, Quorum

LEMMA SlipNow ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O), NEW q \in Legislator
  PROVE  Held(q) /\ Waits(q) /\ Polls(q)
BY DEF Takes, ParliamentInv, SlipInv

\* What is the same on a slip stays true of it.
LEMMA HeldStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW q \in Legislator, Held(q),
         nodes'[q].status # "idle" => nodes[q].status # "idle",
         nodes'[q].lastTried = nodes[q].lastTried, nodes'[q].senders = nodes[q].senders,
         nodes'[q].maxVote = nodes[q].maxVote
  PROVE  HeldNext(q)
<1>. SUFFICES ASSUME nodes'[q].status # "idle" PROVE HeldNext(q)
  BY DEF HeldNext
<1>1. /\ nodes[q].lastTried \in Ballot /\ nodes[q].senders \in SUBSET Legislator
      /\ \A a \in nodes[q].senders : nodes[a].nextBal >= nodes[q].lastTried
  <2>1. nodes[q] \in Node
    BY DEF TypeOK
  <2>. QED  BY <2>1, NodeTypes, BallotInt DEF Held
<1>2. \A a \in nodes[q].senders : nodes'[a].nextBal >= nodes[q].lastTried
  BY <1>1, NextBalStays
<1>3. ASSUME NEW k \in Number, nodes'[q].outcome[k] = NoDecree
      PROVE  CoversNext(k, nodes[q].senders, nodes[q].lastTried, nodes[q].maxVote[k])
  <2>1. nodes[q].outcome[k] = NoDecree
    BY <1>3 DEF Grows
  <2>. QED  BY <1>1, <2>1, CoversStays DEF Held
<1>. QED  BY <1>1, <1>2, <1>3 DEF HeldNext, Held

LEMMA PollsStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW q \in Legislator, Held(q), Polls(q),
         nodes'[q].status = "polling" => nodes[q].status = "polling",
         nodes'[q].lastTried = nodes[q].lastTried, nodes'[q].senders = nodes[q].senders,
         nodes'[q].quorum = nodes[q].quorum, nodes'[q].decree = nodes[q].decree,
         nodes'[q].voters = nodes[q].voters
  PROVE  PollsNext(q)
<1>. SUFFICES ASSUME nodes'[q].status = "polling" PROVE PollsNext(q)
  BY DEF PollsNext
<1>1. nodes[q] \in Node /\ nodes[q].lastTried \in Ballot
  <2>1. nodes[q] \in Node
    BY DEF TypeOK
  <2>. QED  BY <2>1, NodeTypes, BallotInt DEF Held
<1>2. ASSUME NEW k \in Number, nodes[q].decree[k] # NoDecree
      PROVE  SafeNext(k, nodes[q].lastTried, nodes[q].decree[k])
  BY <1>1, <1>2, SafeStays DEF Polls
<1>3. ASSUME NEW k \in Number, NEW a \in nodes[q].voters[k]
      PROVE  <<nodes[q].lastTried, nodes[q].decree[k]>> \in votes'[a][k]
  <2>1. a \in Legislator
    BY <1>1, <1>3, NodeTypes
  <2>. QED  BY <1>3, <2>1 DEF Polls, Grows
<1>. QED  BY <1>2, <1>3 DEF PollsNext, Polls

-----------------------------------------------------------------------------
LEMMA CollectKeeps ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O), Collects(nodes[p], e, n, O)
  PROVE  HeldNext(p) /\ PollsNext(p)
<1>. DEFINE s == nodes[p]
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator /\ e \in net
      /\ votes' = votes /\ \A q \in Legislator : nodes'[q].nextBal = nodes[q].nextBal
  <2>1. e \in net /\ votes' = votes
    BY TakesGrow, FromNet DEF Collects
  <2>. QED  BY <2>1, TakesGrow DEF Collects
<1>1. /\ s.status = "trying" /\ e.b = s.lastTried /\ e.pst \in Legislator
      /\ n.lastTried = s.lastTried /\ n.senders = s.senders \cup {e.pst}
      /\ n.decree = s.decree /\ n.voters = s.voters
  BY DEF Collects
<1>2. /\ s.lastTried \in Ballot /\ s.senders \in SUBSET Legislator /\ Owner(s.lastTried) = p
      /\ \A a \in s.senders : nodes[a].nextBal >= s.lastTried
  BY <1>0, <1>1, SlipNow, NodeTypes, BallotInt DEF Held, Takes, ParliamentInv, LedgerInv
<1>3. nodes[e.pst].nextBal >= s.lastTried
  BY <1>0, <1>1, FromNet DEF Collects, Takes, ParliamentInv, ReportInv
<1>4. ASSUME NEW k \in Number, n.outcome[k] = NoDecree
      PROVE  CoversNext(k, n.senders, n.lastTried, n.maxVote[k])
  <2>1. s.outcome[k] = NoDecree /\ e.known[k] = NoDecree
    BY <1>4 DEF Collects
  <2>2. /\ Promise(k, e.pst, e.b, e.vote[k].bal, e.vote[k].dec)
        /\ e.vote[k].bal = NoBallot => e.vote[k].dec = NoDecree
    BY <1>0, <1>1, <1>2, <2>1 DEF Collects, Takes, ParliamentInv, ReportInv
  <2>3. Covers(k, s.senders, s.lastTried, s.maxVote[k])
    BY <1>0, <1>1, <2>1, SlipNow DEF Held
  <2>4. /\ e.vote[k].bal \in Int /\ e.vote[k].bal >= -1
        /\ s.maxVote[k].bal \in Int /\ s.maxVote[k].bal >= -1
    <3>1. e.vote \in [Number -> Vote]
      BY <1>0, FromNet, MessageTypes DEF Collects
    <3>. QED  BY <1>0, <3>1, NodeTypes, BallotInt DEF Vote
  <2>5. \A q \in Legislator : \A vt \in votes[q][k] : vt[1] \in Int
    BY TakesGrow, BalsInt
  <2>6. CASE e.vote[k].bal > s.maxVote[k].bal
    <3>1. n.maxVote[k] = e.vote[k]
      BY <2>6 DEF Collects
    <3>2. e.vote[k].bal # NoBallot
      BY <2>4, <2>6 DEF NoBallot
    <3>. QED  BY <1>0, <1>1, <1>2, <2>2, <2>3, <2>4, <2>5, <2>6, <3>1, <3>2, BallotInt
              DEF Promise, Covers, CoversNext
  <2>7. CASE ~ (e.vote[k].bal > s.maxVote[k].bal)
    <3>1. n.maxVote[k] = s.maxVote[k]
      BY <2>7 DEF Collects
    <3>. QED  BY <1>0, <1>1, <1>2, <2>2, <2>3, <2>4, <2>5, <2>7, <3>1, BallotInt
              DEF Promise, Covers, CoversNext
  <2>. QED  BY <2>6, <2>7
<1>5. HeldNext(p)
  BY <1>0, <1>1, <1>2, <1>3, <1>4, BallotInt DEF HeldNext
<1>6. PollsNext(p)
  BY <1>0, <1>1, SlipNow DEF Collects, PollsNext, Waits
<1>. QED  BY <1>5, <1>6

LEMMA ProposeKeeps ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O), Proposes(nodes[p], e, n, O)
  PROVE  PollsNext(p)
<1>. DEFINE s == nodes[p]
            d == n.decree[e.num]
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator /\ Grows /\ TypeOK /\ TypeOK'
      /\ Held(p) /\ Polls(p)
  BY TakesGrow, SlipNow
<1>1. /\ s.status = "polling" /\ e.num \in Number /\ d \in Decree
      /\ s.decree[e.num] = NoDecree /\ s.outcome[e.num] = NoDecree
      /\ s.maxVote[e.num].dec # NoDecree => d = s.maxVote[e.num].dec
      /\ n.lastTried = s.lastTried /\ n.senders = s.senders /\ n.quorum = s.quorum
      /\ n.voters = s.voters /\ \A k \in Number : k # e.num => n.decree[k] = s.decree[k]
  BY DEF Proposes
<1>2. /\ s.lastTried \in Ballot /\ s.quorum = s.senders /\ s.quorum \in Quorum
      /\ s.maxVote[e.num] \in Vote
      /\ \A a \in s.quorum : nodes[a].nextBal >= s.lastTried
      /\ Covers(e.num, s.quorum, s.lastTried, s.maxVote[e.num])
  BY <1>0, <1>1, NodeTypes, BallotInt DEF Held, Polls, Quorum
<1>3. Safe(e.num, s.lastTried, d)
  <2>. HIDE DEF d, s
  <2>. QED  BY <1>0, <1>1, <1>2, CoversShowSafe
<1>4. ASSUME NEW k \in Number, n.decree[k] # NoDecree
      PROVE  SafeNext(k, n.lastTried, n.decree[k])
  <2>1. Safe(k, s.lastTried, n.decree[k])
    BY <1>0, <1>1, <1>3, <1>4 DEF Polls
  <2>. QED  BY <1>0, <1>1, <1>2, <2>1, SafeStays
<1>5. ASSUME NEW k \in Number, NEW a \in n.voters[k]
      PROVE  <<n.lastTried, n.decree[k]>> \in votes'[a][k]
  <2>1. a \in Legislator /\ <<s.lastTried, s.decree[k]>> \in votes[a][k]
    BY <1>0, <1>1, <1>5, NodeTypes DEF Polls
  <2>2. k # e.num
    BY <1>0, <1>1, <2>1, BalsInt, DecreeNo
  <2>. QED  BY <1>0, <1>1, <2>1, <2>2 DEF Grows
<1>. QED  BY <1>0, <1>1, <1>4, <1>5 DEF PollsNext, Polls

LEMMA CountKeeps ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O), Counts(nodes[p], e, n, O)
  PROVE  PollsNext(p)
<1>. DEFINE s == nodes[p]
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator /\ Grows /\ TypeOK /\ TypeOK'
      /\ Held(p) /\ Polls(p) /\ e \in net
  BY TakesGrow, SlipNow, FromNet DEF Counts
<1>1. /\ e.tag = "Voted" /\ s.status = "polling" /\ e.num \in Number /\ e.pst \in Legislator
      /\ e.b = s.lastTried
      /\ n.lastTried = s.lastTried /\ n.senders = s.senders /\ n.quorum = s.quorum
      /\ n.decree = s.decree /\ n.voters[e.num] = s.voters[e.num] \cup {e.pst}
      /\ \A k \in Number : k # e.num => n.voters[k] = s.voters[k]
  BY DEF Counts
<1>2. s.lastTried \in Ballot /\ Owner(s.lastTried) = p
  BY <1>0, <1>1, NodeTypes, BallotInt DEF Held, Takes, ParliamentInv, LedgerInv
<1>3. <<s.lastTried, s.decree[e.num]>> \in votes[e.pst][e.num]
  <2>1. PICK d \in Decree : <<e.b, d>> \in votes[e.pst][e.num]
    BY <1>0, <1>1 DEF Takes, ParliamentInv, VotedInv
  <2>2. PICK m \in net : m.tag = "BeginBallot" /\ m.num = e.num /\ m.b = e.b /\ m.d = d
    BY <1>1, <2>1 DEF Takes, ParliamentInv, VotedInv
  <2>3. s.decree[e.num] = d
    BY <1>1, <1>2, <2>2 DEF Takes, ParliamentInv, BeginInv
  <2>. QED  BY <1>1, <2>1, <2>3
<1>4. ASSUME NEW k \in Number, n.decree[k] # NoDecree
      PROVE  SafeNext(k, n.lastTried, n.decree[k])
  BY <1>0, <1>1, <1>2, <1>4, SafeStays DEF Polls
<1>5. ASSUME NEW k \in Number, NEW a \in n.voters[k]
      PROVE  <<n.lastTried, n.decree[k]>> \in votes'[a][k]
  <2>1. a \in Legislator
    BY <1>0, <1>5, NodeTypes
  <2>2. <<s.lastTried, s.decree[k]>> \in votes[a][k]
    BY <1>0, <1>1, <1>3, <1>5 DEF Polls
  <2>. QED  BY <1>0, <1>1, <2>1, <2>2 DEF Grows
<1>. QED  BY <1>0, <1>1, <1>4, <1>5 DEF PollsNext, Polls

LEMMA SlipKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  SlipInv'
<1>. DEFINE s == nodes[p]
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator /\ Grows /\ TypeOK /\ TypeOK'
      /\ Acts(s, e, n, O)
      /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q]
      /\ \A q \in Legislator : Held(q) /\ Waits(q) /\ Polls(q)
  BY TakesGrow, SlipNow
<1>1. ASSUME NEW q \in Legislator, q # p PROVE HeldNext(q) /\ Waits(q)' /\ PollsNext(q)
  BY <1>0, <1>1, HeldStays, PollsStays DEF Waits
<1>2. HeldNext(p) /\ Waits(p)' /\ PollsNext(p)
  <2>1. CASE Tries(s, e, n, O)
    <3>1. /\ n.lastTried \in Ballot /\ n.lastTried \in Nat /\ n.lastTried # NoBallot
          /\ n.status = "trying" /\ n.senders = {}
          /\ \A k \in Number : n.maxVote[k] = NoVote /\ n.decree[k] = NoDecree /\ n.voters[k] = {}
      BY <2>1, BallotInt DEF Tries
    <3>2. \A k \in Number : CoversNext(k, {}, n.lastTried, NoVote)
      BY <3>1 DEF CoversNext, NoVote, NoBallot
    <3>. QED  BY <1>0, <3>1, <3>2 DEF HeldNext, PollsNext, Waits
  <2>2. CASE Promises(s, e, n, O) \/ Casts(s, e, n, O) \/ Learns(s, e, n, O)
    <3>1. SameSlip(s, n) /\ n.lastTried = s.lastTried
      BY <2>2 DEF Promises, Casts, Learns
    <3>. QED  BY <1>0, <3>1, HeldStays, PollsStays DEF SameSlip, Waits
  <2>3. CASE Collects(s, e, n, O)
    BY <1>0, <2>3, CollectKeeps DEF Collects, Waits
  <2>4. CASE Proposes(s, e, n, O)
    BY <1>0, <2>4, ProposeKeeps, HeldStays DEF Proposes, Waits
  <2>5. CASE Counts(s, e, n, O)
    BY <1>0, <2>5, CountKeeps, HeldStays DEF Counts, Waits
  <2>6. CASE Forgets(s, e, n, O)
    BY <1>0, <2>6 DEF Forgets, HeldNext, PollsNext, Waits
  <2>. QED  BY <1>0, <2>1, <2>2, <2>3, <2>4, <2>5, <2>6 DEF Acts
<1>. QED  BY <1>1, <1>2, SlipNext DEF SlipInv

-----------------------------------------------------------------------------
(***************************************************************************)
(* A new important decree gets a number above every one that reports, the  *)
(* ledger or the slip hold a decree for.                                   *)
(***************************************************************************)
LEMMA UnimportantNo == ~ IsImportant(NoDecree)
BY Constants DEF IsImportant, NoDecree, OliveDay

LEMMA FreshKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  FreshInv'
<1>. DEFINE s == nodes[p]
            New(x, k) == /\ x.status = "polling" /\ IsImportant(x.decree[k])
                         /\ x.maxVote[k].dec = NoDecree
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator /\ Grows /\ TypeOK /\ TypeOK'
      /\ Acts(s, e, n, O)
      /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q]
      /\ \A q \in Legislator : Held(q) /\ Waits(q) /\ Polls(q)
  BY TakesGrow, SlipNow
<1>1. SUFFICES ASSUME NEW r \in Legislator, NEW k \in Number, New(nodes'[r], k),
                      NEW i \in Number, i >= k, NEW q \in nodes'[r].quorum,
                      NEW vt \in votes'[q][i]
               PROVE  vt[1] >= nodes'[r].lastTried
  BY DEF FreshInv
<1>2. ASSUME nodes[r].status = "polling", nodes[r].quorum = nodes'[r].quorum,
             nodes[r].lastTried = nodes'[r].lastTried,
             \A w \in votes[q][i] : w[1] >= nodes[r].lastTried
      PROVE  vt[1] >= nodes'[r].lastTried
  <2>1. q \in nodes[r].senders /\ q \in Legislator
    BY <1>0, <1>2, NodeTypes DEF Polls, TypeOK
  <2>2. nodes[q].nextBal >= nodes[r].lastTried
    BY <1>0, <1>2, <2>1 DEF Held
  <2>3. vt \in votes[q][i] \/ vt[1] >= nodes[q].nextBal
    BY <1>0, <2>1 DEF Grows
  <2>4. nodes[q].nextBal \in Int /\ nodes[r].lastTried \in Int /\ vt[1] \in Int
    BY <1>0, <2>1, BalsInt, BalsIntNext
  <2>. QED  BY <1>2, <2>2, <2>3, <2>4
<1>3. ASSUME New(nodes[r], k), nodes[r].quorum = nodes'[r].quorum,
             nodes[r].lastTried = nodes'[r].lastTried
      PROVE  vt[1] >= nodes'[r].lastTried
  BY <1>1, <1>2, <1>3 DEF Takes, ParliamentInv, FreshInv
<1>4. CASE r # p
  BY <1>0, <1>1, <1>3, <1>4
<1>5. CASE r = p
  <2>1. CASE Tries(s, e, n, O) \/ Forgets(s, e, n, O)
    BY <1>0, <1>1, <1>5, <2>1 DEF Tries, Forgets
  <2>2. CASE Promises(s, e, n, O) \/ Casts(s, e, n, O) \/ Learns(s, e, n, O)
    BY <1>0, <1>1, <1>3, <1>5, <2>2 DEF Promises, Casts, Learns, SameSlip
  <2>3. CASE Collects(s, e, n, O)
    BY <1>0, <1>1, <1>5, <2>3, UnimportantNo DEF Collects, Waits
  <2>4. CASE Counts(s, e, n, O)
    BY <1>0, <1>1, <1>3, <1>5, <2>4 DEF Counts
  <2>5. CASE Proposes(s, e, n, O)
    <3>1. CASE k # e.num
      BY <1>0, <1>1, <1>3, <1>5, <2>5, <3>1 DEF Proposes
    <3>2. CASE k = e.num
      <4>1. /\ s.status = "polling" /\ n.quorum = s.quorum /\ n.lastTried = s.lastTried
            /\ s.outcome[i] = NoDecree /\ s.maxVote[i].dec = NoDecree
        <5>1. /\ s.status = "polling" /\ n.quorum = s.quorum /\ n.lastTried = s.lastTried
              /\ n.maxVote = s.maxVote /\ s.outcome[k] = NoDecree
              /\ \A j \in Number : j > k => ~ Taken(s, j)
          BY <1>0, <1>1, <1>5, <2>5, <3>2 DEF Proposes, IsImportant
        <5>2. i = k \/ i > k
          BY <1>1, NumberInt
        <5>. QED  BY <1>0, <1>1, <1>5, <5>1, <5>2 DEF Taken
      <4>2. Covers(i, s.senders, s.lastTried, s.maxVote[i]) /\ s.senders = s.quorum
        BY <1>0, <4>1 DEF Held, Polls
      <4>3. s.maxVote[i].bal = NoBallot
        <5>1. s.senders \in SUBSET Legislator
          BY <1>0, NodeTypes
        <5>. QED  BY <1>0, <4>1, <4>2, <5>1, BalsInt, DecreeNo DEF Covers
      <4>4. ASSUME NEW w \in votes[q][i] PROVE w[1] >= s.lastTried
        <5>1. q \in s.senders /\ q \in Legislator
          BY <1>0, <1>1, <1>5, <4>1, <4>2, NodeTypes
        <5>2. w[1] \in Int /\ w[1] >= 0 /\ s.lastTried \in Int
          BY <1>0, <5>1, BalsInt
        <5>. QED  BY <4>2, <4>3, <5>1, <5>2 DEF Covers, NoBallot
      <4>. QED  BY <1>0, <1>2, <1>5, <4>1, <4>4
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <1>0, <2>1, <2>2, <2>3, <2>4, <2>5 DEF Acts
<1>. QED  BY <1>4, <1>5
=============================================================================
