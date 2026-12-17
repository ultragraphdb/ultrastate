------------------------ MODULE ParliamentMajorities ------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What the proofs assume of the constants; that two majorities of         *)
(* legislators meet; the types of messages; and the prefix of a ledger.    *)
(***************************************************************************)
EXTENDS ParliamentInvariant, FiniteSetTheorems, NaturalsInduction, TLAPS

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxBallot \in Nat
                    /\ MaxDecree \in Nat
                    /\ MaxNumber \in Nat
                    /\ Buggy = FALSE

-----------------------------------------------------------------------------
LEMMA OwnerType == \A b \in Nat : Owner(b) \in Legislator
BY Constants DEF Owner, Legislator

LEMMA LegislatorFinite == IsFiniteSet(Legislator) /\ Cardinality(Legislator) = N
BY Constants, FS_Interval DEF Legislator

LEMMA CardinalityOfLegislators ==
  ASSUME NEW Q \in SUBSET Legislator
  PROVE  Cardinality(Q) \in Nat
BY LegislatorFinite, FS_Subset, FS_CardinalityType

LEMMA QuorumsMeet ==
  ASSUME NEW Q \in Quorum, NEW R \in Quorum
  PROVE  \E a \in Legislator : a \in Q /\ a \in R
<1>1. /\ Q \subseteq Legislator /\ R \subseteq Legislator
      /\ 2 * Cardinality(Q) > N /\ 2 * Cardinality(R) > N
  BY DEF Quorum, IsMajority
<1>2. Cardinality(Q) + Cardinality(R) > Cardinality(Legislator)
  BY <1>1, CardinalityOfLegislators, LegislatorFinite, Constants
<1>3. Q \cap R # {}
  BY <1>1, <1>2, LegislatorFinite, FS_MajoritiesIntersect
<1>. QED  BY <1>1, <1>3

-----------------------------------------------------------------------------
(***************************************************************************)
(* The types of a message's fields, by its tag, and of a node's.           *)
(***************************************************************************)
LEMMA BallotInt == /\ \A b \in OptBallot : b \in Int /\ b >= -1
                   /\ \A b \in Ballot : b \in Nat /\ b \in OptBallot /\ b # NoBallot
                   /\ \A b \in OptBallot : b # NoBallot => b \in Ballot
BY Constants DEF OptBallot, Ballot, NoBallot

LEMMA NumberInt == /\ \A k \in Number : k \in Nat
                   /\ \A k \in OptNumber : k \in Int
BY Constants DEF OptNumber, Number, NoNumber

LEMMA DecreeNo == /\ \A d \in Decree : d # NoDecree
                  /\ \A d \in OptDecree : d # NoDecree => d \in Decree
BY Constants DEF Decree, OptDecree, NoDecree

LEMMA MessageTypes ==
  ASSUME NEW m \in Message
  PROVE  /\ m.to \in Legislator
         /\ m.tag = "NextBallot" => m.b \in Ballot /\ m.n \in OptNumber
         /\ m.tag = "LastVote" =>
              /\ m.b \in Ballot /\ m.pst \in Legislator
              /\ m.vote \in [Number -> Vote] /\ m.known \in [Number -> OptDecree]
         /\ m.tag = "BeginBallot" =>
              /\ m.b \in Ballot /\ m.q \in SUBSET Legislator
              /\ m.num \in Number /\ m.d \in Decree
         /\ m.tag = "Voted" => m.b \in Ballot /\ m.num \in Number /\ m.pst \in Legislator
         /\ m.tag = "Success" => m.num \in Number /\ m.d \in Decree
BY DEF Message

LEMMA LocalTypes ==
  ASSUME NEW e \in LocalEvent
  PROVE  /\ e.tag \in {"TryNewBallot", "Propose", "Forget"}
         /\ e.tag = "TryNewBallot" => e.b \in Ballot
         /\ e.tag = "Propose" => e.num \in Number /\ e.d \in Decree
BY DEF LocalEvent

LEMMA MessageTags ==
  ASSUME NEW m \in Message
  PROVE  m.tag \in {"NextBallot", "LastVote", "BeginBallot", "Voted", "Success"}
BY DEF Message

LEMMA NodeTypes ==
  ASSUME NEW s \in Node
  PROVE  /\ s.me \in Legislator /\ s.outcome \in [Number -> OptDecree]
         /\ s.lastTried \in OptBallot /\ s.nextBal \in OptBallot
         /\ s.prevBal \in [Number -> OptBallot] /\ s.prevDec \in [Number -> OptDecree]
         /\ s.status \in Status /\ s.senders \in SUBSET Legislator
         /\ s.maxVote \in [Number -> Vote] /\ s.quorum \in SUBSET Legislator
         /\ s.decree \in [Number -> OptDecree]
         /\ s.voters \in [Number -> SUBSET Legislator]
BY DEF Node

-----------------------------------------------------------------------------
(***************************************************************************)
(* The n of NextBallot: the ledger holds every decree up to it.            *)
(***************************************************************************)
LEMMA PrefixIs ==
  ASSUME NEW s \in Node
  PROVE  /\ Prefix(s) \in OptNumber
         /\ \A k \in Number : k <= Prefix(s) => s.outcome[k] # NoDecree
<1>1. CASE \A k \in Number : s.outcome[k] # NoDecree
  BY <1>1, Constants DEF Prefix, OptNumber, Number
<1>2. CASE ~ \A k \in Number : s.outcome[k] # NoDecree
  <2>. DEFINE Open(k) == k \in Number /\ s.outcome[k] = NoDecree
              First(k) == s.outcome[k] = NoDecree /\ \A j \in 0..(k - 1) : s.outcome[j] # NoDecree
  <2>1. PICK k \in Nat : Open(k)
    BY <1>2, NumberInt
  <2>. HIDE DEF Open
  <2>2. PICK m \in Nat : Open(m) /\ \A j \in 0..(m - 1) : ~ Open(j)
    BY <2>1, SmallestNatural, Isa
  <2>3. m \in Number /\ First(m)
    BY <2>2, Constants DEF Open, Number
  <2>. DEFINE c == CHOOSE k \in Number : First(k)
  <2>4. c \in Number /\ First(c)
    BY <2>3
  <2>5. Prefix(s) = c - 1
    BY <1>2 DEF Prefix
  <2>. HIDE DEF c
  <2>6. c - 1 \in OptNumber
    BY <2>4, Constants DEF OptNumber, Number, NoNumber
  <2>7. \A k \in Number : k <= c - 1 => k \in 0..(c - 1)
    BY <2>4, Constants DEF Number
  <2>. QED  BY <2>4, <2>5, <2>6, <2>7
<1>. QED  BY <1>1, <1>2
=============================================================================
