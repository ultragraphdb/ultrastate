-------------------------- MODULE SynodMajorities ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What SynodProof assumes of the constants; that two majorities of priests *)
(* meet; and what the greatest vote reported to a priest is.               *)
(***************************************************************************)
EXTENDS SynodInvariant, FiniteSetTheorems, NaturalsInduction, TLAPS

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxBallot \in Nat
                    /\ MaxDecree \in Nat
                    /\ Buggy = FALSE

Majorities == {Q \in SUBSET Priest : IsMajority(Q)}

VP == INSTANCE VotingProof WITH Value <- Decree, Acceptor <- Priest,
        Quorum <- Majorities,
        votes <- votes, maxBal <- [p \in Priest |-> nodes[p].nextBal]

-----------------------------------------------------------------------------
(***************************************************************************)
(* Priests, ballots and majorities.                                        *)
(***************************************************************************)
LEMMA OwnerType == \A b \in Nat : Owner(b) \in Priest
BY Constants DEF Owner, Priest

LEMMA PriestFinite == IsFiniteSet(Priest) /\ Cardinality(Priest) = N
BY Constants, FS_Interval DEF Priest

LEMMA CardinalityOfPriests ==
  ASSUME NEW Q \in SUBSET Priest
  PROVE  Cardinality(Q) \in Nat
BY PriestFinite, FS_Subset, FS_CardinalityType

LEMMA LargerMajority ==
  ASSUME NEW Q \in SUBSET Priest, NEW R \in SUBSET Priest, Q \subseteq R, IsMajority(Q)
  PROVE  IsMajority(R)
<1>1. IsFiniteSet(R) /\ Cardinality(Q) <= Cardinality(R)
  BY PriestFinite, FS_Subset
<1>. QED  BY <1>1, CardinalityOfPriests, Constants DEF IsMajority

LEMMA MajoritiesMeet ==
  /\ \A Q \in Majorities : Q \subseteq Priest
  /\ \A Q, R \in Majorities : Q \cap R # {}
<1>1. SUFFICES ASSUME NEW Q \in Majorities, NEW R \in Majorities
               PROVE  Q \cap R # {}
  BY DEF Majorities
<1>2. /\ Q \subseteq Priest /\ R \subseteq Priest
      /\ 2 * Cardinality(Q) > N /\ 2 * Cardinality(R) > N
  BY DEF Majorities, IsMajority
<1>3. Cardinality(Q) + Cardinality(R) > Cardinality(Priest)
  BY <1>2, CardinalityOfPriests, PriestFinite, Constants
<1>. QED  BY <1>2, <1>3, PriestFinite, FS_MajoritiesIntersect

-----------------------------------------------------------------------------
(***************************************************************************)
(* The decree of the greatest reported vote.                               *)
(***************************************************************************)
LEMMA GreatestBallot ==
  ASSUME NEW T \in SUBSET Ballot, T # {}
  PROVE  \E x \in T : \A y \in T : y <= x
<1>. DEFINE P(k) == MaxBallot - k \in T
<1>1. PICK t \in T : TRUE
  OBVIOUS
<1>2. MaxBallot - t \in Nat /\ P(MaxBallot - t)
  BY Constants DEF Ballot
<1>. HIDE DEF P
<1>3. PICK m \in Nat : P(m) /\ \A k \in 0..(m-1) : ~ P(k)
  BY <1>2, SmallestNatural, Isa
<1>4. ASSUME NEW y \in T, y > MaxBallot - m PROVE FALSE
  <2>1. MaxBallot - y \in 0..(m-1) /\ P(MaxBallot - y)
    BY <1>4, Constants DEF Ballot, P
  <2>. QED  BY <1>3, <2>1
<1>. QED  BY <1>3, <1>4, Constants DEF P, Ballot

LEMMA MaxVoteBalIs ==
  ASSUME NEW s \in Node, NEW r \in Priest, HasBal(s, r)
  PROVE  /\ MaxVoteBal(s) \in Ballot
         /\ \E p \in Priest : HasBal(s, p) /\ s.prevVotes[p].bal = MaxVoteBal(s)
         /\ \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal <= MaxVoteBal(s)
<1>. DEFINE T == {s.prevVotes[p].bal : p \in {q \in Priest : HasBal(s, q)}}
            Is(x) == /\ \E p \in Priest : HasBal(s, p) /\ s.prevVotes[p].bal = x
                     /\ \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal <= x
<1>1. \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal \in Ballot
  BY DEF HasBal, Node, VoteSlot, NoVote, OptBallot
<1>2. T \in SUBSET Ballot /\ T # {}
  BY <1>1
<1>3. PICK x \in T : \A y \in T : y <= x
  BY <1>2, GreatestBallot
<1>4. x \in Ballot /\ Is(x)
  BY <1>2, <1>3
<1>5. MaxVoteBal(s) = CHOOSE y \in Ballot : Is(y)
  BY DEF MaxVoteBal
<1>6. MaxVoteBal(s) \in Ballot /\ Is(MaxVoteBal(s))
  BY <1>4, <1>5
<1>. QED  BY <1>6

LEMMA MaxVoteDecIs ==
  ASSUME NEW s \in Node, NEW r \in Priest, HasBal(s, r)
  PROVE  \E p \in Priest : /\ HasBal(s, p)
                           /\ s.prevVotes[p].bal = MaxVoteBal(s)
                           /\ s.prevVotes[p].dec = MaxVoteDec(s)
<1>. DEFINE top(p) == HasBal(s, p) /\ s.prevVotes[p].bal = MaxVoteBal(s)
            First(p) == top(p) /\ \A x \in 0..(p - 1) : ~ top(x)
            P(k) == k \in Priest /\ top(k)
<1>1. MaxVoteBal(s) \in Ballot /\ \E p \in Priest : top(p)
  BY MaxVoteBalIs
<1>2. PICK p \in Priest : top(p)
  BY <1>1
<1>3. p \in Nat /\ P(p)
  BY <1>2 DEF Priest
<1>. HIDE DEF P
<1>4. PICK m \in Nat : P(m) /\ \A k \in 0..(m-1) : ~ P(k)
  BY <1>3, SmallestNatural, Isa
<1>5. m \in Priest /\ First(m)
  BY <1>4, Constants DEF P, Priest
<1>6. MaxVoteDec(s) = s.prevVotes[CHOOSE q \in Priest : First(q)].dec
  <2>1. MaxVoteBal(s) # NoBallot
    BY <1>1, Constants DEF Ballot, NoBallot
  <2>. QED  BY <2>1, Zenon DEF MaxVoteDec
<1>. DEFINE c == CHOOSE q \in Priest : First(q)
<1>7. c \in Priest /\ First(c)
  BY <1>5
<1>. QED  BY <1>6, <1>7

LEMMA NoVoteReported ==
  ASSUME NEW s \in Node, \A p \in Priest : ~ HasBal(s, p)
  PROVE  MaxVoteDec(s) = NoDecree
BY DEF MaxVoteDec, MaxVoteBal

LEMMA MaxVoteDecType ==
  ASSUME NEW s \in Node
  PROVE  MaxVoteDec(s) \in OptDecree
<1>1. CASE \E r \in Priest : HasBal(s, r)
  BY <1>1, MaxVoteDecIs DEF Node, VoteSlot, NoVote, OptDecree
<1>2. CASE \A r \in Priest : ~ HasBal(s, r)
  BY <1>2, NoVoteReported DEF OptDecree
<1>. QED  BY <1>1, <1>2
=============================================================================
