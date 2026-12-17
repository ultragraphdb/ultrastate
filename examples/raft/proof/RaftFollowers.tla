--------------------------- MODULE RaftFollowers ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A follower writes the entries of an AppendEntries: the small step that  *)
(* may remove entries from a log. It keeps the invariant, for what it      *)
(* removes was never committed.                                            *)
(***************************************************************************)
EXTENDS RaftLeaders

(***************************************************************************)
(* The log after an AppendEntries r that matches: it agrees with the       *)
(* leader's up to the last entry of r, and keeps every beginning that      *)
(* agreed with the leader's before.                                        *)
(***************************************************************************)
LEMMA MergeIs ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW el, NEW com, LeadersInv(L, el),
         NEW r \in Message, r.tag = "AppendEntries", AppendOk(L, el, com, r),
         NEW a \in Seq(Entry), LogOk(L, a), \A i \in 1..Len(a) : a[i].term <= r.term,
         Matches(a, r.prevLogIndex, r.prevLogTerm, r.entries),
         \A t \in Term : L[t] # <<>> => t >= 1,
         NEW b, b = Merge(a, r.prevLogIndex, r.entries),
         NEW last, last = r.prevLogIndex + Len(r.entries)
  PROVE  /\ b \in Seq(Entry) /\ LogOk(L, b) /\ \A i \in 1..Len(b) : b[i].term <= r.term
         /\ last \in Index /\ last <= Len(b) /\ last <= Len(L[r.term])
         /\ \A j \in 1..last : b[j] = L[r.term][j]
         /\ \A k \in 1..Len(a) :
              (k <= Len(L[r.term]) /\ \A j \in 1..k : a[j] = L[r.term][j])
                => k <= Len(b) /\ \A j \in 1..k : b[j] = a[j]
<1>. DEFINE t == r.term
            prev == r.prevLogIndex
            T == L[t]
<1>1. /\ t \in Term /\ t \in Nat /\ prev \in Nat /\ r.prevLogTerm \in Term
      /\ r.entries \in Seq(Entry) /\ Len(r.entries) \in 0..1
  BY MessageTypes, TermNat
<1>2. /\ T \in Seq(Entry) /\ LogOk(L, T) /\ Len(T) \in Nat
      /\ \A i \in 1..Len(T) : T[i].term <= t /\ T[i] \in Entry
  BY <1>1, LeaderLogOk
<1>. HIDE DEF T, prev, t
<1>3. /\ prev <= Len(a) /\ prev <= Len(T) /\ \A j \in 1..prev : a[j] = T[j]
  <2>1. CASE prev = 0
    BY <1>1, <1>2, <2>1
  <2>2. CASE prev # 0
    <3>1. prev \in 1..Len(a) /\ a[prev].term = r.prevLogTerm
      BY <1>1, <2>2 DEF Matches, prev
    <3>2. a[prev].term \in Term /\ prev <= Len(L[a[prev].term])
      BY <3>1, EntryIs DEF LogOk
    <3>3. r.prevLogTerm # 0
      BY <1>1, <2>2, <3>1, <3>2
    <3>4. Has(T, prev, r.prevLogTerm)
      BY <2>2, <3>3 DEF AppendOk, T, prev, t
    <3>. QED  BY <1>1, <1>2, <3>1, <3>4, LogsAgree DEF Has
  <2>. QED  BY <2>1, <2>2
<1>4. CASE r.entries = <<>>
  <2>1. b = a /\ last = prev /\ Len(r.entries) = 0
    BY <1>1, <1>4 DEF Merge, prev
  <2>2. last \in Index
    BY <1>1, <2>1, MessageTypes DEF prev
  <2>. QED  BY <1>1, <1>2, <1>3, <2>1, <2>2 DEF T, t
<1>5. CASE r.entries # <<>>
  <2>. DEFINE e == r.entries[1]
              c == Append([j \in 1..prev |-> a[j]], e)
  <2>1. /\ Len(r.entries) = 1 /\ last = prev + 1 /\ e \in Entry
        /\ prev + 1 <= Len(T) /\ e = T[prev + 1] /\ last \in Index
    BY <1>1, <1>5 DEF AppendOk, Matches, Index, T, prev, t
  <2>2. CASE prev < Len(a) /\ a[prev + 1].term = e.term
    <3>1. b = a
      BY <1>5, <2>2 DEF Merge, prev
    <3>2. \A j \in 1..(prev + 1) : a[j] = T[j]
      BY <1>1, <1>2, <2>1, <2>2, LogsAgree
    <3>. QED  BY <1>1, <1>2, <2>1, <2>2, <3>1, <3>2 DEF T, t
  <2>3. CASE ~ (prev < Len(a) /\ a[prev + 1].term = e.term)
    <3>1. b = c
      BY <1>5, <2>3 DEF Merge, prev
    <3>2. /\ [j \in 1..prev |-> a[j]] \in Seq(Entry) /\ Len([j \in 1..prev |-> a[j]]) = prev
      BY <1>1, <1>3
    <3>3. /\ c \in Seq(Entry) /\ Len(c) = prev + 1 /\ \A j \in 1..prev : c[j] = a[j]
          /\ c[prev + 1] = e
      BY <1>1, <2>1, <3>2
    <3>. HIDE DEF c, e
    <3>4. \A j \in 1..(prev + 1) : c[j] = T[j]
      BY <1>1, <1>3, <2>1, <3>3
    <3>5. LogOk(L, c)
      <4>. SUFFICES ASSUME NEW i \in 1..(prev + 1)
                    PROVE  i <= Len(L[c[i].term]) /\ \A j \in 1..i : c[j] = L[c[i].term][j]
        BY <3>3 DEF LogOk
      <4>1. i \in 1..Len(T) /\ c[i] = T[i]
        BY <1>1, <1>2, <2>1, <3>4
      <4>. QED  BY <1>1, <1>2, <3>4, <4>1 DEF LogOk
    <3>6. \A i \in 1..Len(c) : c[i].term <= t
      BY <1>1, <1>2, <2>1, <3>3, <3>4
    <3>7. ASSUME NEW k \in 1..Len(a), k <= Len(T), \A j \in 1..k : a[j] = T[j]
          PROVE  k <= prev
      <4>. SUFFICES ASSUME k > prev PROVE FALSE
        BY <1>1
      <4>1. prev + 1 \in 1..k
        BY <1>1
      <4>. QED  BY <1>1, <2>1, <2>3, <3>7, <4>1
    <3>8. ASSUME NEW k \in 1..Len(a), k <= Len(T), \A j \in 1..k : a[j] = T[j]
          PROVE  k <= Len(c) /\ \A j \in 1..k : c[j] = a[j]
      <4>1. k <= prev
        BY <3>7, <3>8
      <4>. QED  BY <1>1, <3>3, <4>1
    <3>. QED  BY <1>1, <2>1, <3>1, <3>3, <3>4, <3>5, <3>6, <3>8 DEF T, t
  <2>. QED  BY <2>2, <2>3
<1>. QED  BY <1>4, <1>5

-----------------------------------------------------------------------------
\* What is committed up to term t is in the log of t's leader.
LEMMA CommittedIsLed ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW c \in com, NEW t \in Term, c[2] <= t, NEW x \in Server, <<t, x>> \in el
  PROVE  /\ c[1] \in Nat /\ c[1] >= 1 /\ c[1] <= Len(L[t])
         /\ L[t][c[1]] = [term |-> c[3], val |-> c[4]]
<1>1. c \in Index \X Term \X Term \X Value /\ L \in [Term -> Seq(Entry)]
  BY DEF Holds, Types
<1>2. /\ c[1] \in Nat /\ c[1] >= 1 /\ c[2] \in Term /\ c[2] \in Nat /\ t \in Nat
      /\ CommitOk(L, nt, el, c)
  BY <1>1, TermNat DEF Holds, CommitsInv, CommitOk
<1>3. PICK k \in c[1]..MaxLog :
        /\ Has(L[c[2]], k, c[2])
        /\ L[c[2]][c[1]] = [term |-> c[3], val |-> c[4]]
        /\ \E Q \in Quorum : \A q \in Q : Accepted(L, nt, el, q, k, c[2])
  BY <1>2 DEF CommitOk
<1>4. k \in 1..MaxLog /\ k \in Nat
  BY <1>2, Constants
<1>5. Has(L[t], k, c[2])
  <2>1. CASE c[2] = t
    BY <1>3, <2>1
  <2>2. CASE c[2] < t
    <3>1. ~ Dead(L, ns, nt, el, k, c[2])
      BY <1>3, AcceptedNotDead
    <3>. QED  BY <1>2, <1>3, <1>4, <2>2, <3>1 DEF Holds, CompleteInv
  <2>. QED  BY <1>2, <2>1, <2>2
<1>6. LeadersInv(L, el)
  BY DEF Holds
<1>7. \A j \in 1..k : L[t][j] = L[c[2]][j]
  BY <1>1, <1>4, <1>5, <1>6, LeaderLogOk, HasIs
<1>. QED  BY <1>1, <1>2, <1>3, <1>4, <1>5, <1>7 DEF Has

-----------------------------------------------------------------------------
Writes(s, r, n) ==
  /\ n \in Node /\ n.me = s.me /\ n.log = Merge(s.log, r.prevLogIndex, r.entries)
  /\ n.currentTerm = s.currentTerm /\ n.votedFor = s.votedFor
  /\ n.commitIndex = s.commitIndex /\ n.state = "Follower"

LEMMA EntriesWritten ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW r \in nt, r.tag = "AppendEntries", r.term = ns[p].currentTerm,
         NEW n, Writes(ns[p], r, n), ns[p].state = "Follower",
         Matches(ns[p].log, r.prevLogIndex, r.prevLogTerm, r.entries),
         NEW last, last = r.prevLogIndex + Len(r.entries)
  PROVE  /\ Holds(L, [ns EXCEPT ![p] = n], nt, el, inh, com, ap)
         /\ last \in Index /\ last <= Len(n.log) /\ last <= Len(L[r.term])
         /\ \A j \in 1..last : n.log[j] = L[r.term][j]
<1>. DEFINE s == ns[p]
            v == r.term
            ms == [ns EXCEPT ![p] = n]
<1>0. /\ L \in [Term -> Seq(Entry)] /\ ns \in [Server -> Node] /\ s \in Node /\ n \in Node
      /\ r \in Message /\ v \in Term /\ v \in Nat /\ s.currentTerm = v /\ n.currentTerm = v
      /\ s.log \in Seq(Entry) /\ Len(s.log) \in Nat /\ LogOk(L, s.log)
      /\ \A i \in 1..Len(s.log) : s.log[i].term <= v
      /\ AppendOk(L, el, com, r) /\ LeadersInv(L, el)
      /\ ns[p].me = p /\ n.me = p /\ n.state = "Follower" /\ n.commitIndex = s.commitIndex
      /\ n.votedFor = s.votedFor
  BY HoldsTypes, MessageTypes, TermNat DEF Writes, ServerOk, Holds, AppendsInv
<1>1. PICK x \in Server : <<v, x>> \in el
  BY <1>0, MessageTypes DEF AppendOk
<1>2. \A t \in Term : L[t] # <<>> => t >= 1
  BY DEF Holds, LeadersInv, VotesInv
<1>3. /\ n.log \in Seq(Entry) /\ LogOk(L, n.log) /\ \A i \in 1..Len(n.log) : n.log[i].term <= v
      /\ last \in Index /\ last <= Len(n.log) /\ last <= Len(L[v])
      /\ \A j \in 1..last : n.log[j] = L[v][j]
      /\ \A k \in 1..Len(s.log) :
           (k <= Len(L[v]) /\ \A j \in 1..k : s.log[j] = L[v][j])
             => k <= Len(n.log) /\ \A j \in 1..k : n.log[j] = s.log[j]
  <2>1. n.log = Merge(s.log, r.prevLogIndex, r.entries)
    BY DEF Writes
  <2>. QED  BY <1>0, <1>2, <2>1, MergeIs
<1>4. /\ ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
      /\ \A q \in Server : /\ ms[q].currentTerm = ns[q].currentTerm
                           /\ ms[q].votedFor = ns[q].votedFor
                           /\ ms[q].state = ns[q].state
                           /\ ms[q].commitIndex = ns[q].commitIndex
                           /\ ns[q].currentTerm \in Nat /\ ns[q].currentTerm \in Term
  BY <1>0, HoldsTypes
<1>. HIDE DEF ms
<1>5. Later(L, ns, nt, el, L, ms, nt, el)
  BY <1>0, <1>4, SameLater
<1>6. Types(ms, nt, el, inh, com, ap)
  BY <1>4 DEF Holds, Types
<1>7. ServersInv(L, ms, nt, el)
  <2>1. ServerOk(L, nt, el, p, n)
    BY <1>0, <1>3 DEF ServerOk
  <2>. QED  BY <1>4, <2>1 DEF Holds, ServersInv
<1>8. VotesInv(ms, nt, el)
  BY <1>4 DEF Holds, VotesInv
<1>9. RequestsInv(ms, nt)
  <2>1. \A m \in nt : m.tag = "RequestVote" => m.candidateId \in Server
    BY HoldsTypes, MessageTypes
  <2>. QED  BY <1>0, <1>4, <2>1 DEF Holds, RequestsInv
<1>10. AcksInv(L, ms, nt, el)
  BY <1>4 DEF Holds, AcksInv
<1>11. KeepsInv(L, ms, nt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW t \in Term, NEW k \in 1..MaxLog,
                       Accepted(L, nt, el, q, k, t), Has(L[t], k, t)
                PROVE  Dead(L, ms, nt, el, k, t) \/ Has(ms[q].log, k, t)
    BY DEF KeepsInv
  <2>1. Dead(L, ns, nt, el, k, t) \/ Has(ns[q].log, k, t)
    BY DEF Holds, KeepsInv
  <2>2. CASE q # p
    BY <1>4, <1>5, <2>1, <2>2, DeadStays
  <2>3. CASE q = p /\ Has(s.log, k, t)
    <3>1. t \in Nat /\ k \in Nat /\ k >= 1 /\ k \in 1..Len(s.log) /\ t <= v
      BY <1>0, <2>3, TermNat, Constants DEF Has
    <3>2. Dead(L, ns, nt, el, k, t) \/ Has(L[v], k, t)
      <4>1. CASE t = v
        BY <4>1
      <4>2. CASE t < v
        BY <1>0, <1>1, <4>2 DEF Holds, CompleteInv
      <4>. QED  BY <1>0, <3>1, <4>1, <4>2
    <3>3. ASSUME Has(L[v], k, t) PROVE Has(n.log, k, t)
      <4>1. \A j \in 1..k : s.log[j] = L[v][j]
        BY <1>0, <2>3, <3>1, <3>3, LeaderLogOk, LogsAgree DEF Has
      <4>2. k <= Len(n.log) /\ \A j \in 1..k : n.log[j] = s.log[j]
        BY <1>3, <3>1, <3>3, <4>1 DEF Has
      <4>. QED  BY <2>3, <3>1, <4>2 DEF Has
    <3>. QED  BY <1>4, <1>5, <2>3, <3>2, <3>3, DeadStays
  <2>. QED  BY <1>5, <2>1, <2>2, <2>3, DeadStays
<1>12. VotersInv(L, ms, nt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, NEW u \in Term,
                       NEW k \in 1..MaxLog, t < u, Grant(nt, q, c, u),
                       ms[c].state = "Candidate", ms[c].currentTerm = u,
                       Accepted(L, nt, el, q, k, t), Has(L[t], k, t)
                PROVE  Dead(L, ms, nt, el, k, t) \/ Has(ms[c].log, k, t)
    BY DEF VotersInv
  <2>1. ms[c] = ns[c]
    BY <1>0, <1>4
  <2>2. Dead(L, ns, nt, el, k, t) \/ Has(ns[c].log, k, t)
    BY <2>1 DEF Holds, VotersInv
  <2>. QED  BY <1>5, <2>1, <2>2, DeadStays
<1>13. CompleteInv(L, ms, nt, el)
  BY <1>5, DeadStays DEF Holds, CompleteInv
<1>14. IndexInv(ms, com)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW i \in 1..ms[q].commitIndex
                PROVE  CommittedAt(com, ms[q].log, i, ms[q].currentTerm)
    BY DEF IndexInv
  <2>1. CommittedAt(com, ns[q].log, i, ns[q].currentTerm)
    BY <1>4 DEF Holds, IndexInv
  <2>2. CASE q = p
    <3>1. i \in Nat /\ i >= 1 /\ i <= Len(s.log) /\ i \in 1..Len(s.log)
      BY <1>0, <1>4, <2>1, <2>2, NodeTypes, TermNat DEF CommittedAt
    <3>2. PICK u \in Term : u <= v /\ <<i, u, s.log[i].term, s.log[i].val>> \in com
      BY <1>0, <2>1, <2>2 DEF CommittedAt
    <3>3. i <= Len(L[v]) /\ L[v][i] = [term |-> s.log[i].term, val |-> s.log[i].val]
      BY <1>0, <1>1, <3>2, CommittedIsLed
    <3>4. s.log[i].term = L[v][i].term
      BY <3>3
    <3>5. \A j \in 1..i : s.log[j] = L[v][j]
      BY <1>0, <3>1, <3>3, <3>4, LeaderLogOk, LogsAgree
    <3>6. i <= Len(n.log) /\ n.log[i] = s.log[i]
      BY <1>3, <3>1, <3>3, <3>5
    <3>. QED  BY <1>0, <1>4, <2>2, <3>2, <3>6 DEF CommittedAt
  <2>. QED  BY <1>4, <2>1, <2>2
<1>. QED  BY <1>3, <1>6, <1>7, <1>8, <1>9, <1>10, <1>11, <1>12, <1>13, <1>14 DEF Holds, ms
=============================================================================
