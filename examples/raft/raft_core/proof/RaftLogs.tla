------------------------------ MODULE RaftLogs ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Two majorities of servers meet; logs that come from the leaders' logs;  *)
(* and what stays true while terms rise and logs, messages and elections   *)
(* are added.                                                              *)
(***************************************************************************)
EXTENDS RaftInvariant, FiniteSetTheorems, TLAPS

-----------------------------------------------------------------------------
LEMMA ServerFinite == IsFiniteSet(Server) /\ Cardinality(Server) = N
BY Constants, FS_Interval DEF Server

LEMMA CardinalityOfServers ==
  ASSUME NEW Q \in SUBSET Server
  PROVE  Cardinality(Q) \in Nat /\ IsFiniteSet(Q)
BY ServerFinite, FS_Subset, FS_CardinalityType

LEMMA QuorumsMeet ==
  ASSUME NEW Q \in Quorum, NEW R \in Quorum
  PROVE  \E a \in Server : a \in Q /\ a \in R
<1>1. /\ Q \subseteq Server /\ R \subseteq Server
      /\ 2 * Cardinality(Q) > N /\ 2 * Cardinality(R) > N
  BY DEF Quorum, IsMajority
<1>2. Cardinality(Q) + Cardinality(R) > Cardinality(Server)
  BY <1>1, CardinalityOfServers, ServerFinite, Constants
<1>3. Q \cap R # {}
  BY <1>1, <1>2, ServerFinite, FS_MajoritiesIntersect
<1>. QED  BY <1>1, <1>3

LEMMA QuorumGrows ==
  ASSUME NEW Q \in SUBSET Server, NEW R \in SUBSET Server, Q \subseteq R, IsMajority(Q)
  PROVE  R \in Quorum
<1>1. Cardinality(Q) <= Cardinality(R)
  BY CardinalityOfServers, FS_Subset
<1>. QED  BY <1>1, CardinalityOfServers, Constants DEF Quorum, IsMajority

\* A server that is a majority by itself is the only one.
LEMMA SingleServer ==
  ASSUME NEW l \in Server, NEW x \in Server, IsMajority({l})
  PROVE  x = l
<1>1. Cardinality({l}) = 1
  BY FS_Singleton
<1>. QED  BY <1>1, Constants DEF IsMajority, Server

-----------------------------------------------------------------------------
LEMMA BSeqIs ==
  ASSUME NEW T, NEW n \in Nat, NEW a
  PROVE  a \in BSeq(T, n) <=> a \in Seq(T) /\ Len(a) <= n
BY DEF BSeq

LEMMA TermNat == /\ \A t \in Term : t \in Nat
                 /\ \A i \in Index : i \in Nat /\ i <= MaxLog
                 /\ Nil \notin Server
BY Constants DEF Term, Index, Nil, Server

LEMMA NodeTypes ==
  ASSUME NEW s \in Node
  PROVE  /\ s.me \in Server /\ s.currentTerm \in Term /\ s.votedFor \in OptServer
         /\ s.log \in Seq(Entry) /\ Len(s.log) \in Nat /\ Len(s.log) <= MaxLog
         /\ s.state \in Role /\ s.commitIndex \in Index /\ s.votesGranted \in SUBSET Server
         /\ s.nextIndex \in [Server -> 1..(MaxLog + 1)] /\ s.matchIndex \in [Server -> Index]
         /\ \A i \in 1..Len(s.log) : s.log[i] \in Entry
BY BSeqIs, Constants DEF Node

LEMMA EntryIs ==
  /\ \A x \in Entry : x.term \in Term /\ x.val \in Value /\ x = [term |-> x.term, val |-> x.val]
  /\ \A t \in Term, v \in Value : [term |-> t, val |-> v] \in Entry
BY DEF Entry

LEMMA MessageTypes ==
  ASSUME NEW m \in Message
  PROVE  /\ m.to \in Server /\ m.term \in Term
         /\ m.tag \in {"RequestVote", "RequestVoteResponse", "AppendEntries",
                       "AppendEntriesResponse"}
         /\ m.tag = "RequestVote" =>
              m.candidateId \in Server /\ m.lastLogIndex \in Index /\ m.lastLogTerm \in Term
         /\ m.tag = "RequestVoteResponse" =>
              /\ m.from \in Server /\ m.voteGranted \in BOOLEAN
              /\ m.voteGranted => m = GrantMsg(m.from, m.to, m.term)
         /\ m.tag = "AppendEntries" =>
              /\ m.leaderId \in Server /\ m.prevLogIndex \in Index /\ m.prevLogTerm \in Term
              /\ m.entries \in Seq(Entry) /\ Len(m.entries) \in 0..1 /\ m.leaderCommit \in Index
         /\ m.tag = "AppendEntriesResponse" =>
              /\ m.from \in Server /\ m.success \in BOOLEAN /\ m.matchIndex \in Index
              /\ m.success => m = Ack(m.to, m.from, m.term, m.matchIndex)
<1>1. \A a \in BSeq(Entry, 1) : a \in Seq(Entry) /\ Len(a) \in 0..1
  BY BSeqIs
<1>. QED  BY <1>1 DEF Message, GrantMsg, Ack

LEMMA GrantIs ==
  \A nt, q, c, t : Grant(nt, q, c, t) <=> GrantMsg(q, c, t) \in nt
BY DEF Grant

-----------------------------------------------------------------------------
(***************************************************************************)
(* Logs. Two logs with an entry of one term at one index agree up to it:   *)
(* Log Matching.                                                           *)
(***************************************************************************)
LEMMA LogsAgree ==
  ASSUME NEW L, NEW a \in Seq(Entry), NEW b \in Seq(Entry), LogOk(L, a), LogOk(L, b),
         NEW i \in Nat, i >= 1, i <= Len(a), i <= Len(b), a[i].term = b[i].term
  PROVE  \A j \in 1..i : a[j] = b[j]
BY DEF LogOk

\* A log that holds an entry of term t at k agrees with the log of t's leader.
LEMMA HasIs ==
  ASSUME NEW L, NEW a \in Seq(Entry), LogOk(L, a), NEW k \in Nat, k >= 1, NEW t, Has(a, k, t)
  PROVE  /\ k <= Len(L[t]) /\ \A j \in 1..k : a[j] = L[t][j]
         /\ Has(L[t], k, t)
BY DEF LogOk, Has

\* Terms never fall along a log.
LEMMA TermsRise ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW el, LeadersInv(L, el), NEW a \in Seq(Entry),
         LogOk(L, a), NEW i \in Nat, NEW j \in Nat, 1 <= j, j <= i, i <= Len(a)
  PROVE  a[j].term <= a[i].term
<1>1. a[i] \in Entry /\ a[i].term \in Term /\ i \in 1..Len(a) /\ j \in 1..i
  BY EntryIs
<1>2. i <= Len(L[a[i].term]) /\ a[j] = L[a[i].term][j]
  BY <1>1 DEF LogOk
<1>3. L[a[i].term] \in Seq(Entry)
  BY <1>1
<1>. QED  BY <1>1, <1>2, <1>3 DEF LeadersInv

LEMMA LeaderLogOk ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW el, LeadersInv(L, el), NEW t \in Term
  PROVE  /\ LogOk(L, L[t]) /\ L[t] \in Seq(Entry) /\ Len(L[t]) \in Nat
         /\ \A i \in 1..Len(L[t]) : L[t][i].term <= t /\ L[t][i] \in Entry
         /\ L[t] # <<>> => \E x \in Server : <<t, x>> \in el
         /\ Len(L[t]) > 0 => \E x \in Server : <<t, x>> \in el
BY DEF LeadersInv

\* A log as up to date as one that holds (k, t) holds it too, unless no
\* majority can accept it any more.
LEMMA UpToDateHas ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW ns, NEW nt, NEW el,
         LeadersInv(L, el), CompleteInv(L, ns, nt, el),
         NEW a \in Seq(Entry), NEW b \in Seq(Entry), LogOk(L, a), LogOk(L, b),
         NEW t \in Term, NEW k \in 1..MaxLog, Has(a, k, t), UpToDate(LastTerm(b), Len(b), a)
  PROVE  Dead(L, ns, nt, el, k, t) \/ Has(b, k, t)
<1>. DEFINE w == a[Len(a)].term
            x == b[Len(b)].term
<1>1. /\ Len(a) \in Nat /\ Len(b) \in Nat /\ k \in Nat /\ k >= 1 /\ k <= Len(a) /\ a # <<>>
      /\ a[k].term = t /\ a[Len(a)] \in Entry /\ w \in Term /\ w \in Nat /\ t \in Nat
  BY Constants, EntryIs, TermNat DEF Has
<1>2. LastTerm(a) = w /\ t <= w
  BY <1>1, TermsRise DEF LastTerm
<1>3. CASE LastTerm(b) = w /\ Len(b) >= Len(a)
  <2>1. b # <<>> /\ x = w
    BY <1>1, <1>3 DEF LastTerm
  <2>2. a[k] = L[w][k]
    BY <1>1 DEF LogOk
  <2>3. b[k] = L[w][k]
    BY <1>1, <1>3, <2>1 DEF LogOk
  <2>. QED  BY <1>1, <1>3, <2>2, <2>3 DEF Has
<1>4. CASE LastTerm(b) > w
  <2>1. b # <<>> /\ LastTerm(b) = x /\ Len(b) \in 1..Len(b)
    BY <1>1, <1>4 DEF LastTerm
  <2>2. x \in Term /\ x \in Nat /\ x > t
    BY <1>1, <1>2, <1>4, <2>1, EntryIs, TermNat
  <2>3. Len(b) <= Len(L[x]) /\ \A j \in 1..Len(b) : b[j] = L[x][j]
    BY <2>1 DEF LogOk
  <2>4. PICK y \in Server : <<x, y>> \in el
    BY <1>1, <2>1, <2>2, <2>3, LeaderLogOk
  <2>5. Has(L[t], k, t)
    BY <1>1, HasIs
  <2>6. Dead(L, ns, nt, el, k, t) \/ Has(L[x], k, t)
    BY <2>2, <2>4, <2>5 DEF CompleteInv
  <2>7. ASSUME Has(L[x], k, t) PROVE Has(b, k, t)
    <3>1. k < Len(b)
      <4>1. ASSUME k >= Len(b) PROVE FALSE
        <5>1. L[x][Len(b)].term <= L[x][k].term
          BY <1>1, <2>1, <2>2, <2>3, <2>7, <4>1, LeaderLogOk, TermsRise DEF Has
        <5>2. L[x][Len(b)].term = x
          BY <2>1, <2>3
        <5>3. L[x][k].term = t
          BY <2>7 DEF Has
        <5>. HIDE DEF x
        <5>. QED  BY <1>1, <2>2, <5>1, <5>2, <5>3
      <4>. QED  BY <1>1, <4>1
    <3>. QED  BY <1>1, <2>3, <2>7, <3>1 DEF Has
  <2>. QED  BY <2>6, <2>7
<1>. QED  BY <1>2, <1>3, <1>4 DEF UpToDate

-----------------------------------------------------------------------------
(***************************************************************************)
(* A later state: terms rose, leaders' logs, messages and elections were   *)
(* added, and no server accepted anything in a term it had left.           *)
(***************************************************************************)
Extends(L, M) ==
  \A t \in Term : Len(L[t]) <= Len(M[t]) /\ \A i \in 1..Len(L[t]) : M[t][i] = L[t][i]

Later(L, ns, nt, el, M, ms, mt, dl) ==
  /\ L \in [Term -> Seq(Entry)] /\ M \in [Term -> Seq(Entry)] /\ Extends(L, M)
  /\ nt \subseteq mt /\ el \subseteq dl
  /\ \A q \in Server : /\ ns[q].currentTerm \in Term /\ ms[q].currentTerm \in Term
                       /\ ms[q].currentTerm >= ns[q].currentTerm
  /\ \A q \in Server, t \in Term, k \in 1..MaxLog :
       (t < ns[q].currentTerm /\ Accepted(M, mt, dl, q, k, t)) => Accepted(L, nt, el, q, k, t)

LEMMA HasStays ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW M \in [Term -> Seq(Entry)], Extends(L, M),
         NEW u \in Term, NEW k \in Nat, k >= 1, NEW t, Has(L[u], k, t)
  PROVE  Has(M[u], k, t)
BY DEF Has, Extends

LEMMA LogOkStays ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW M \in [Term -> Seq(Entry)], Extends(L, M),
         NEW a \in Seq(Entry), LogOk(L, a)
  PROVE  LogOk(M, a)
<1>. SUFFICES ASSUME NEW i \in 1..Len(a)
              PROVE  i <= Len(M[a[i].term]) /\ \A j \in 1..i : a[j] = M[a[i].term][j]
  BY DEF LogOk
<1>1. a[i].term \in Term
  BY EntryIs
<1>. QED  BY <1>1 DEF LogOk, Extends

LEMMA AcceptedStays ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW M, NEW ms, NEW mt, NEW dl,
         Later(L, ns, nt, el, M, ms, mt, dl),
         NEW q, NEW k \in 1..MaxLog, NEW t \in Term, Accepted(L, nt, el, q, k, t)
  PROVE  Accepted(M, mt, dl, q, k, t)
BY Constants DEF Later, Extends, Accepted

LEMMA DeadStays ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW M, NEW ms, NEW mt, NEW dl,
         Later(L, ns, nt, el, M, ms, mt, dl),
         NEW k \in 1..MaxLog, NEW t \in Term, Dead(L, ns, nt, el, k, t)
  PROVE  Dead(M, ms, mt, dl, k, t)
<1>1. PICK Q \in Quorum : \A q \in Q : ns[q].currentTerm > t /\ ~ Accepted(L, nt, el, q, k, t)
  BY DEF Dead
<1>2. Q \subseteq Server
  BY DEF Quorum
<1>3. ASSUME NEW q \in Q PROVE ms[q].currentTerm > t /\ ~ Accepted(M, mt, dl, q, k, t)
  BY <1>1, <1>2, <1>3, TermNat DEF Later
<1>. QED  BY <1>3 DEF Dead

LEMMA CommitStays ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW M, NEW ms, NEW mt, NEW dl,
         Later(L, ns, nt, el, M, ms, mt, dl),
         NEW c \in Index \X Term \X Term \X Value, CommitOk(L, nt, el, c)
  PROVE  CommitOk(M, mt, dl, c)
<1>1. PICK k \in c[1]..MaxLog :
        /\ Has(L[c[2]], k, c[2])
        /\ L[c[2]][c[1]] = [term |-> c[3], val |-> c[4]]
        /\ \E Q \in Quorum : \A q \in Q : Accepted(L, nt, el, q, k, c[2])
  BY DEF CommitOk
<1>2. c[1] \in Nat /\ c[1] >= 1 /\ c[2] \in Term /\ k \in 1..MaxLog
  BY TermNat, Constants DEF CommitOk
<1>3. /\ L \in [Term -> Seq(Entry)] /\ M \in [Term -> Seq(Entry)] /\ Extends(L, M)
  BY DEF Later
<1>4. Has(M[c[2]], k, c[2])
  BY <1>1, <1>2, <1>3, HasStays
<1>5. M[c[2]][c[1]] = L[c[2]][c[1]]
  BY <1>1, <1>2, <1>3 DEF Extends, Has
<1>6. \E Q \in Quorum : \A q \in Q : Accepted(M, mt, dl, q, k, c[2])
  BY <1>1, <1>2, AcceptedStays
<1>. QED  BY <1>1, <1>2, <1>4, <1>5, <1>6 DEF CommitOk

\* What a majority accepted is not dead.
LEMMA AcceptedNotDead ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW k, NEW t, Dead(L, ns, nt, el, k, t),
         NEW Q \in Quorum, \A q \in Q : Accepted(L, nt, el, q, k, t)
  PROVE  FALSE
BY QuorumsMeet DEF Dead
=============================================================================
