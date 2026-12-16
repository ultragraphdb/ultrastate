---------------------------- MODULE VotingProof -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Voting is safe, proved for every set of acceptors, every set of quorums *)
(* that pairwise intersect, every set of values and every natural ballot:  *)
(*                                                                         *)
(*   VotingInvariant    Inv holds in every state                           *)
(*   VotingConsistent   at most one value is chosen in every state         *)
(*   VotingRefines      Voting refines Consensus: a chosen value stays     *)
(*                      chosen                                             *)
(*                                                                         *)
(* ShowsSafeIsSafe follows the proof of ShowsSafety in Voting_proof.tla of *)
(* github.com/tlaplus/Examples (MIT License, the TLA+ project and other    *)
(* contributors).                                                          *)
(***************************************************************************)
EXTENDS Voting

LEMMA QuorumsMeet ==
  ASSUME NEW Q1 \in Quorum, NEW Q2 \in Quorum
  PROVE  \E a \in Acceptor : a \in Q1 /\ a \in Q2
BY QuorumAssumption

(***************************************************************************)
(* What a quorum's votes show: v is safe at b.                             *)
(***************************************************************************)
LEMMA ShowsSafeIsSafe ==
  ASSUME Inv, NEW Q \in Quorum, NEW b \in Ballot, NEW v \in Value,
         ShowsSafeAt(Q, b, v)
  PROVE  SafeAt(b, v)
<1>1. PICK c \in -1..(b-1) :
            /\ (c # -1) => \E a \in Q : VotedFor(a, c, v)
            /\ \A d \in (c+1)..(b-1), a \in Q : DidNotVoteAt(a, d)
  BY DEF ShowsSafeAt
<1>2. /\ Q \subseteq Acceptor
      /\ \A a \in Q : maxBal[a] \in Int /\ maxBal[a] >= b
  BY QuorumAssumption DEF ShowsSafeAt, Inv, TypeOK, Ballot
<1>3. SUFFICES ASSUME NEW d \in 0..(b-1)
               PROVE  NoneOtherChoosableAt(d, v)
  BY DEF SafeAt
<1>4. CASE d > c
  <2>1. d \in (c+1)..(b-1)
    BY <1>4 DEF Ballot
  <2>. QED  BY <1>1, <1>2, <2>1 DEF NoneOtherChoosableAt, CannotVoteAt, Ballot
<1>5. CASE d = c
  <2>1. PICK w \in Q : VotedFor(w, c, v)
    BY <1>1, <1>5
  <2>2. \A a \in Q : VotedFor(a, c, v) \/ DidNotVoteAt(a, c)
    BY <1>2, <1>5, <2>1 DEF DidNotVoteAt, Inv, OneValuePerBallot, Ballot
  <2>. QED  BY <1>2, <1>5, <2>2 DEF NoneOtherChoosableAt, CannotVoteAt, Ballot
<1>6. CASE d < c
  <2>1. c \in Ballot /\ d \in 0..(c-1)
    BY <1>6 DEF Ballot
  <2>2. SafeAt(c, v)
    BY <1>1, <1>2, <2>1 DEF Inv, VotesSafe
  <2>. QED  BY <2>1, <2>2 DEF SafeAt
<1>. QED  BY <1>4, <1>5, <1>6 DEF Ballot

(***************************************************************************)
(* What a step leaves: the votes cast, and the ballots an acceptor can no  *)
(* longer vote in.                                                         *)
(***************************************************************************)
LEMMA StepKeeps ==
  ASSUME TypeOK, Next
  PROVE  /\ TypeOK'
         /\ \A a \in Acceptor, b \in Ballot, v \in Value :
               VotedFor(a, b, v) => VotedFor(a, b, v)'
         /\ \A a \in Acceptor, b \in Ballot :
               CannotVoteAt(a, b) => CannotVoteAt(a, b)'
<1>1. PICK a \in Acceptor, b \in Ballot :
         IncreaseMaxBal(a, b) \/ \E v \in Value : VoteFor(a, b, v)
  BY DEF Next
<1>2. CASE IncreaseMaxBal(a, b)
  BY <1>2 DEF IncreaseMaxBal, TypeOK, VotedFor, CannotVoteAt, DidNotVoteAt, Ballot
<1>3. ASSUME NEW v \in Value, VoteFor(a, b, v)
      PROVE  /\ TypeOK'
             /\ \A x \in Acceptor, y \in Ballot, z \in Value :
                   VotedFor(x, y, z) => VotedFor(x, y, z)'
             /\ \A x \in Acceptor, y \in Ballot :
                   CannotVoteAt(x, y) => CannotVoteAt(x, y)'
  <2>1. /\ votes' = [votes EXCEPT ![a] = @ \cup {<<b, v>>}]
        /\ maxBal' = [maxBal EXCEPT ![a] = b]
        /\ maxBal[a] <= b
    BY <1>3 DEF VoteFor
  <2>2. TypeOK'
    BY <2>1 DEF TypeOK, Ballot
  <2>3. \A x \in Acceptor, y \in Ballot, z \in Value :
           VotedFor(x, y, z)' <=> VotedFor(x, y, z) \/ (x = a /\ y = b /\ z = v)
    BY <2>1 DEF TypeOK, VotedFor
  <2>4. \A x \in Acceptor, y \in Ballot :
           CannotVoteAt(x, y) => CannotVoteAt(x, y)'
    BY <2>1, <2>3 DEF TypeOK, CannotVoteAt, DidNotVoteAt, Ballot
  <2>. QED  BY <2>2, <2>3, <2>4
<1>. QED  BY <1>1, <1>2, <1>3

LEMMA SafeAtStable ==
  ASSUME TypeOK, Next, NEW b \in Ballot, NEW v \in Value, SafeAt(b, v)
  PROVE  SafeAt(b, v)'
<1>1. SUFFICES ASSUME NEW c \in 0..(b-1)
               PROVE  NoneOtherChoosableAt(c, v)'
  BY DEF SafeAt
<1>2. c \in Ballot
  BY DEF Ballot
<1>3. PICK Q \in Quorum : \A a \in Q : VotedFor(a, c, v) \/ CannotVoteAt(a, c)
  BY DEF SafeAt, NoneOtherChoosableAt
<1>4. \A a \in Q : VotedFor(a, c, v)' \/ CannotVoteAt(a, c)'
  BY <1>2, <1>3, StepKeeps, QuorumAssumption
<1>. QED  BY <1>4 DEF NoneOtherChoosableAt

LEMMA InvInit == Init => Inv
BY DEF Init, Inv, TypeOK, VotesSafe, OneValuePerBallot, VotedFor

LEMMA InvStep == Inv /\ [Next]_<<votes, maxBal>> => Inv'
<1>1. CASE UNCHANGED <<votes, maxBal>>
  BY <1>1 DEF Inv, TypeOK, VotesSafe, OneValuePerBallot, VotedFor, SafeAt,
              NoneOtherChoosableAt, CannotVoteAt, DidNotVoteAt
<1>2. ASSUME Inv, Next PROVE Inv'
  <2>1. TypeOK /\ TypeOK'
    BY <1>2, StepKeeps DEF Inv
  <2>2. PICK a \in Acceptor, b \in Ballot :
           IncreaseMaxBal(a, b) \/ \E v \in Value : VoteFor(a, b, v)
    BY <1>2 DEF Next
  <2>3. CASE IncreaseMaxBal(a, b)
    <3>1. \A x \in Acceptor, y \in Ballot, z \in Value :
             VotedFor(x, y, z)' <=> VotedFor(x, y, z)
      BY <2>3 DEF IncreaseMaxBal, VotedFor
    <3>. QED  BY <1>2, <2>1, <3>1, SafeAtStable DEF Inv, VotesSafe, OneValuePerBallot
  <2>4. ASSUME NEW v \in Value, VoteFor(a, b, v) PROVE Inv'
    <3>1. \A x \in Acceptor, y \in Ballot, z \in Value :
             VotedFor(x, y, z)' <=> VotedFor(x, y, z) \/ (x = a /\ y = b /\ z = v)
      BY <2>1, <2>4 DEF VoteFor, VotedFor, TypeOK
    <3>2. SafeAt(b, v)
      BY <1>2, <2>4, ShowsSafeIsSafe DEF VoteFor
    <3>3. VotesSafe'
      BY <1>2, <2>1, <3>1, <3>2, SafeAtStable DEF Inv, VotesSafe
    <3>4. \A x \in Acceptor, z \in Value : VotedFor(x, b, z) => z = v
      BY <2>4 DEF VoteFor, VotedFor
    <3>5. OneValuePerBallot'
      BY <1>2, <3>1, <3>4 DEF Inv, OneValuePerBallot
    <3>. QED  BY <2>1, <3>3, <3>5 DEF Inv
  <2>. QED  BY <2>2, <2>3, <2>4
<1>. QED  BY <1>1, <1>2

THEOREM VotingInvariant == Spec => []Inv
BY InvInit, InvStep, PTL DEF Spec

(***************************************************************************)
(* At most one value is chosen.                                            *)
(***************************************************************************)
LEMMA ChosenLater ==
  ASSUME Inv, NEW v \in Value, NEW w \in Value, NEW b \in Ballot, NEW c \in Ballot,
         ChosenAt(b, v), ChosenAt(c, w), b <= c
  PROVE  v = w
<1>1. PICK Q \in Quorum : \A a \in Q : VotedFor(a, b, v)
  BY DEF ChosenAt
<1>2. PICK R \in Quorum : \A a \in R : VotedFor(a, c, w)
  BY DEF ChosenAt
<1>3. CASE b = c
  BY <1>1, <1>2, <1>3, QuorumsMeet DEF Inv, OneValuePerBallot
<1>4. CASE b < c
  <2>1. SafeAt(c, w)
    BY <1>2, QuorumsMeet DEF Inv, VotesSafe
  <2>2. b \in 0..(c-1)
    BY <1>4 DEF Ballot
  <2>3. PICK S \in Quorum : \A a \in S : VotedFor(a, b, w) \/ CannotVoteAt(a, b)
    BY <2>1, <2>2 DEF SafeAt, NoneOtherChoosableAt
  <2>4. PICK a \in Acceptor : a \in Q /\ a \in S
    BY QuorumsMeet
  <2>5. VotedFor(a, b, w)
    BY <1>1, <2>3, <2>4 DEF CannotVoteAt, DidNotVoteAt
  <2>. QED  BY <1>1, <2>4, <2>5 DEF Inv, OneValuePerBallot
<1>. QED  BY <1>3, <1>4 DEF Ballot

LEMMA ChosenOnce ==
  ASSUME Inv, NEW v \in chosen, NEW w \in chosen
  PROVE  v = w
<1>1. PICK b \in Ballot : ChosenAt(b, v)
  BY DEF chosen
<1>2. PICK c \in Ballot : ChosenAt(c, w)
  BY DEF chosen
<1>3. v \in Value /\ w \in Value /\ (b <= c \/ c <= b)
  BY DEF chosen, Ballot
<1>. QED  BY <1>1, <1>2, <1>3, ChosenLater

AtMostOneChosen == \A v, w \in chosen : v = w

LEMMA InvConsistent == Inv => AtMostOneChosen
BY ChosenOnce DEF AtMostOneChosen

THEOREM VotingConsistent == Spec => []AtMostOneChosen
BY InvConsistent, VotingInvariant, PTL

(***************************************************************************)
(* A chosen value stays chosen, so Voting refines Consensus.               *)
(***************************************************************************)
LEMMA ChosenStays ==
  ASSUME TypeOK, Next
  PROVE  chosen \subseteq chosen'
<1>. SUFFICES ASSUME NEW v \in Value, NEW b \in Ballot, ChosenAt(b, v)
               PROVE  ChosenAt(b, v)'
  BY DEF chosen
<1>1. PICK Q \in Quorum : \A a \in Q : VotedFor(a, b, v)
  BY DEF ChosenAt
<1>2. \A a \in Q : VotedFor(a, b, v)'
  BY <1>1, StepKeeps, QuorumAssumption
<1>. QED  BY <1>2 DEF ChosenAt

LEMMA ChosenInit == Init => C!Init
<1>1. SUFFICES ASSUME Init, NEW v \in chosen PROVE FALSE
  BY DEF C!Init
<1>2. PICK Q \in Quorum, b \in Ballot : \A a \in Q : VotedFor(a, b, v)
  BY DEF chosen, ChosenAt
<1>3. PICK a \in Acceptor : a \in Q
  BY QuorumsMeet
<1>. QED  BY <1>1, <1>2, <1>3 DEF Init, VotedFor

LEMMA ChosenStep == Inv /\ Inv' /\ [Next]_<<votes, maxBal>> => [C!Next]_chosen
<1>0. Inv' => AtMostOneChosen'
  BY InvConsistent, PTL
<1>1. CASE UNCHANGED <<votes, maxBal>>
  BY <1>1 DEF chosen, ChosenAt, VotedFor
<1>2. ASSUME Inv, Inv', Next PROVE [C!Next]_chosen
  <2>1. chosen \subseteq chosen'
    BY <1>2, ChosenStays DEF Inv
  <2>2. \A v, w \in chosen' : v = w
    BY <1>2, <1>0 DEF AtMostOneChosen
  <2>3. chosen' \subseteq Value
    BY DEF chosen
  <2>. QED  BY <2>1, <2>2, <2>3 DEF C!Next
<1>. QED  BY <1>1, <1>2

THEOREM VotingRefines == Spec => C!Spec
BY ChosenInit, ChosenStep, VotingInvariant, PTL DEF Spec, C!Spec
=============================================================================
