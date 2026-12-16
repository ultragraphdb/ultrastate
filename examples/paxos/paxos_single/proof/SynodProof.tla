----------------------------- MODULE SynodProof -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* SynodCluster is safe, proved for every number of priests, every largest *)
(* ballot and every largest decree:                                        *)
(*                                                                         *)
(*   SynodInvariantHolds   SynodInv holds in every state                   *)
(*   SynodRefinesVoting    the cluster refines Voting                      *)
(*   SynodOutcomeChosen    a written outcome is a decree Voting has chosen *)
(*   SynodConsistent       two written outcomes are equal                  *)
(***************************************************************************)
EXTENDS SynodMessages, SynodBallots

-----------------------------------------------------------------------------
(***************************************************************************)
(* The invariant holds in every state.                                     *)
(***************************************************************************)
LEMMA InitTyped == \A p \in Priest : InitNode(p) \in Node
BY DEF InitNode, Node, OptBallot, OptDecree, Status, VoteSlot

LEMMA InvInit == Init => SynodInv
<1>. SUFFICES ASSUME Init PROVE SynodInv
  OBVIOUS
<1>1. /\ net = {} /\ votes = [p \in Priest |-> {}]
      /\ \A p \in Priest : nodes[p] = InitNode(p) /\ votes[p] = {}
  BY DEF Init
<1>2. TypeOK
  BY <1>1, InitTyped DEF Init, TypeOK
<1>3. LedgerInv /\ SlipInv
  BY <1>1 DEF LedgerInv, SlipInv, InitNode, NoBallot
<1>4. PromiseInv /\ BeginInv /\ VotedInv /\ OutcomeInv
  BY <1>1 DEF PromiseInv, BeginInv, VotedInv, OutcomeInv, OutcomeChosen, InitNode
<1>. QED  BY <1>2, <1>3, <1>4 DEF SynodInv

LEMMA NextTakes ==
  ASSUME TypeOK, Next
  PROVE  \E p \in Priest, e \in Event : FromNet(e) /\ Take(p, e)
BY DEF Next, TypeOK, FromNet, Event

LEMMA InvStep == SynodInv /\ [Next]_vars => SynodInv'
<1>1. ASSUME SynodInv, Next PROVE SynodInv'
  <2>1. PICK p \in Priest, e \in Event : FromNet(e) /\ Take(p, e)
    BY <1>1, NextTakes DEF SynodInv
  <2>2. TypeOK' /\ LedgerInv' /\ PromiseInv'
    BY <1>1, <2>1, TakeTyped, LedgerStays, PromiseInvStays DEF SynodInv
  <2>3. SlipInv' /\ BeginInv' /\ VotedInv' /\ OutcomeInv'
    BY <1>1, <2>1, SlipStays, BeginStays, VotedStays, OutcomeStays
  <2>. QED  BY <2>2, <2>3 DEF SynodInv
<1>2. ASSUME SynodInv, UNCHANGED vars PROVE SynodInv'
  <2>1. nodes' = nodes /\ net' = net /\ votes' = votes
    BY <1>2 DEF vars
  <2>. QED
    BY <1>2, <2>1 DEF SynodInv, TypeOK, LedgerInv, SlipInv, PromiseInv, BeginInv, VotedInv,
       OutcomeInv, OutcomeChosen, Promise, Safe, V!ShowsSafeAt, V!VotedFor, V!DidNotVoteAt,
       V!chosen, V!ChosenAt
<1>. QED  BY <1>1, <1>2

THEOREM SynodInvariantHolds == Spec => []SynodInv
BY InvInit, InvStep, PTL DEF Spec

-----------------------------------------------------------------------------
(***************************************************************************)
(* Each step of the cluster is a step of Voting, or changes nothing Voting *)
(* sees.                                                                   *)
(***************************************************************************)
LEMMA RefineInit == Init => V!Init
BY DEF Init, V!Init, InitNode, NoBallot

LEMMA RefineTake ==
  ASSUME SynodInv, NEW p \in Priest, NEW e \in Event, FromNet(e), Take(p, e)
  PROVE  \/ V!Next
         \/ UNCHANGED <<votes, [q \in Priest |-> nodes[q].nextBal]>>
<1>. USE DEF SynodInv
<1>. DEFINE mb == [q \in Priest |-> nodes[q].nextBal]
            mbn == [q \in Priest |-> nodes'[q].nextBal]
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]
      /\ TypeOK' /\ Grows
  BY TakeTyped, TakeGrows DEF TypeOK
<1>1. \A q \in Priest \ {p} : nodes'[q] = nodes[q]
  BY <1>0, TakeSends, TakeQuiet
<1>2. mbn = [mb EXCEPT ![p] = nodes'[p].nextBal]
  BY <1>1
<1>3. CASE votes' = votes
  <2>1. CASE nodes'[p].nextBal = nodes[p].nextBal
    BY <1>2, <1>3, <2>1
  <2>2. CASE nodes'[p].nextBal # nodes[p].nextBal
    <3>1. /\ nodes[p].nextBal \in Int /\ nodes'[p].nextBal \in Int
          /\ nodes'[p].nextBal > nodes[p].nextBal /\ nodes[p].nextBal >= -1
      <4>1. nodes[p].nextBal >= -1
        BY <1>0, Constants DEF Node, OptBallot, NoBallot, Ballot
      <4>. QED  BY <1>0, <2>2, <4>1, NextBalType, NextBalTypeNext DEF Grows
    <3>2. nodes'[p].nextBal \in V!Ballot
      BY <3>1 DEF V!Ballot
    <3>3. V!IncreaseMaxBal(p, nodes'[p].nextBal)
      BY <1>2, <1>3, <3>1 DEF V!IncreaseMaxBal
    <3>. QED  BY <3>2, <3>3 DEF V!Next
  <2>. QED  BY <2>1, <2>2
<1>4. CASE votes' # votes
  <2>1. /\ e.tag = "BeginBallot" /\ e.b \in Ballot /\ e.d \in Decree
        /\ e.b = nodes[p].nextBal /\ e.b > nodes[p].prevBal
        /\ votes' = [votes EXCEPT ![p] = @ \cup {<<e.b, e.d>>}]
        /\ nodes'[p].nextBal = nodes[p].nextBal
    BY <1>4, TakeVotes
  <2>2. e \in net /\ e.b \in V!Ballot
    BY <2>1, MessageTags DEF Ballot, V!Ballot
  <2>3. mb[p] <= e.b
    BY <2>1 DEF Ballot
  <2>4. \A vt \in votes[p] : vt[1] # e.b
    <3>1. nodes[p].prevBal \in Int /\ e.b \in Int
      BY <1>0, <2>1, Constants DEF Node, OptBallot, NoBallot, Ballot
    <3>2. \A vt \in votes[p] : vt[1] \in Int /\ vt[1] <= nodes[p].prevBal
      BY <1>0, Constants DEF LedgerInv, Ballot
    <3>. QED  BY <2>1, <3>1, <3>2
  <2>5. \A c \in Priest \ {p} : \A vt \in votes[c] : vt[1] = e.b => vt[2] = e.d
    BY <2>1, <2>2 DEF VotedInv, BeginInv
  <2>6. \E Q \in {R \in SUBSET Priest : IsMajority(R)} : V!ShowsSafeAt(Q, e.b, e.d)
    BY <2>1, <2>2 DEF BeginInv, Safe
  <2>7. mbn = [mb EXCEPT ![p] = e.b]
    BY <1>2, <2>1
  <2>8. V!VoteFor(p, e.b, e.d)
    BY <2>1, <2>3, <2>4, <2>5, <2>6, <2>7 DEF V!VoteFor
  <2>. QED  BY <2>1, <2>2, <2>8 DEF V!Next
<1>. QED  BY <1>3, <1>4

LEMMA RefineStep ==
  SynodInv /\ [Next]_vars => [V!Next]_<<votes, [p \in Priest |-> nodes[p].nextBal]>>
<1>1. ASSUME SynodInv, Next
      PROVE  [V!Next]_<<votes, [p \in Priest |-> nodes[p].nextBal]>>
  BY <1>1, NextTakes, RefineTake DEF SynodInv
<1>2. ASSUME UNCHANGED vars
      PROVE  UNCHANGED <<votes, [p \in Priest |-> nodes[p].nextBal]>>
  BY <1>2 DEF vars
<1>. QED  BY <1>1, <1>2

THEOREM SynodRefinesVoting == Spec => VotingSpec
<1>1. Spec => V!Init
  BY RefineInit, PTL DEF Spec
<1>2. Spec => [][V!Next]_<<votes, [p \in Priest |-> nodes[p].nextBal]>>
  BY RefineStep, SynodInvariantHolds, PTL DEF Spec
<1>. QED  BY <1>1, <1>2 DEF VotingSpec, V!Spec

THEOREM SynodOutcomeChosen == Spec => []OutcomeChosen
<1>1. SynodInv => OutcomeChosen
  BY DEF SynodInv, OutcomeInv
<1>. QED  BY <1>1, SynodInvariantHolds, PTL

(***************************************************************************)
(* Voting chooses at most one decree, and a written outcome is chosen, so  *)
(* two written outcomes are equal.                                         *)
(***************************************************************************)
LEMMA SameVoting == VotingSpec <=> VP!Spec
BY DEF VotingSpec, V!Spec, VP!Spec, V!Init, VP!Init, V!Next, VP!Next, Majorities,
       V!Ballot, VP!Ballot, V!IncreaseMaxBal, VP!IncreaseMaxBal, V!VoteFor, VP!VoteFor,
       V!ShowsSafeAt, VP!ShowsSafeAt, V!VotedFor, VP!VotedFor, V!DidNotVoteAt, VP!DidNotVoteAt

THEOREM SynodConsistent == Spec => []Consistent
<1>1. VP!Spec => []VP!AtMostOneChosen
  BY MajoritiesMeet, VP!VotingConsistent
<1>2. V!chosen = VP!chosen
  BY DEF V!chosen, VP!chosen, V!ChosenAt, VP!ChosenAt, V!VotedFor, VP!VotedFor,
         V!Ballot, VP!Ballot, Majorities
<1>3. OutcomeChosen /\ VP!AtMostOneChosen => Consistent
  BY <1>2 DEF OutcomeChosen, VP!AtMostOneChosen, Consistent
<1>. QED  BY <1>1, <1>3, SameVoting, SynodRefinesVoting, SynodOutcomeChosen, PTL
=============================================================================
