---------------------------- MODULE SynodStable -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What no step undoes: a promise, a safe decree and a chosen one. And why *)
(* the decree a priest picks from the reported votes is safe.              *)
(***************************************************************************)
EXTENDS SynodSteps

-----------------------------------------------------------------------------
(***************************************************************************)
(* Promises only rise and votes only grow, in ballots not yet passed. So a *)
(* promise, a decree's safety and a decree's choice outlast every step.    *)
(***************************************************************************)
Grows == \A q \in Priest :
  /\ nodes'[q].nextBal >= nodes[q].nextBal
  /\ votes[q] \subseteq votes'[q]
  /\ \A vt \in votes'[q] : vt \in votes[q] \/ vt[1] >= nodes[q].nextBal

LEMMA NextBalType == TypeOK => \A q \in Priest : nodes[q].nextBal \in Int
<1>. SUFFICES ASSUME TypeOK, NEW q \in Priest PROVE nodes[q].nextBal \in Int
  OBVIOUS
<1>1. nodes[q] \in Node
  BY DEF TypeOK
<1>. QED  BY <1>1, Constants DEF Node, OptBallot, NoBallot, Ballot

LEMMA NextBalTypeNext == TypeOK' => \A q \in Priest : nodes'[q].nextBal \in Int
<1>1. TypeOK' => (\A q \in Priest : nodes[q].nextBal \in Int)'
  BY NextBalType, PTL
<1>. QED  BY <1>1

LEMMA TakeGrows ==
  ASSUME TypeOK, NEW p \in Priest, NEW e \in Event, Take(p, e)
  PROVE  Grows
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]
  BY DEF TypeOK
<1>1. \A q \in Priest : nodes[q].nextBal \in Int
  BY NextBalType
<1>2. \A q \in Priest : nodes'[q].nextBal >= nodes[q].nextBal
  <2>1. CASE e.tag \in SendTags
    BY <1>1, <2>1, TakeSends
  <2>2. CASE e.tag \notin SendTags
    <3>1. nodes' = [nodes EXCEPT ![p] = Step(nodes[p], e).node]
      BY <2>2, TakeQuiet
    <3>2. CASE e.tag = "NextBallot"
      <4>1. e.b \in Int
        BY <3>2, Constants DEF Event, LocalEvent, Message, Ballot
      <4>2. Step(nodes[p], e).node.nextBal >= nodes[p].nextBal
        <5>1. CASE e.b >= nodes[p].nextBal
          <6>1. Step(nodes[p], e).node = [nodes[p] EXCEPT !.nextBal = e.b]
            BY <3>2, <5>1 DEF Step, Quiet
          <6>2. Step(nodes[p], e).node.nextBal = e.b
            BY <1>0, <6>1 DEF Node
          <6>. QED  BY <5>1, <6>2
        <5>2. CASE ~ (e.b >= nodes[p].nextBal)
          <6>1. Step(nodes[p], e).node = nodes[p]
            BY <3>2, <5>2 DEF Step, Quiet
          <6>. QED  BY <1>1, <6>1
        <5>. QED  BY <5>1, <5>2
      <4>. QED  BY <1>0, <1>1, <3>1, <4>2
    <3>3. CASE e.tag # "NextBallot"
      BY <1>0, <1>1, <2>2, <3>1, <3>3, QuietKeeps
    <3>. QED  BY <3>2, <3>3
  <2>. QED  BY <2>1, <2>2
<1>3. \A q \in Priest :
        /\ votes[q] \subseteq votes'[q]
        /\ \A vt \in votes'[q] : vt \in votes[q] \/ vt[1] >= nodes[q].nextBal
  BY <1>0, <1>1, TakeVotes
<1>. QED  BY <1>2, <1>3 DEF Grows

LEMMA PromiseStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW q \in Priest, NEW b \in Ballot, NEW vb, NEW vd,
         Promise(q, b, vb, vd)
  PROVE  Promise(q, b, vb, vd)'
<1>1. nodes[q].nextBal \in Int /\ nodes'[q].nextBal \in Int /\ b \in Int
  BY NextBalType, NextBalTypeNext DEF Ballot
<1>2. \A vt \in votes'[q] : vt[1] \in Int
  BY Constants DEF TypeOK, Ballot
<1>. QED  BY <1>1, <1>2 DEF Promise, Grows

LEMMA ShowsStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW Q \in SUBSET Priest, NEW b \in Ballot, NEW d \in Decree,
         V!ShowsSafeAt(Q, b, d)
  PROVE  V!ShowsSafeAt(Q, b, d)'
<1>. USE DEF V!ShowsSafeAt, V!VotedFor, V!DidNotVoteAt
<1>1. \A q \in Priest : nodes[q].nextBal \in Int /\ nodes'[q].nextBal \in Int /\ b \in Int
  BY NextBalType, NextBalTypeNext DEF Ballot
<1>2. \A q \in Q : nodes[q].nextBal >= b /\ nodes'[q].nextBal >= b
  BY <1>1 DEF Grows
<1>3. PICK c \in -1..(b-1) :
         /\ (c # -1) => \E a \in Q : <<c, d>> \in votes[a]
         /\ \A x \in (c+1)..(b-1), a \in Q : \A w \in Decree : <<x, w>> \notin votes[a]
  OBVIOUS
<1>4. (c # -1) => \E a \in Q : <<c, d>> \in votes'[a]
  BY <1>3 DEF Grows
<1>5. \A x \in (c+1)..(b-1), a \in Q : \A w \in Decree : <<x, w>> \notin votes'[a]
  <2>1. SUFFICES ASSUME NEW x \in (c+1)..(b-1), NEW a \in Q, NEW w \in Decree,
                        <<x, w>> \in votes'[a]
                 PROVE  FALSE
    OBVIOUS
  <2>2. <<x, w>> \in votes[a] \/ x >= nodes[a].nextBal
    BY <2>1 DEF Grows
  <2>. QED  BY <1>1, <1>2, <1>3, <2>2
<1>. QED  BY <1>2, <1>3, <1>4, <1>5

LEMMA SafeStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW b \in Ballot, NEW d \in Decree, Safe(b, d)
  PROVE  Safe(b, d)'
BY ShowsStays DEF Safe, IsMajority

LEMMA ChosenStays ==
  ASSUME Grows
  PROVE  V!chosen \subseteq V!chosen'
<1>. SUFFICES ASSUME NEW v \in Decree, NEW b \in Nat, NEW Q \in Majorities,
                     \A a \in Q : <<b, v>> \in votes[a]
              PROVE  \A a \in Q : <<b, v>> \in votes'[a]
  BY DEF V!chosen, V!ChosenAt, V!VotedFor, V!Ballot, Majorities
<1>. QED  BY DEF Grows, Majorities

-----------------------------------------------------------------------------
(***************************************************************************)
(* The choice of a decree: the greatest vote a majority reported makes its *)
(* decree safe, and a majority that reports no vote makes every decree so. *)
(***************************************************************************)
LEMMA ReportsShowSafe ==
  ASSUME TypeOK, NEW p \in Priest, NEW b \in Ballot, NEW d \in Decree,
         IsMajority(Senders(nodes[p])),
         \A q \in Priest : nodes[p].prevVotes[q].got =>
            Promise(q, b, nodes[p].prevVotes[q].bal, nodes[p].prevVotes[q].dec),
         MaxVoteDec(nodes[p]) = NoDecree \/ d = MaxVoteDec(nodes[p])
  PROVE  Safe(b, d)
<1>. DEFINE s == nodes[p]
            Q == Senders(s)
<1>1. s \in Node /\ Q \in SUBSET Priest
  BY DEF TypeOK, Senders
<1>2. \A q \in Q : Promise(q, b, s.prevVotes[q].bal, s.prevVotes[q].dec)
  BY DEF Senders
<1>3. \A q \in Q : V!VotedFor(q, s.prevVotes[q].bal, s.prevVotes[q].dec)
                     \/ s.prevVotes[q].bal = NoBallot
  BY <1>2 DEF Promise, V!VotedFor
<1>4. \A q \in Q : nodes[q].nextBal >= b
  BY <1>2 DEF Promise
<1>5. \A q \in Q : s.prevVotes[q].bal \in OptBallot
  BY <1>1 DEF Node, VoteSlot, NoVote, OptBallot
<1>6. ASSUME NEW c \in -1..(b-1),
             (c # -1) => \E q \in Q : <<c, d>> \in votes[q],
             \A q \in Q : s.prevVotes[q].bal <= c
      PROVE  V!ShowsSafeAt(Q, b, d)
  <2>1. ASSUME NEW x \in (c+1)..(b-1), NEW q \in Q, NEW w \in Decree, <<x, w>> \in votes[q]
        PROVE  FALSE
    <3>1. x <= s.prevVotes[q].bal
      BY <1>2, <2>1 DEF Promise, Ballot
    <3>2. s.prevVotes[q].bal \in Int /\ b \in Int
      BY <1>5, Constants DEF OptBallot, NoBallot, Ballot
    <3>. QED  BY <1>6, <2>1, <3>1, <3>2
  <2>2. \A q \in Q : [r \in Priest |-> nodes[r].nextBal][q] >= b
    BY <1>1, <1>4
  <2>. QED  BY <1>6, <2>1, <2>2 DEF V!ShowsSafeAt, V!VotedFor, V!DidNotVoteAt
<1>7. CASE \E r \in Priest : HasBal(s, r)
  <2>1. PICK q \in Priest : /\ HasBal(s, q)
                            /\ s.prevVotes[q].bal = MaxVoteBal(s)
                            /\ s.prevVotes[q].dec = MaxVoteDec(s)
    BY <1>1, <1>7, MaxVoteDecIs
  <2>2. /\ MaxVoteBal(s) \in Ballot
        /\ \A r \in Priest : HasBal(s, r) => s.prevVotes[r].bal <= MaxVoteBal(s)
    BY <1>1, <1>7, MaxVoteBalIs
  <2>3. q \in Q /\ s.prevVotes[q].bal # NoBallot
    BY <2>1 DEF HasBal, Senders
  <2>4. <<MaxVoteBal(s), MaxVoteDec(s)>> \in votes[q] /\ MaxVoteBal(s) < b
    BY <1>2, <2>1, <2>3 DEF Promise
  <2>5. MaxVoteDec(s) \in Decree
    BY <2>4 DEF TypeOK
  <2>6. d = MaxVoteDec(s)
    BY <2>5, Constants DEF Decree, NoDecree
  <2>7. MaxVoteBal(s) \in -1..(b-1) /\ MaxVoteBal(s) # -1
    BY <2>2, <2>4 DEF Ballot
  <2>8. \A r \in Q : s.prevVotes[r].bal <= MaxVoteBal(s)
    BY <2>2, <1>5 DEF HasBal, Senders, NoBallot, Ballot
  <2>9. V!ShowsSafeAt(Q, b, d)
    BY <1>6, <2>3, <2>4, <2>6, <2>7, <2>8
  <2>. QED  BY <1>1, <2>9 DEF Safe
<1>8. CASE \A r \in Priest : ~ HasBal(s, r)
  <2>1. \A q \in Q : s.prevVotes[q].bal <= -1
    BY <1>8 DEF HasBal, Senders, NoBallot
  <2>2. -1 \in -1..(b-1)
    BY DEF Ballot
  <2>3. V!ShowsSafeAt(Q, b, d)
    BY <1>6, <2>1, <2>2
  <2>. QED  BY <1>1, <2>3 DEF Safe
<1>. QED  BY <1>7, <1>8
=============================================================================
