-------------------------- MODULE ParliamentStable --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What no step undoes: a promise, a safe decree, a chosen one and a       *)
(* written one. Why the decree a president proposes is safe. And that at   *)
(* most one decree is chosen for each decree number.                       *)
(***************************************************************************)
EXTENDS ParliamentMoves

-----------------------------------------------------------------------------
(***************************************************************************)
(* Promises only rise, ledgers are only added to, and votes only grow, in  *)
(* ballots not yet passed.                                                 *)
(***************************************************************************)
Grows == \A q \in Legislator :
  /\ nodes'[q].nextBal >= nodes[q].nextBal
  /\ \A k \in Number :
       /\ nodes[q].outcome[k] # NoDecree => nodes'[q].outcome[k] = nodes[q].outcome[k]
       /\ votes[q][k] \subseteq votes'[q][k]
       /\ \A vt \in votes'[q][k] : vt \in votes[q][k] \/ vt[1] >= nodes[q].nextBal

LEMMA BalsInt ==
  ASSUME TypeOK, NEW q \in Legislator
  PROVE  /\ nodes[q].nextBal \in Int /\ nodes[q].lastTried \in Int
         /\ \A k \in Number : nodes[q].prevBal[k] \in Int
         /\ \A k \in Number : \A vt \in votes[q][k] :
              vt[1] \in Ballot /\ vt[1] \in Int /\ vt[1] >= 0 /\ vt[2] \in Decree
<1>1. nodes[q] \in Node /\ votes[q] \in [Number -> SUBSET (Ballot \X Decree)]
  BY DEF TypeOK
<1>. QED  BY <1>1, NodeTypes, BallotInt

LEMMA BalsIntNext ==
  ASSUME TypeOK', NEW q \in Legislator
  PROVE  /\ nodes'[q].nextBal \in Int /\ nodes'[q].lastTried \in Int
         /\ \A k \in Number : \A vt \in votes'[q][k] : vt[1] \in Int /\ vt[2] \in Decree
<1>1. nodes'[q] \in Node /\ votes'[q] \in [Number -> SUBSET (Ballot \X Decree)]
  BY DEF TypeOK
<1>. QED  BY <1>1, NodeTypes, BallotInt

LEMMA MovesGrow ==
  ASSUME TypeOK, NEW p \in Legislator, NEW e \in Event, NEW n, NEW O, Moves(p, e, n, O)
  PROVE  Grows
<1>. DEFINE s == nodes[p]
<1>1. Acts(s, e, n, O) /\ nodes'[p] = n
  BY DEF Moves
<1>2. ASSUME NEW q \in Legislator, q # p PROVE Grows!(q)
  BY <1>2, BalsInt DEF Moves
<1>3. n.nextBal >= s.nextBal
  BY <1>1, BalsInt, BallotInt
     DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets, SameVotes
<1>4. ASSUME NEW k \in Number, s.outcome[k] # NoDecree PROVE n.outcome[k] = s.outcome[k]
  BY <1>1, <1>4
     DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets
<1>5. ASSUME NEW k \in Number
      PROVE  /\ votes[p][k] \subseteq votes'[p][k]
             /\ \A vt \in votes'[p][k] : vt \in votes[p][k] \/ vt[1] >= s.nextBal
  <2>1. CASE e.tag # "BeginBallot"
    BY <2>1 DEF Moves
  <2>2. CASE e.tag = "BeginBallot"
    <3>1. e.b = s.nextBal
      BY <1>1, <2>2 DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets
    <3>. QED  BY <2>2, <3>1, BalsInt DEF Moves
  <2>. QED  BY <2>1, <2>2
<1>6. Grows!(p)
  BY <1>1, <1>3, <1>4, <1>5
<1>. QED  BY <1>2, <1>6 DEF Grows

-----------------------------------------------------------------------------
(***************************************************************************)
(* The invariant's terms in the next state, for arguments of this one.     *)
(***************************************************************************)
PromiseNext(k, q, b, vb, vd) ==
  /\ nodes'[q].nextBal >= b
  /\ vb < b
  /\ vb # NoBallot => <<vb, vd>> \in votes'[q][k]
  /\ \A vt \in votes'[q][k] : vt[1] < b => vt[1] <= vb

CoversNext(k, Q, b, v) ==
  /\ v.bal < b
  /\ v.bal = NoBallot => v.dec = NoDecree
  /\ v.bal # NoBallot => \E q \in Q : <<v.bal, v.dec>> \in votes'[q][k]
  /\ \A q \in Q : \A vt \in votes'[q][k] : vt[1] < b => vt[1] <= v.bal

SafeNext(k, b, d) ==
  \E Q \in Quorum :
    /\ \A a \in Q : nodes'[a].nextBal >= b
    /\ \E c \in -1..(b - 1) :
         /\ (c # -1) => \E a \in Q : <<c, d>> \in votes'[a][k]
         /\ \A x \in (c + 1)..(b - 1), a \in Q : \A w \in Decree : <<x, w>> \notin votes'[a][k]

ChosenNext(k) == {d \in Decree : \E b \in Ballot : \E Q \in Quorum :
                                   \A p \in Q : <<b, d>> \in votes'[p][k]}

LEMMA NextTerms ==
  /\ \A k, q, b, vb, vd : Promise(k, q, b, vb, vd)' <=> PromiseNext(k, q, b, vb, vd)
  /\ \A k \in Number : Chosen(k)' = ChosenNext(k)
BY DEF Promise, PromiseNext, Chosen, ChosenIn, ChosenNext

LEMMA PromiseStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW k \in Number, NEW q \in Legislator, NEW b \in Ballot,
         NEW vb, NEW vd, Promise(k, q, b, vb, vd)
  PROVE  PromiseNext(k, q, b, vb, vd)
BY BalsInt, BalsIntNext, BallotInt DEF Promise, PromiseNext, Grows

LEMMA CoversStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW k \in Number, NEW Q \in SUBSET Legislator,
         NEW b \in Ballot, NEW v, \A q \in Q : nodes[q].nextBal >= b, Covers(k, Q, b, v)
  PROVE  CoversNext(k, Q, b, v)
BY BalsInt, BalsIntNext, BallotInt DEF Covers, CoversNext, Grows

LEMMA NextBalStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW q \in Legislator, NEW b \in Ballot, nodes[q].nextBal >= b
  PROVE  nodes'[q].nextBal >= b
BY BalsInt, BalsIntNext, BallotInt DEF Grows

LEMMA SafeStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW k \in Number, NEW b \in Ballot, NEW d, Safe(k, b, d)
  PROVE  SafeNext(k, b, d)
<1>1. PICK Q \in Quorum : Shows(k, Q, b, d)
  BY DEF Safe
<1>2. Q \subseteq Legislator /\ b \in Nat
  BY BallotInt DEF Quorum
<1>3. \A a \in Q : nodes[a].nextBal >= b /\ nodes'[a].nextBal >= b
  BY <1>1, <1>2, NextBalStays DEF Shows
<1>4. PICK c \in -1..(b - 1) :
         /\ (c # -1) => \E a \in Q : <<c, d>> \in votes[a][k]
         /\ \A x \in (c + 1)..(b - 1), a \in Q : \A w \in Decree : <<x, w>> \notin votes[a][k]
  BY <1>1 DEF Shows
<1>5. (c # -1) => \E a \in Q : <<c, d>> \in votes'[a][k]
  BY <1>2, <1>4 DEF Grows
<1>6. ASSUME NEW x \in (c + 1)..(b - 1), NEW a \in Q, NEW w \in Decree,
             <<x, w>> \in votes'[a][k]
      PROVE  FALSE
  <2>1. <<x, w>> \in votes[a][k] \/ x >= nodes[a].nextBal
    BY <1>2, <1>6 DEF Grows
  <2>. QED  BY <1>2, <1>3, <1>4, <1>6, <2>1, BalsInt
<1>. QED  BY <1>3, <1>5, <1>6 DEF SafeNext

LEMMA ChosenStays ==
  ASSUME Grows, NEW k \in Number
  PROVE  Chosen(k) \subseteq ChosenNext(k)
BY DEF Grows, Chosen, ChosenIn, ChosenNext, Quorum

-----------------------------------------------------------------------------
(***************************************************************************)
(* The last vote a quorum reported makes its decree safe; a quorum that    *)
(* reported none makes every decree safe.                                  *)
(***************************************************************************)
LEMMA CoversShowSafe ==
  ASSUME TypeOK, NEW k \in Number, NEW Q \in Quorum, NEW b \in Ballot, NEW v \in Vote,
         NEW d \in Decree, \A q \in Q : nodes[q].nextBal >= b, Covers(k, Q, b, v),
         v.dec # NoDecree => d = v.dec
  PROVE  Safe(k, b, d)
<1>1. Q \subseteq Legislator /\ b \in Nat /\ v.bal \in Int /\ v.bal >= -1
  BY BallotInt DEF Quorum, Vote
<1>2. v.bal \in -1..(b - 1)
  BY <1>1 DEF Covers
<1>3. v.bal # -1 => \E a \in Q : <<v.bal, d>> \in votes[a][k]
  <2>1. ASSUME v.bal # -1 PROVE \E a \in Q : <<v.bal, v.dec>> \in votes[a][k] /\ v.dec \in Decree
    BY <1>1, <2>1, BalsInt DEF Covers, NoBallot
  <2>. QED  BY <2>1, DecreeNo
<1>4. ASSUME NEW x \in (v.bal + 1)..(b - 1), NEW a \in Q, NEW w \in Decree,
             <<x, w>> \in votes[a][k]
      PROVE  FALSE
  <2>1. x < b => x <= v.bal
    BY <1>4 DEF Covers
  <2>. QED  BY <1>1, <1>4, <2>1
<1>5. Shows(k, Q, b, d)
  BY <1>2, <1>3, <1>4 DEF Shows
<1>. QED  BY <1>5 DEF Safe

-----------------------------------------------------------------------------
(***************************************************************************)
(* At most one decree is chosen for each number. Once a quorum chose d in  *)
(* ballot c, every later vote is for d, by induction on its ballot: the    *)
(* quorum that shows it safe shares a legislator with the one that chose d. *)
(***************************************************************************)
LEMMA VoteSafe ==
  ASSUME VotedInv, BeginInv, NEW k \in Number, NEW q \in Legislator, NEW b, NEW d,
         <<b, d>> \in votes[q][k]
  PROVE  /\ Safe(k, b, d)
         /\ \A r \in Legislator : \A w : <<b, w>> \in votes[r][k] => w = d
<1>1. PICK m \in net : m.tag = "BeginBallot" /\ m.num = k /\ m.b = b /\ m.d = d
  BY DEF VotedInv
<1>2. ASSUME NEW r \in Legislator, NEW w, <<b, w>> \in votes[r][k] PROVE w = d
  <2>1. PICK x \in net : x.tag = "BeginBallot" /\ x.num = k /\ x.b = b /\ x.d = w
    BY <1>2 DEF VotedInv
  <2>. QED  BY <1>1, <2>1 DEF BeginInv
<1>. QED  BY <1>1, <1>2 DEF BeginInv

LEMMA LaterVotes ==
  ASSUME TypeOK, VotedInv, BeginInv, NEW k \in Number, NEW c \in Ballot, NEW d \in Decree,
         ChosenIn(k, c, d)
  PROVE  \A b \in Nat : b >= c =>
           \A q \in Legislator : \A w : <<b, w>> \in votes[q][k] => w = d
<1>. DEFINE P(b) == b >= c => \A q \in Legislator : \A w : <<b, w>> \in votes[q][k] => w = d
<1>0. PICK R \in Quorum : \A a \in R : <<c, d>> \in votes[a][k]
  BY DEF ChosenIn
<1>1. R \subseteq Legislator /\ R # {} /\ c \in Nat
  BY QuorumsMeet, BallotInt DEF Quorum
<1>2. ASSUME NEW b \in Nat, \A x \in 0..(b - 1) : P(x) PROVE P(b)
  <2>1. SUFFICES ASSUME b >= c, NEW q \in Legislator, NEW w, <<b, w>> \in votes[q][k]
                 PROVE  w = d
    OBVIOUS
  <2>2. CASE b = c
    BY <1>0, <1>1, <2>1, <2>2, VoteSafe
  <2>3. CASE b > c
    <3>1. PICK Q \in Quorum : Shows(k, Q, b, w)
      BY <2>1, VoteSafe DEF Safe
    <3>2. PICK x \in -1..(b - 1) :
             /\ (x # -1) => \E a \in Q : <<x, w>> \in votes[a][k]
             /\ \A y \in (x + 1)..(b - 1), a \in Q : \A z \in Decree : <<y, z>> \notin votes[a][k]
      BY <3>1 DEF Shows
    <3>3. PICK a \in Legislator : a \in Q /\ a \in R
      BY QuorumsMeet
    <3>4. x >= c
      <4>1. <<c, d>> \in votes[a][k]
        BY <1>0, <3>3
      <4>2. x < c => c \in (x + 1)..(b - 1)
        BY <1>1, <2>3
      <4>. QED  BY <1>1, <3>2, <3>3, <4>1, <4>2
    <3>5. PICK h \in Q : <<x, w>> \in votes[h][k]
      BY <1>1, <3>2, <3>4
    <3>6. x \in 0..(b - 1) /\ h \in Legislator
      BY <1>1, <3>4 DEF Quorum
    <3>. QED  BY <1>2, <3>4, <3>5, <3>6
  <2>. QED  BY <1>1, <2>1, <2>2, <2>3
<1>3. \A b \in Nat : P(b)
  <2>. HIDE DEF P
  <2>. QED  BY <1>2, GeneralNatInduction, Isa
<1>. QED  BY <1>3

LEMMA ChosenOnce ==
  ASSUME TypeOK, VotedInv, BeginInv, NEW k \in Number, NEW d \in Chosen(k), NEW w \in Chosen(k)
  PROVE  d = w
<1>1. PICK b \in Ballot, c \in Ballot : ChosenIn(k, b, d) /\ ChosenIn(k, c, w)
  BY DEF Chosen
<1>2. d \in Decree /\ w \in Decree /\ b \in Nat /\ c \in Nat
  BY BallotInt DEF Chosen
<1>3. PICK q \in Legislator, r \in Legislator :
        <<b, d>> \in votes[q][k] /\ <<c, w>> \in votes[r][k]
  BY <1>1, QuorumsMeet DEF ChosenIn
<1>4. CASE b <= c
  BY <1>1, <1>2, <1>3, <1>4, LaterVotes
<1>5. CASE c <= b
  BY <1>1, <1>2, <1>3, <1>5, LaterVotes
<1>. QED  BY <1>2, <1>4, <1>5
=============================================================================
