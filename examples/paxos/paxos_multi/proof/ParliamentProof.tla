-------------------------- MODULE ParliamentProof ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Every state of every behaviour keeps the invariant, and the invariant   *)
(* implies the claims of ParliamentCluster: the theorems, for every number *)
(* of legislators and every largest ballot, decree and decree number.      *)
(***************************************************************************)
EXTENDS ParliamentMessages

LEMMA InvInit == Init => ParliamentInv
<1>. SUFFICES ASSUME Init PROVE ParliamentInv
  OBVIOUS
<1>1. /\ \A p \in Legislator : nodes[p] = InitNode(p)
      /\ \A p \in Legislator, k \in Number : votes[p][k] = {}
      /\ net = {}
  BY DEF Init
<1>2. \A p \in Legislator :
        /\ InitNode(p) \in Node /\ InitNode(p).me = p /\ InitNode(p).status = "idle"
        /\ InitNode(p).lastTried = NoBallot /\ InitNode(p).nextBal = NoBallot
        /\ \A k \in Number :
             /\ InitNode(p).outcome[k] = NoDecree /\ InitNode(p).prevBal[k] = NoBallot
             /\ InitNode(p).prevDec[k] = NoDecree
  BY DEF InitNode, Node, OptBallot, OptDecree, Status, Vote, NoVote
<1>3. TypeOK
  <2>1. nodes \in [Legislator -> Node]
    BY <1>2 DEF Init
  <2>. QED  BY <2>1 DEF Init, TypeOK
<1>4. LedgerInv
  BY <1>1, <1>2 DEF LedgerInv, NoBallot
<1>5. SlipInv /\ FreshInv
  BY <1>1, <1>2 DEF SlipInv, FreshInv, Held, Waits, Polls
<1>6. PrefixInv /\ ReportInv /\ BeginInv /\ VotedInv /\ OutcomeInv
  BY <1>1, <1>2 DEF PrefixInv, ReportInv, BeginInv, VotedInv, OutcomeInv, OutcomeChosen
<1>. QED  BY <1>3, <1>4, <1>5, <1>6 DEF ParliamentInv

LEMMA NextTakes ==
  ASSUME ParliamentInv, Next
  PROVE  \E p, e, n, O : Takes(p, e, n, O)
<1>1. PICK p \in Legislator, e \in Event : (e \in LocalEvent \/ e \in net) /\ Take(p, e)
  BY DEF Next, Event, ParliamentInv, TypeOK
<1>. QED  BY <1>1, TakeMoves DEF Takes, ParliamentInv

LEMMA InvNext == ParliamentInv /\ [Next]_vars => ParliamentInv'
<1>1. CASE UNCHANGED vars
  <2>. SUFFICES ASSUME ParliamentInv PROVE ParliamentInv'
    OBVIOUS
  <2>1. nodes' = nodes /\ net' = net /\ votes' = votes
    BY <1>1 DEF vars
  <2>2. TypeOK' /\ LedgerInv' /\ FreshInv' /\ PrefixInv' /\ VotedInv'
    BY <2>1 DEF ParliamentInv, TypeOK, LedgerInv, FreshInv, PrefixInv, VotedInv
  <2>3. SlipInv'
    BY <2>1 DEF ParliamentInv, SlipInv, Held, Waits, Polls, Covers, Safe, Shows
  <2>4. ReportInv' /\ BeginInv'
    BY <2>1 DEF ParliamentInv, ReportInv, BeginInv, Promise, Safe, Shows
  <2>5. OutcomeInv'
    BY <2>1 DEF ParliamentInv, OutcomeInv, OutcomeChosen, Chosen, ChosenIn
  <2>. QED  BY <2>2, <2>3, <2>4, <2>5 DEF ParliamentInv
<1>2. ASSUME ParliamentInv, Next PROVE ParliamentInv'
  <2>1. PICK p, e, n, O : Takes(p, e, n, O)
    BY <1>2, NextTakes
  <2>. QED  BY <2>1, TakesGrow, LedgerKept, SlipKept, FreshKept, PrefixKept, ReportKept, BeginKept,
               VotedKept, OutcomeKept DEF ParliamentInv
<1>. QED  BY <1>1, <1>2

THEOREM ParliamentInvariant == Spec => []ParliamentInv
BY InvInit, InvNext, PTL DEF Spec

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims.                                                             *)
(***************************************************************************)
THEOREM TypesHold == Spec => []TypeOK
<1>1. ParliamentInv => TypeOK
  BY DEF ParliamentInv
<1>. QED  BY <1>1, ParliamentInvariant, PTL

THEOREM WrittenIsChosen == Spec => []OutcomeChosen
<1>1. ParliamentInv => OutcomeChosen
  BY DEF ParliamentInv, OutcomeInv
<1>. QED  BY <1>1, ParliamentInvariant, PTL

THEOREM LedgersAgree == Spec => []Consistent
<1>1. ParliamentInv => Consistent
  BY ChosenOnce DEF ParliamentInv, OutcomeInv, OutcomeChosen, Consistent
<1>. QED  BY <1>1, ParliamentInvariant, PTL

LEMMA InvOrders == ParliamentInv => Ordering
<1>. SUFFICES ASSUME ParliamentInv, NEW p \in Legislator, NEW k \in Number,
                     nodes[p].status = "polling", IsImportant(nodes[p].decree[k]),
                     nodes[p].maxVote[k].dec = NoDecree,
                     NEW i \in Number, NEW c \in Ballot, NEW d \in Decree,
                     i >= k, c < nodes[p].lastTried, ChosenIn(i, c, d)
              PROVE  FALSE
  BY DEF Ordering
<1>1. PICK R \in Quorum : \A a \in R : <<c, d>> \in votes[a][i]
  BY DEF ChosenIn
<1>2. TypeOK /\ nodes[p] \in Node
  BY DEF ParliamentInv, TypeOK
<1>3. nodes[p].quorum \in Quorum
  BY <1>2, NodeTypes DEF ParliamentInv, SlipInv, Polls, Quorum
<1>4. PICK a \in Legislator : a \in R /\ a \in nodes[p].quorum
  BY <1>3, QuorumsMeet
<1>5. c >= nodes[p].lastTried
  BY <1>1, <1>4 DEF ParliamentInv, FreshInv
<1>. QED  BY <1>2, <1>5, BalsInt, BallotInt

THEOREM BallotsOrdered == Spec => []Ordering
BY InvOrders, ParliamentInvariant, PTL

\* A step proposes a new important decree above every one it holds.
InOrder == \A p \in Legislator : \A k \in Proposed(nodes[p], nodes'[p]) :
             \A i \in Number : IsImportant(nodes[p].decree[i]) => i < k

LEMMA NextOrders == ParliamentInv /\ [Next]_vars => [InOrder]_vars
<1>1. SUFFICES ASSUME ParliamentInv, Next, NEW r \in Legislator,
                      NEW k \in Proposed(nodes[r], nodes'[r]), NEW i \in Number,
                      IsImportant(nodes[r].decree[i])
               PROVE  i < k
  BY DEF InOrder
<1>2. PICK p, e, n, O : Takes(p, e, n, O)
  BY <1>1, NextTakes
<1>3. /\ k \in Number /\ nodes[r].decree[k] = NoDecree /\ IsImportant(nodes'[r].decree[k])
      /\ nodes[r].maxVote[k].dec = NoDecree
  BY DEF Proposed
<1>4. r = p /\ nodes'[p] = n /\ n.decree[k] # nodes[p].decree[k]
  BY <1>2, <1>3, TakesGrow, UnimportantNo
<1>5. Proposes(nodes[p], e, n, O)
  <2>1. ~ Tries(nodes[p], e, n, O)
    BY <1>3, <1>4, UnimportantNo DEF Tries
  <2>2. Forgets(nodes[p], e, n, O) => FALSE
    BY <1>2, <1>3, <1>4, UnimportantNo DEF Forgets
  <2>. QED  BY <1>2, <1>4, <2>1, <2>2, TakesGrow
            DEF Acts, Promises, Collects, Casts, Counts, Learns, SameSlip
<1>6. k = e.num /\ \A j \in Number : j > k => ~ Taken(nodes[p], j)
  BY <1>3, <1>4, <1>5 DEF Proposes, IsImportant
<1>7. ~ (i > k) /\ i # k
  BY <1>1, <1>3, <1>4, <1>6, UnimportantNo DEF Taken, IsImportant
<1>. QED  BY <1>3, <1>7, NumberInt

THEOREM ProposalsOrdered == Spec => OrderingInBallot
<1>1. Spec => [][InOrder]_vars
  BY NextOrders, ParliamentInvariant, PTL DEF Spec
<1>. QED  BY <1>1 DEF InOrder, OrderingInBallot
=============================================================================
