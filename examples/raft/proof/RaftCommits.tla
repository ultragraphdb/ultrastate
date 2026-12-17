---------------------------- MODULE RaftCommits -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Three small steps keep the invariant: a follower acknowledges entries,  *)
(* entries join committed, and entries join applied.                       *)
(***************************************************************************)
EXTENDS RaftFollowers

LEMMA IndexAcked ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW l \in Server, NEW v, v = ns[p].currentTerm, <<v, l>> \in el,
         NEW last \in Index, last <= Len(ns[p].log), last <= Len(L[v]),
         \A j \in 1..last : ns[p].log[j] = L[v][j]
  PROVE  Holds(L, ns, nt \cup {Ack(l, p, v, last)}, el, inh, com, ap)
<1>. DEFINE mt == nt \cup {Ack(l, p, v, last)}
<1>0. /\ L \in [Term -> Seq(Entry)] /\ v \in Term /\ v \in Nat /\ last \in Nat
      /\ \A q \in Server : ns[q].currentTerm \in Nat /\ ns[q].currentTerm \in Term
      /\ Len(L[v]) \in Nat
  BY HoldsTypes, TermNat
<1>1. /\ Ack(l, p, v, last) \in Message
      /\ \A q, c, t : Grant(mt, q, c, t) <=> Grant(nt, q, c, t)
      /\ \A x, q, t, k : Ack(x, q, t, k) \in mt
                           <=> Ack(x, q, t, k) \in nt \/ (x = l /\ q = p /\ t = v /\ k = last)
      /\ \A m \in mt : m \in nt \/ m.tag = "AppendEntriesResponse"
  BY <1>0 DEF Ack, Grant, GrantMsg, Message
<1>2. nt \subseteq mt /\ mt \subseteq Message
  BY <1>1 DEF Holds, Types
<1>. HIDE DEF mt
<1>3. \A q, t : \A k \in 1..MaxLog :
        Accepted(L, mt, el, q, k, t)
          => Accepted(L, nt, el, q, k, t) \/ (q = p /\ t = v /\ k <= last)
  BY <1>0, <1>1, Constants DEF Accepted
<1>4. Later(L, ns, nt, el, L, ns, mt, el)
  BY <1>0, <1>2, <1>3 DEF Later, Extends
<1>5. Types(ns, mt, el, inh, com, ap)
  BY <1>2 DEF Holds, Types
<1>6. ServersInv(L, ns, mt, el)
  BY <1>1 DEF Holds, ServersInv, ServerOk
<1>7. VotesInv(ns, mt, el)
  BY <1>1 DEF Holds, VotesInv
<1>8. RequestsInv(ns, mt)
  BY <1>1 DEF Holds, RequestsInv
<1>9. AppendsInv(L, mt, el, com)
  BY <1>1 DEF Holds, AppendsInv
<1>10. AcksInv(L, ns, mt, el)
  BY <1>0, <1>1 DEF Holds, AcksInv
<1>11. KeepsInv(L, ns, mt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW t \in Term, NEW k \in 1..MaxLog,
                       Accepted(L, mt, el, q, k, t), Has(L[t], k, t)
                PROVE  Dead(L, ns, mt, el, k, t) \/ Has(ns[q].log, k, t)
    BY DEF KeepsInv
  <2>1. CASE Accepted(L, nt, el, q, k, t)
    BY <1>4, <2>1, DeadStays DEF Holds, KeepsInv
  <2>2. CASE q = p /\ t = v /\ k <= last
    <3>1. k \in 1..last /\ Len(ns[p].log) \in Nat
      BY <1>0, <2>2, HoldsTypes, Constants
    <3>. QED  BY <1>0, <2>2, <3>1 DEF Has
  <2>. QED  BY <1>3, <2>1, <2>2
<1>12. VotersInv(L, ns, mt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, NEW u \in Term,
                       NEW k \in 1..MaxLog, t < u, Grant(nt, q, c, u),
                       ns[c].state = "Candidate", ns[c].currentTerm = u,
                       Accepted(L, mt, el, q, k, t), Has(L[t], k, t)
                PROVE  Dead(L, ns, mt, el, k, t) \/ Has(ns[c].log, k, t)
    BY <1>1 DEF VotersInv
  <2>1. Accepted(L, nt, el, q, k, t)
    <3>1. ns[q].currentTerm >= u
      BY DEF Holds, VotesInv
    <3>. QED  BY <1>0, <1>3, <3>1, TermNat
  <2>. QED  BY <1>4, <2>1, DeadStays DEF Holds, VotersInv
<1>13. CompleteInv(L, ns, mt, el)
  BY <1>4, DeadStays DEF Holds, CompleteInv
<1>14. CommitsInv(L, mt, el, com)
  BY <1>4, CommitStays DEF Holds, CommitsInv, Types
<1>. QED  BY <1>5, <1>6, <1>7, <1>8, <1>9, <1>10, <1>11, <1>12, <1>13, <1>14 DEF Holds, mt

-----------------------------------------------------------------------------
(***************************************************************************)
(* What a step commits: the entries of server p's log up to one of its     *)
(* term that a majority accepted.                                          *)
(***************************************************************************)
LEMMA EntriesCommitted ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW n, n.log = ns[p].log, n.currentTerm = ns[p].currentTerm,
         NEW old, NEW out,
         \A l, q \in Server, k \in Index :
           (\/ Ack(l, q, n.currentTerm, k) \in old
            \/ \E j \in 1..Len(out) : out[j] = Ack(l, q, n.currentTerm, k))
             => Ack(l, q, n.currentTerm, k) \in nt
  PROVE  Holds(L, ns, nt, el, inh, com \cup NewlyCommitted(n, old, out), ap)
<1>. DEFINE cm == com \cup NewlyCommitted(n, old, out)
            v == n.currentTerm
<1>0. /\ L \in [Term -> Seq(Entry)] /\ v \in Term /\ v \in Nat /\ n.log \in Seq(Entry)
      /\ Len(n.log) \in Nat /\ Len(n.log) <= MaxLog /\ LogOk(L, n.log)
      /\ \A i \in 1..Len(n.log) : n.log[i] \in Entry
  BY HoldsTypes, NodeTypes DEF ServerOk
<1>1. ASSUME NEW i \in 1..Len(n.log), NEW k \in i..Len(n.log), Replicated(n, old, out, k)
      PROVE  LET c == <<i, v, n.log[i].term, n.log[i].val>>
             IN  c \in Index \X Term \X Term \X Value /\ CommitOk(L, nt, el, c)
  <2>. DEFINE c == <<i, v, n.log[i].term, n.log[i].val>>
  <2>1. /\ k \in Nat /\ k >= 1 /\ k \in 1..Len(n.log) /\ k \in i..MaxLog /\ i \in Index
        /\ i >= 1 /\ k \in 1..MaxLog
    BY <1>0, Constants DEF Index
  <2>2. /\ n.log[k].term = v
        /\ \E l \in Server : IsMajority({l} \cup Acknowledged(old, out, l, v, k))
    BY <1>1 DEF Replicated
  <2>3. PICK l \in Server : IsMajority({l} \cup Acknowledged(old, out, l, v, k))
    BY <2>2
  <2>. DEFINE A == Acknowledged(old, out, l, v, k)
  <2>4. Has(n.log, k, v)
    BY <2>1, <2>2 DEF Has
  <2>5. Has(L[v], k, v) /\ \A j \in 1..k : n.log[j] = L[v][j]
    BY <1>0, <2>1, <2>4, HasIs
  <2>6. ASSUME NEW q \in A PROVE \E j \in k..MaxLog : Ack(l, q, v, j) \in nt
    <3>1. PICK j \in k..MaxLog :
            Ack(l, q, v, j) \in old \/ \E h \in 1..Len(out) : out[h] = Ack(l, q, v, j)
      BY <2>6 DEF Acknowledged
    <3>2. j \in Index /\ q \in Server
      BY <2>1, <2>6, Constants DEF Index, Acknowledged
    <3>. QED  BY <3>1, <3>2
  <2>7. <<v, l>> \in el
    <3>1. CASE A = {}
      <4>1. IsMajority({l})
        BY <2>3, <3>1
      <4>2. PICK x \in Server : <<v, x>> \in el
        <5>1. LeadersInv(L, el) /\ Len(L[v]) > 0
          BY <1>0, <2>1, <2>5 DEF Holds, Has
        <5>. QED  BY <1>0, <5>1, LeaderLogOk
      <4>. QED  BY <4>1, <4>2, SingleServer
    <3>2. CASE A # {}
      <4>1. PICK q \in A, j \in k..MaxLog : Ack(l, q, v, j) \in nt
        BY <2>6, <3>2
      <4>2. j \in Index /\ q \in Server
        BY <2>1, Constants DEF Index, Acknowledged
      <4>. QED  BY <1>0, <4>1, <4>2 DEF Holds, AcksInv
    <3>. QED  BY <3>1, <3>2
  <2>8. {l} \cup A \in Quorum
    BY <2>3 DEF Quorum, Acknowledged
  <2>9. \A q \in {l} \cup A : Accepted(L, nt, el, q, k, v)
    BY <2>5, <2>6, <2>7 DEF Accepted, Has
  <2>10. L[v][i] = [term |-> n.log[i].term, val |-> n.log[i].val]
    <3>1. n.log[i] = L[v][i] /\ n.log[i] \in Entry
      BY <1>0, <2>1, <2>5
    <3>. QED  BY <3>1, EntryIs
  <2>11. c \in Index \X Term \X Term \X Value
    BY <1>0, <2>1, EntryIs
  <2>12. c[1] = i /\ c[2] = v /\ c[3] = n.log[i].term /\ c[4] = n.log[i].val
    OBVIOUS
  <2>. HIDE DEF c, A
  <2>13. CommitOk(L, nt, el, c)
    BY <2>1, <2>5, <2>8, <2>9, <2>10, <2>12 DEF CommitOk
  <2>. QED  BY <2>11, <2>13 DEF c
<1>2. \A c \in NewlyCommitted(n, old, out) :
        c \in Index \X Term \X Term \X Value /\ CommitOk(L, nt, el, c)
  BY <1>1 DEF NewlyCommitted
<1>. HIDE DEF cm
<1>3. com \subseteq cm /\ \A c \in cm : c \in com \/ c \in NewlyCommitted(n, old, out)
  BY DEF cm
<1>4. Types(ns, nt, el, inh, cm, ap) /\ CommitsInv(L, nt, el, cm)
  BY <1>2, <1>3 DEF Holds, Types, CommitsInv
<1>5. \A a, i, t : CommittedAt(com, a, i, t) => CommittedAt(cm, a, i, t)
  BY <1>3 DEF CommittedAt
<1>6. AppendsInv(L, nt, el, cm) /\ IndexInv(ns, cm) /\ AppliedInv(cm, ap)
  BY <1>3, <1>5 DEF Holds, AppendsInv, AppendOk, IndexInv, AppliedInv
<1>. QED  BY <1>4, <1>6 DEF Holds, cm

LEMMA EntriesApplied ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW s \in Node
  PROVE  Holds(L, ns, nt, el, inh, com, ap \cup NewlyApplied(s, ns[p]))
<1>. DEFINE n == ns[p]
<1>1. n \in Node /\ n.commitIndex \in Nat /\ s.commitIndex \in Nat /\ n.commitIndex <= MaxLog
  BY HoldsTypes, NodeTypes, TermNat
<1>2. ASSUME NEW i \in (s.commitIndex + 1)..n.commitIndex
      PROVE  /\ <<i, n.log[i].term, n.log[i].val>> \in Index \X Term \X Value
             /\ \E c \in com : c[1] = i /\ c[3] = n.log[i].term /\ c[4] = n.log[i].val
  <2>1. i \in 1..n.commitIndex /\ i \in Index
    BY <1>1, Constants DEF Index
  <2>2. CommittedAt(com, n.log, i, n.currentTerm)
    BY <2>1 DEF Holds, IndexInv
  <2>3. i \in 1..Len(n.log) /\ n.log[i] \in Entry
    BY <1>1, <2>1, <2>2, NodeTypes DEF CommittedAt
  <2>4. PICK u \in Term : <<i, u, n.log[i].term, n.log[i].val>> \in com
    BY <2>2 DEF CommittedAt
  <2>. QED  BY <2>1, <2>3, <2>4, EntryIs
<1>. QED  BY <1>2 DEF Holds, Types, AppliedInv, NewlyApplied
=============================================================================
