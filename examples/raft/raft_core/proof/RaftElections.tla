--------------------------- MODULE RaftElections ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A candidate with the votes of a majority becomes leader: the small step *)
(* that puts a new log in the table of the leaders' logs. It keeps the     *)
(* invariant, and a term has one leader.                                   *)
(***************************************************************************)
EXTENDS RaftServers

\* Election Safety.
LEMMA OneLeader ==
  ASSUME NEW ns, NEW nt, NEW el, VotesInv(ns, nt, el),
         NEW t \in Term, NEW x \in Server, NEW y \in Server, <<t, x>> \in el, <<t, y>> \in el
  PROVE  x = y
<1>1. PICK Q \in Quorum : \A q \in Q : q = x \/ Grant(nt, q, x, t)
  BY DEF VotesInv
<1>2. PICK R \in Quorum : \A q \in R : q = y \/ Grant(nt, q, y, t)
  BY DEF VotesInv
<1>3. PICK q \in Server : q \in Q /\ q \in R
  BY QuorumsMeet
<1>4. \A c \in Server : (Grant(nt, x, c, t) => c = x) /\ (Grant(nt, y, c, t) => c = y)
  BY DEF VotesInv
<1>5. Grant(nt, q, x, t) /\ Grant(nt, q, y, t) => x = y
  BY DEF VotesInv
<1>. QED  BY <1>1, <1>2, <1>3, <1>4, <1>5

-----------------------------------------------------------------------------
Becomes(p, s, n) ==
  /\ n \in Node /\ n.me = s.me /\ n.log = s.log /\ n.currentTerm = s.currentTerm
  /\ n.votedFor = s.votedFor /\ n.commitIndex = s.commitIndex /\ n.state = "Leader"
  /\ \A q \in Server : n.matchIndex[q] = 0

LEMMA LeaderElected ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW n, Becomes(p, ns[p], n),
         ns[p].state = "Candidate", IsMajority(ns[p].votesGranted)
  PROVE  Holds([L EXCEPT ![n.currentTerm] = n.log], [ns EXCEPT ![p] = n], nt,
               el \cup {<<n.currentTerm, p>>}, inh \cup Inherits(n), com, ap)
<1>. DEFINE s == ns[p]
            v == n.currentTerm
            M == [L EXCEPT ![v] = n.log]
            ms == [ns EXCEPT ![p] = n]
            dl == el \cup {<<v, p>>}
            ih == inh \cup Inherits(n)
<1>0. /\ L \in [Term -> Seq(Entry)] /\ ns \in [Server -> Node] /\ s \in Node /\ n \in Node
      /\ v \in Term /\ v \in Nat /\ v = s.currentTerm /\ n.log = s.log /\ n.log \in Seq(Entry)
      /\ n.state = "Leader" /\ n.votedFor = p /\ s.votedFor = p /\ v >= 1 /\ n.me = p
      /\ n.commitIndex = s.commitIndex
      /\ LogOk(L, n.log) /\ \A i \in 1..Len(n.log) : n.log[i].term <= v
  BY HoldsTypes DEF Becomes, ServerOk
<1>1. /\ ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
      /\ \A q \in Server : /\ ms[q].currentTerm = ns[q].currentTerm /\ ms[q].log = ns[q].log
                           /\ ms[q].votedFor = ns[q].votedFor
                           /\ ms[q].commitIndex = ns[q].commitIndex
                           /\ ns[q].currentTerm \in Nat /\ ns[q].currentTerm \in Term
  BY <1>0, HoldsTypes
\* The voters: a quorum of which each is p or granted p its vote.
<1>2. /\ s.votesGranted \in Quorum
      /\ \A q \in s.votesGranted : q \in Server /\ (q = p \/ Grant(nt, q, p, v))
  BY <1>0, HoldsTypes, NodeTypes DEF Quorum, ServerOk
\* The term had no leader.
<1>3. \A x \in Server : <<v, x>> \notin el
  <2>. SUFFICES ASSUME NEW x \in Server, <<v, x>> \in el PROVE FALSE
    OBVIOUS
  <2>1. x # p
    BY <1>0 DEF Holds, VotesInv
  <2>2. PICK Q \in Quorum : \A q \in Q : q = x \/ Grant(nt, q, x, v)
    BY <1>0 DEF Holds, VotesInv
  <2>3. PICK q \in Server : q \in Q /\ q \in s.votesGranted
    BY <1>2, QuorumsMeet
  <2>4. Grant(nt, p, x, v) => x = p
    BY <1>0 DEF Holds, VotesInv
  <2>5. Grant(nt, x, p, v) => x = p
    BY <1>0 DEF Holds, VotesInv
  <2>6. Grant(nt, q, x, v) /\ Grant(nt, q, p, v) => x = p
    BY <1>0 DEF Holds, VotesInv
  <2>. QED  BY <1>2, <2>1, <2>2, <2>3, <2>4, <2>5, <2>6
<1>4. L[v] = <<>> /\ Len(L[v]) = 0
  BY <1>0, <1>3 DEF Holds, LeadersInv
<1>5. /\ M \in [Term -> Seq(Entry)] /\ M[v] = n.log /\ \A t \in Term : t # v => M[t] = L[t]
      /\ Extends(L, M)
  BY <1>0, <1>4 DEF Extends
<1>6. /\ dl \subseteq Term \X Server /\ el \subseteq dl /\ <<v, p>> \in dl
      /\ \A t, x : <<t, x>> \in dl <=> <<t, x>> \in el \/ (t = v /\ x = p)
  BY <1>0, HoldsTypes
<1>. HIDE DEF M, ms, dl, ih
\* Nobody acknowledged anything in term v.
<1>7. \A l, q \in Server, k \in Index : Ack(l, q, v, k) \notin nt
  BY <1>0, <1>3 DEF Holds, AcksInv
<1>8. \A q \in Server, t \in Term, k \in 1..MaxLog :
        /\ t # v => (Accepted(M, nt, dl, q, k, t) <=> Accepted(L, nt, el, q, k, t))
        /\ Accepted(M, nt, dl, q, k, v) => q = p /\ k <= Len(n.log)
        /\ ~ Accepted(L, nt, el, q, k, v)
  <2>1. \A k \in 1..MaxLog : \A j \in k..MaxLog : j \in Index
    BY Constants DEF Index
  <2>. QED  BY <1>0, <1>3, <1>5, <1>6, <1>7, <2>1 DEF Accepted
<1>9. Later(L, ns, nt, el, M, ms, nt, dl)
  BY <1>0, <1>1, <1>5, <1>6, <1>8 DEF Later
<1>10. Types(ms, nt, dl, ih, com, ap)
  <2>1. Inherits(n) \subseteq Term \X Index \X Term \X Value
    BY <1>0, NodeTypes, EntryIs, Constants DEF Inherits, Index
  <2>. QED  BY <1>1, <1>6, <2>1 DEF Holds, Types, ih
<1>11. LeadersInv(M, dl)
  <2>. SUFFICES ASSUME NEW t \in Term
                PROVE  /\ LogOk(M, M[t])
                       /\ \A i \in 1..Len(M[t]) : M[t][i].term <= t
                       /\ M[t] # <<>> => \E x \in Server : <<t, x>> \in dl
    BY DEF LeadersInv
  <2>1. CASE t = v
    BY <1>0, <1>5, <1>6, <2>1, LogOkStays
  <2>2. CASE t # v
    BY <1>0, <1>5, <1>6, <2>2, LogOkStays DEF Holds, LeadersInv
  <2>. QED  BY <2>1, <2>2
<1>12. ServersInv(M, ms, nt, dl)
  <2>1. ASSUME NEW q \in Server, q # p PROVE ServerOk(M, nt, dl, q, ns[q])
    <3>1. ServerOk(L, nt, el, q, ns[q]) /\ ns[q].log \in Seq(Entry)
      BY HoldsTypes
    <3>2. LogOk(M, ns[q].log)
      BY <1>0, <1>5, <3>1, LogOkStays DEF ServerOk
    <3>3. ns[q].state = "Leader" => ns[q].currentTerm # v
      BY <1>3, <3>1 DEF ServerOk
    <3>. QED  BY <1>1, <1>5, <1>6, <3>1, <3>2, <3>3 DEF ServerOk
  <2>2. ServerOk(M, nt, dl, p, n)
    BY <1>0, <1>5, <1>6, LogOkStays DEF ServerOk, Becomes
  <2>. QED  BY <1>1, <2>1, <2>2 DEF ServersInv
<1>13. VotesInv(ms, nt, dl)
  <2>1. ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, Grant(nt, q, c, t)
        PROVE  /\ ms[q].currentTerm >= t
               /\ ms[q].currentTerm = t => ms[q].votedFor = c
               /\ ms[c].currentTerm >= t
               /\ \A d \in Server : Grant(nt, q, d, t) => c = d
    BY <1>1, <2>1 DEF Holds, VotesInv
  <2>2. ASSUME NEW t \in Term, NEW l \in Server, <<t, l>> \in dl
        PROVE  /\ t >= 1
               /\ ms[l].currentTerm >= t
               /\ ms[l].currentTerm = t => ms[l].votedFor = l /\ ms[l].state # "Candidate"
               /\ \E Q \in Quorum : \A q \in Q : q = l \/ Grant(nt, q, l, t)
               /\ \A c \in Server : Grant(nt, l, c, t) => c = l
    <3>1. CASE <<t, l>> \in el
      BY <1>0, <1>1, <3>1 DEF Holds, VotesInv
    <3>2. CASE t = v /\ l = p
      <4>1. \A c \in Server : Grant(nt, p, c, v) => c = p
        BY <1>0 DEF Holds, VotesInv
      <4>. QED  BY <1>0, <1>1, <1>2, <3>2, <4>1
    <3>. QED  BY <1>6, <2>2, <3>1, <3>2
  <2>. QED  BY <2>1, <2>2 DEF VotesInv
<1>14. RequestsInv(ms, nt)
  <2>1. \A m \in nt : m.tag = "RequestVote" => m.candidateId \in Server
    BY HoldsTypes, MessageTypes
  <2>. QED  BY <1>0, <1>1, <2>1 DEF Holds, RequestsInv
<1>15. AppendsInv(M, nt, dl, com)
  <2>. SUFFICES ASSUME NEW m \in nt, m.tag = "AppendEntries" PROVE AppendOk(M, dl, com, m)
    BY DEF AppendsInv
  <2>1. m.term \in Term /\ m.leaderId \in Server /\ AppendOk(L, el, com, m)
    BY HoldsTypes, MessageTypes DEF Holds, AppendsInv
  <2>2. M[m.term] = L[m.term]
    BY <1>3, <1>5, <2>1 DEF AppendOk
  <2>. QED  BY <1>6, <2>1, <2>2 DEF AppendOk
<1>16. AcksInv(M, ms, nt, dl)
  BY <1>1, <1>5, <1>6, <1>7 DEF Holds, AcksInv
<1>17. KeepsInv(M, ms, nt, dl)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW t \in Term, NEW k \in 1..MaxLog,
                       Accepted(M, nt, dl, q, k, t), Has(M[t], k, t)
                PROVE  Dead(M, ms, nt, dl, k, t) \/ Has(ms[q].log, k, t)
    BY DEF KeepsInv
  <2>1. CASE t = v
    BY <1>0, <1>1, <1>5, <1>8, <2>1
  <2>2. CASE t # v
    <3>1. Dead(L, ns, nt, el, k, t) \/ Has(ns[q].log, k, t)
      BY <1>5, <1>8, <2>2 DEF Holds, KeepsInv
    <3>. QED  BY <1>1, <1>9, <3>1, DeadStays
  <2>. QED  BY <2>1, <2>2
<1>18. VotersInv(M, ms, nt, dl)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, NEW u \in Term,
                       NEW k \in 1..MaxLog, t < u, Grant(nt, q, c, u),
                       ms[c].state = "Candidate", ms[c].currentTerm = u,
                       Accepted(M, nt, dl, q, k, t), Has(M[t], k, t)
                PROVE  Dead(M, ms, nt, dl, k, t) \/ Has(ms[c].log, k, t)
    BY DEF VotersInv
  <2>1. c # p /\ ms[c] = ns[c]
    BY <1>0, <1>1
  <2>2. t # v
    <3>. SUFFICES ASSUME t = v PROVE FALSE
      OBVIOUS
    <3>1. q = p /\ ns[p].currentTerm >= u
      BY <1>8 DEF Holds, VotesInv
    <3>. QED  BY <1>0, <3>1, TermNat
  <2>3. Dead(L, ns, nt, el, k, t) \/ Has(ns[c].log, k, t)
    BY <1>5, <1>8, <2>1, <2>2 DEF Holds, VotersInv
  <2>. QED  BY <1>9, <2>1, <2>3, DeadStays
<1>19. CompleteInv(M, ms, nt, dl)
  <2>. SUFFICES ASSUME NEW u \in Term, NEW x \in Server, <<u, x>> \in dl,
                       NEW t \in Term, NEW k \in 1..MaxLog, t < u
                PROVE  \/ Dead(M, ms, nt, dl, k, t)
                       \/ k <= Len(M[t]) /\ (Has(M[t], k, t) => Has(M[u], k, t))
    BY DEF CompleteInv
  <2>1. CASE u # v
    <3>1. \/ Dead(L, ns, nt, el, k, t)
          \/ k <= Len(L[t]) /\ (Has(L[t], k, t) => Has(L[u], k, t))
      BY <1>6, <2>1 DEF Holds, CompleteInv
    <3>2. CASE t = v
      BY <1>4, <1>9, <3>1, <3>2, DeadStays
    <3>3. CASE t # v
      BY <1>5, <1>9, <2>1, <3>1, <3>3, DeadStays
    <3>. QED  BY <3>2, <3>3
  <2>2. CASE u = v
    <3>1. t # v /\ M[t] = L[t] /\ M[u] = s.log
      BY <1>0, <1>5, <2>2
    <3>2. CASE \A q \in s.votesGranted : ~ Accepted(L, nt, el, q, k, t)
      <4>1. ASSUME NEW q \in s.votesGranted PROVE ns[q].currentTerm > t
        <5>1. ns[q].currentTerm >= v
          BY <1>0, <1>2 DEF Holds, VotesInv
        <5>. QED  BY <1>1, <1>2, <2>2, <5>1, TermNat
      <4>2. Dead(L, ns, nt, el, k, t)
        BY <1>2, <3>2, <4>1 DEF Dead
      <4>. QED  BY <1>9, <4>2, DeadStays
    <3>3. ASSUME NEW q \in s.votesGranted, Accepted(L, nt, el, q, k, t)
          PROVE  \/ Dead(L, ns, nt, el, k, t)
                 \/ k <= Len(L[t]) /\ (Has(L[t], k, t) => Has(s.log, k, t))
      <4>1. k <= Len(L[t])
        <5>1. CASE <<t, q>> \in el /\ k <= Len(L[t])
          BY <5>1
        <5>2. ASSUME NEW l \in Server, NEW j \in k..MaxLog, Ack(l, q, t, j) \in nt
              PROVE  k <= Len(L[t])
          <6>1. j \in Index /\ q \in Server
            BY <1>2, Constants DEF Index
          <6>2. j <= Len(L[t])
            BY <5>2, <6>1 DEF Holds, AcksInv
          <6>. QED  BY <1>0, <6>1, <6>2, TermNat
        <5>. QED  BY <3>3, <5>1, <5>2 DEF Accepted
      <4>2. ASSUME Has(L[t], k, t) PROVE Dead(L, ns, nt, el, k, t) \/ Has(s.log, k, t)
        <5>1. CASE q = p
          BY <3>3, <4>2, <5>1 DEF Holds, KeepsInv
        <5>2. CASE Grant(nt, q, p, v)
          BY <1>0, <1>2, <2>2, <3>3, <4>2, <5>2 DEF Holds, VotersInv
        <5>. QED  BY <1>2, <5>1, <5>2
      <4>. QED  BY <4>1, <4>2
    <3>. QED  BY <1>9, <3>1, <3>2, <3>3, DeadStays
  <2>. QED  BY <2>1, <2>2
<1>20. CommitsInv(M, nt, dl, com)
  BY <1>9, CommitStays DEF Holds, CommitsInv, Types
<1>21. IndexInv(ms, com)
  BY <1>1 DEF Holds, IndexInv
<1>22. InheritedInv(M, dl, ih)
  <2>. SUFFICES ASSUME NEW u \in Term, NEW x \in Server, <<u, x>> \in dl,
                       NEW j \in 1..Len(M[u]), M[u][j].term < u
                PROVE  <<u, j, M[u][j].term, M[u][j].val>> \in ih
    BY DEF InheritedInv
  <2>1. CASE u = v
    BY <1>5, <2>1 DEF ih, Inherits
  <2>2. CASE u # v
    BY <1>5, <1>6, <2>2 DEF Holds, InheritedInv, ih
  <2>. QED  BY <2>1, <2>2
<1>. QED  BY <1>5, <1>10, <1>11, <1>12, <1>13, <1>14, <1>15, <1>16, <1>17, <1>18, <1>19, <1>20,
             <1>21, <1>22 DEF Holds, M, ms, dl, ih
=============================================================================
