---------------------------- MODULE RaftLeaders -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A leader appends an entry: the small step that extends a log in the     *)
(* table of the leaders' logs. It keeps the invariant.                     *)
(***************************************************************************)
EXTENDS RaftElections

Appends(s, n, x) ==
  /\ n \in Node /\ n.me = s.me /\ n.log = Append(s.log, x) /\ n.currentTerm = s.currentTerm
  /\ n.votedFor = s.votedFor /\ n.commitIndex = s.commitIndex /\ n.state = s.state
  /\ n.matchIndex = s.matchIndex

LEMMA EntryAdded ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW n, NEW x \in Entry, Appends(ns[p], n, x),
         ns[p].state = "Leader", x.term = ns[p].currentTerm
  PROVE  Holds([L EXCEPT ![n.currentTerm] = n.log], [ns EXCEPT ![p] = n], nt, el, inh, com, ap)
<1>. DEFINE s == ns[p]
            v == n.currentTerm
            M == [L EXCEPT ![v] = n.log]
            ms == [ns EXCEPT ![p] = n]
            z == Len(s.log)
<1>0. /\ L \in [Term -> Seq(Entry)] /\ ns \in [Server -> Node] /\ s \in Node /\ n \in Node
      /\ v \in Term /\ v \in Nat /\ v = s.currentTerm /\ x.term = v
      /\ n.state = "Leader" /\ s.state = "Leader" /\ n.votedFor = p /\ v >= 1 /\ n.me = p
      /\ n.commitIndex = s.commitIndex /\ n.matchIndex = s.matchIndex
      /\ <<v, p>> \in el /\ s.log = L[v] /\ s.log \in Seq(Entry) /\ z \in Nat
  BY HoldsTypes DEF Appends, ServerOk
<1>1. /\ n.log \in Seq(Entry) /\ Len(n.log) = z + 1 /\ n.log[z + 1] = x
      /\ \A i \in 1..z : n.log[i] = s.log[i]
      /\ z + 1 <= MaxLog
  BY <1>0, NodeTypes DEF Appends
<1>2. /\ ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
      /\ \A q \in Server : /\ ms[q].currentTerm = ns[q].currentTerm
                           /\ ms[q].votedFor = ns[q].votedFor
                           /\ ms[q].state = ns[q].state
                           /\ ms[q].commitIndex = ns[q].commitIndex
                           /\ ns[q].currentTerm \in Nat /\ ns[q].currentTerm \in Term
  <2>1. ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
    BY <1>0
  <2>2. n.votedFor = s.votedFor
    BY DEF Appends
  <2>. QED  BY <1>0, <2>1, <2>2, HoldsTypes
<1>3. /\ M \in [Term -> Seq(Entry)] /\ M[v] = n.log /\ \A t \in Term : t # v => M[t] = L[t]
      /\ Extends(L, M)
  BY <1>0, <1>1 DEF Extends
<1>4. \A q \in Server : <<v, q>> \in el => q = p
  BY <1>0, OneLeader DEF Holds
<1>. HIDE DEF M, ms, z
\* Nobody but p accepted the new index.
<1>5. \A q \in Server, t \in Term, k \in 1..MaxLog :
        \/ Accepted(M, nt, el, q, k, t) <=> Accepted(L, nt, el, q, k, t)
        \/ t = v /\ q = p /\ k = z + 1
  <2>. SUFFICES ASSUME NEW q \in Server, NEW t \in Term, NEW k \in 1..MaxLog,
                       <<t, q>> \in el, t = v, k <= Len(M[t]), ~ (k <= Len(L[t]))
                PROVE  q = p /\ k = z + 1
    BY <1>0, <1>1, <1>3 DEF Accepted, Extends
  <2>. QED  BY <1>0, <1>1, <1>3, <1>4 DEF z
<1>6. \A q \in Server : ~ Accepted(L, nt, el, q, z + 1, v)
  <2>. SUFFICES ASSUME NEW q \in Server, Accepted(L, nt, el, q, z + 1, v) PROVE FALSE
    OBVIOUS
  <2>1. PICK l \in Server, j \in (z + 1)..MaxLog : Ack(l, q, v, j) \in nt
    BY <1>0 DEF Accepted, z
  <2>2. j \in Index /\ j > Len(L[v])
    BY <1>0, <2>1, Constants DEF Index, z
  <2>. QED  BY <1>0, <2>1, <2>2, TermNat DEF Holds, AcksInv
<1>7. Later(L, ns, nt, el, M, ms, nt, el)
  BY <1>0, <1>2, <1>3, <1>5 DEF Later
<1>8. Types(ms, nt, el, inh, com, ap)
  BY <1>2 DEF Holds, Types
<1>9. LeadersInv(M, el)
  <2>. SUFFICES ASSUME NEW t \in Term
                PROVE  /\ LogOk(M, M[t])
                       /\ \A i \in 1..Len(M[t]) : M[t][i].term <= t
                       /\ M[t] # <<>> => \E y \in Server : <<t, y>> \in el
    BY DEF LeadersInv
  <2>1. LogOk(L, L[t]) /\ \A i \in 1..Len(L[t]) : L[t][i].term <= t
    BY DEF Holds, LeadersInv
  <2>2. CASE t = v
    <3>1. LogOk(M, s.log)
      BY <1>0, <1>3, <2>1, <2>2, LogOkStays
    <3>2. LogOk(M, n.log)
      <4>. SUFFICES ASSUME NEW i \in 1..Len(n.log)
                    PROVE  /\ i <= Len(M[n.log[i].term])
                           /\ \A j \in 1..i : n.log[j] = M[n.log[i].term][j]
        BY DEF LogOk
      <4>1. CASE i <= z
        BY <1>0, <1>1, <3>1, <4>1 DEF LogOk, z
      <4>2. CASE i = z + 1
        BY <1>0, <1>1, <1>3, <4>2
      <4>. QED  BY <1>0, <1>1, <4>1, <4>2
    <3>3. \A i \in 1..Len(n.log) : n.log[i].term <= v
      <4>1. ASSUME NEW i \in 1..Len(n.log) PROVE n.log[i].term <= v
        <5>1. CASE i <= z
          BY <1>0, <1>1, <2>1, <2>2, <5>1 DEF z
        <5>2. CASE i = z + 1
          BY <1>0, <1>1, <5>2
        <5>. QED  BY <1>0, <1>1, <5>1, <5>2
      <4>. QED  BY <4>1
    <3>. QED  BY <1>0, <1>3, <2>2, <3>2, <3>3
  <2>3. CASE t # v
    BY <1>0, <1>3, <2>1, <2>3, LogOkStays DEF Holds, LeadersInv
  <2>. QED  BY <2>2, <2>3
<1>10. ServersInv(M, ms, nt, el)
  <2>1. ASSUME NEW q \in Server, q # p PROVE ServerOk(M, nt, el, q, ns[q])
    <3>1. ServerOk(L, nt, el, q, ns[q]) /\ ns[q].log \in Seq(Entry)
      BY HoldsTypes
    <3>2. LogOk(M, ns[q].log)
      BY <1>0, <1>3, <3>1, LogOkStays DEF ServerOk
    <3>3. ns[q].state = "Leader" => ns[q].currentTerm # v
      BY <1>4, <2>1, <3>1 DEF ServerOk
    <3>. QED  BY <1>2, <1>3, <3>1, <3>2, <3>3 DEF ServerOk
  <2>2. ServerOk(M, nt, el, p, n)
    <3>1. ServerOk(L, nt, el, p, s)
      BY HoldsTypes
    <3>2. LogOk(M, n.log) /\ \A i \in 1..Len(n.log) : n.log[i].term <= v
      BY <1>0, <1>3, <1>9 DEF LeadersInv
    <3>. QED  BY <1>0, <1>3, <3>1, <3>2 DEF ServerOk
  <2>. QED  BY <1>2, <2>1, <2>2 DEF ServersInv
<1>11. VotesInv(ms, nt, el)
  BY <1>2 DEF Holds, VotesInv
<1>12. RequestsInv(ms, nt)
  <2>1. \A m \in nt : m.tag = "RequestVote" => m.candidateId \in Server
    BY HoldsTypes, MessageTypes
  <2>. QED  BY <1>0, <1>2, <2>1 DEF Holds, RequestsInv
<1>13. AppendsInv(M, nt, el, com)
  <2>. SUFFICES ASSUME NEW m \in nt, m.tag = "AppendEntries" PROVE AppendOk(M, el, com, m)
    BY DEF AppendsInv
  <2>1. /\ m.term \in Term /\ AppendOk(L, el, com, m) /\ m.prevLogIndex \in Nat
        /\ m.leaderCommit \in Nat
    BY HoldsTypes, MessageTypes, TermNat DEF Holds, AppendsInv
  <2>2. /\ L[m.term] \in Seq(Entry) /\ M[m.term] \in Seq(Entry)
        /\ Len(L[m.term]) <= Len(M[m.term])
        /\ \A i \in 1..Len(L[m.term]) : M[m.term][i] = L[m.term][i]
    BY <1>0, <1>3, <2>1 DEF Extends
  <2>. QED  BY <2>1, <2>2 DEF AppendOk, CommittedAt, Has
<1>14. AcksInv(M, ms, nt, el)
  <2>. SUFFICES ASSUME NEW l \in Server, NEW q \in Server, NEW t \in Term, NEW k \in Index,
                       Ack(l, q, t, k) \in nt
                PROVE  <<t, l>> \in el /\ ms[q].currentTerm >= t /\ k <= Len(M[t])
    BY DEF AcksInv
  <2>1. <<t, l>> \in el /\ ns[q].currentTerm >= t /\ k <= Len(L[t])
    BY DEF Holds, AcksInv
  <2>2. Len(L[t]) <= Len(M[t]) /\ Len(L[t]) \in Nat /\ Len(M[t]) \in Nat /\ k \in Nat
    BY <1>0, <1>3, TermNat DEF Extends
  <2>. QED  BY <1>2, <2>1, <2>2
\* What held of an index other than the new one holds still.
<1>15. \A t \in Term, k \in 1..MaxLog :
         (Has(M[t], k, t) /\ ~ (t = v /\ k = z + 1)) => Has(L[t], k, t)
  BY <1>0, <1>1, <1>3 DEF Has, z
<1>16. \A q \in Server, k \in 1..MaxLog : \A t : Has(ns[q].log, k, t) => Has(ms[q].log, k, t)
  BY <1>0, <1>1, <1>2 DEF Has, z
<1>17. KeepsInv(M, ms, nt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW t \in Term, NEW k \in 1..MaxLog,
                       Accepted(M, nt, el, q, k, t), Has(M[t], k, t)
                PROVE  Dead(M, ms, nt, el, k, t) \/ Has(ms[q].log, k, t)
    BY DEF KeepsInv
  <2>1. CASE t = v /\ k = z + 1
    <3>1. q = p
      <4>1. Accepted(M, nt, el, q, z + 1, v) /\ ~ Accepted(L, nt, el, q, z + 1, v)
        BY <1>6, <2>1
      <4>. QED  BY <1>5, <2>1, <4>1
    <3>. QED  BY <1>2, <1>3, <2>1, <3>1
  <2>2. CASE ~ (t = v /\ k = z + 1)
    <3>1. Accepted(L, nt, el, q, k, t) /\ Has(L[t], k, t)
      BY <1>5, <1>15, <2>2
    <3>2. Dead(L, ns, nt, el, k, t) \/ Has(ns[q].log, k, t)
      BY <3>1 DEF Holds, KeepsInv
    <3>. QED  BY <1>7, <1>16, <3>2, DeadStays
  <2>. QED  BY <2>1, <2>2
<1>18. VotersInv(M, ms, nt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, NEW u \in Term,
                       NEW k \in 1..MaxLog, t < u, Grant(nt, q, c, u),
                       ms[c].state = "Candidate", ms[c].currentTerm = u,
                       Accepted(M, nt, el, q, k, t), Has(M[t], k, t)
                PROVE  Dead(M, ms, nt, el, k, t) \/ Has(ms[c].log, k, t)
    BY DEF VotersInv
  <2>1. ~ (t = v /\ k = z + 1)
    <3>. SUFFICES ASSUME t = v, k = z + 1 PROVE FALSE
      OBVIOUS
    <3>1. q = p /\ ns[q].currentTerm >= u
      BY <1>5, <1>6 DEF Holds, VotesInv
    <3>. QED  BY <1>0, <3>1, TermNat
  <2>2. Dead(L, ns, nt, el, k, t) \/ Has(ns[c].log, k, t)
    BY <1>2, <1>5, <1>15, <2>1 DEF Holds, VotersInv
  <2>. QED  BY <1>7, <1>16, <2>2, DeadStays
<1>19. CompleteInv(M, ms, nt, el)
  <2>. SUFFICES ASSUME NEW u \in Term, NEW y \in Server, <<u, y>> \in el,
                       NEW t \in Term, NEW k \in 1..MaxLog, t < u
                PROVE  \/ Dead(M, ms, nt, el, k, t)
                       \/ k <= Len(M[t]) /\ (Has(M[t], k, t) => Has(M[u], k, t))
    BY DEF CompleteInv
  <2>1. \/ Dead(L, ns, nt, el, k, t)
        \/ k <= Len(L[t]) /\ (Has(L[t], k, t) => Has(L[u], k, t))
    BY DEF Holds, CompleteInv
  <2>2. ASSUME k <= Len(L[t]), Has(L[t], k, t) => Has(L[u], k, t)
        PROVE  k <= Len(M[t]) /\ (Has(M[t], k, t) => Has(M[u], k, t))
    <3>1. k <= Len(M[t])
      BY <1>0, <1>3, <2>2 DEF Extends
    <3>2. ~ (t = v /\ k = z + 1)
      BY <1>0, <2>2 DEF z
    <3>. QED  BY <1>0, <1>3, <1>15, <2>2, <3>1, <3>2, HasStays
  <2>. QED  BY <1>7, <2>1, <2>2, DeadStays
<1>20. CommitsInv(M, nt, el, com)
  BY <1>7, CommitStays DEF Holds, CommitsInv, Types
<1>21. IndexInv(ms, com)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW i \in 1..ms[q].commitIndex
                PROVE  CommittedAt(com, ms[q].log, i, ms[q].currentTerm)
    BY DEF IndexInv
  <2>1. CommittedAt(com, ns[q].log, i, ns[q].currentTerm)
    BY <1>2 DEF Holds, IndexInv
  <2>2. CASE q = p
    <3>1. i \in Nat /\ i >= 1
      BY <1>0, <1>2, <2>2, NodeTypes, TermNat
    <3>. QED  BY <1>0, <1>1, <1>2, <2>1, <2>2, <3>1 DEF CommittedAt, z
  <2>. QED  BY <1>2, <2>1, <2>2
<1>22. InheritedInv(M, el, inh)
  <2>. SUFFICES ASSUME NEW u \in Term, NEW y \in Server, <<u, y>> \in el,
                       NEW j \in 1..Len(M[u]), M[u][j].term < u
                PROVE  <<u, j, M[u][j].term, M[u][j].val>> \in inh
    BY DEF InheritedInv
  <2>1. CASE u = v
    <3>1. j # z + 1
      BY <1>0, <1>1, <1>3, <2>1
    <3>2. j \in 1..Len(L[v]) /\ M[u][j] = L[v][j]
      BY <1>0, <1>1, <1>3, <2>1, <3>1 DEF z
    <3>. QED  BY <2>1, <3>2 DEF Holds, InheritedInv
  <2>2. CASE u # v
    BY <1>3, <2>2 DEF Holds, InheritedInv
  <2>. QED  BY <2>1, <2>2
<1>. QED  BY <1>3, <1>8, <1>9, <1>10, <1>11, <1>12, <1>13, <1>14, <1>17, <1>18, <1>19, <1>20,
             <1>21, <1>22 DEF Holds, M, ms
=============================================================================
