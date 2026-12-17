----------------------------- MODULE VsrHistory -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The history takes what a replica now knows to be committed, and the     *)
(* invariant stays true.                                                   *)
(***************************************************************************)
EXTENDS VsrMoves

LEMMA HistoryGrows ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com), NEW p \in Replica
  PROVE  /\ Holds(L, B, ns, nt, com \o NewlyCommitted(ns[p], com))
         /\ Len(com) <= Len(com \o NewlyCommitted(ns[p], com))
         /\ ns[p].commit <= Len(com \o NewlyCommitted(ns[p], com))
         /\ Len(com) \in Nat /\ Len(com \o NewlyCommitted(ns[p], com)) \in Nat
<1>. DEFINE s == ns[p]
            h == Len(com)
            c == Min(s.commit, Len(s.log))
            g == IF c > h THEN c - h ELSE 0
            new == NewlyCommitted(s, com)
            cm == com \o new
<1>1. /\ s \in Node /\ ReplicaOk(L, B, nt, p, s) /\ s.view \in View /\ s.view \in Nat
      /\ s.log \in Log /\ s.log \in Seq(Op) /\ Len(s.log) \in Nat /\ Len(s.log) <= MaxLog
      /\ s.commit \in Nat /\ s.commit \in OpNum /\ s.lastNormal \in View
      /\ s.status \in Status
      /\ com \in Seq(Commitment) /\ h \in Nat /\ h <= MaxLog /\ MaxLog \in Nat
  BY HoldsTypes, NodeTypes, LogIs, Numbers, BSeqIs, Constants DEF Holds, Types
<1>2. s.commit <= Len(s.log) /\ c = s.commit
  <2>1. s.commit <= Len(s.log)
    BY <1>1 DEF ReplicaOk, RecoveringOk
  <2>. QED  BY <1>1, <2>1 DEF Min
<1>3. /\ g \in Nat /\ new = [t \in 1..g |-> [op |-> s.log[h + t], view |-> s.view]]
      /\ \A t \in 1..g : h + t \in 1..Len(s.log) /\ h + t <= s.commit
  BY <1>1, <1>2 DEF NewlyCommitted
<1>4. /\ new \in Seq(Commitment) /\ Len(new) = g
      /\ \A t \in 1..g : new[t] = [op |-> s.log[h + t], view |-> s.view]
  <2>1. \A t \in 1..g : [op |-> s.log[h + t], view |-> s.view] \in Commitment
    BY <1>1, <1>3 DEF Commitment
  <2>. HIDE DEF new, g
  <2>. QED  BY <1>3, <2>1
<1>5. h + g <= MaxLog /\ s.commit <= h + g
  BY <1>1, <1>2
<1>. HIDE DEF g, new, c
<1>6. /\ cm \in Seq(Commitment) /\ Len(cm) = h + g
      /\ \A t \in 1..h : cm[t] = com[t]
      /\ \A t \in 1..g : cm[h + t] = new[t]
  BY <1>1, <1>3, <1>4
<1>. HIDE DEF cm
<1>7. Types(ns, nt, cm)
  BY <1>1, <1>3, <1>5, <1>6, BSeqIs DEF Holds, Types
<1>8. CommittedInv(L, B, nt, cm)
  <2>. SUFFICES ASSUME NEW t \in 1..Len(cm)
                PROVE  \E v \in View, n \in t..MaxLog :
                         v <= cm[t].view /\ Chosen(L, B, nt, n, v) /\ L[v][t] = cm[t].op
    BY DEF CommittedInv
  <2>1. CASE t <= h
    <3>1. t \in 1..Len(com) /\ cm[t] = com[t]
      BY <1>1, <1>6, <2>1
    <3>. QED  BY <3>1 DEF Holds, CommittedInv
  <2>2. CASE t > h
    <3>1. /\ t - h \in 1..g /\ t \in Nat /\ t >= 1 /\ h + (t - h) = t
      BY <1>1, <1>3, <1>6, <2>2
    <3>2. /\ cm[t] = [op |-> s.log[t], view |-> s.view]
          /\ t \in 1..Len(s.log) /\ t <= s.commit
      <4>1. cm[h + (t - h)] = new[t - h]
        BY <1>6, <3>1
      <4>2. new[t - h] = [op |-> s.log[h + (t - h)], view |-> s.view]
        BY <1>4, <3>1
      <4>. QED  BY <1>3, <3>1, <4>1, <4>2
    <3>3. s.status # "recovering"
      BY <1>1, <3>1, <3>2 DEF ReplicaOk, RecoveringOk
    <3>4. /\ InView(L, B, s.log, s.lastNormal) /\ Below(L, B, nt, s.lastNormal + 1, s.commit)
          /\ s.lastNormal <= s.view /\ s.lastNormal \in Nat
      BY <1>1, <3>3, Numbers DEF ReplicaOk, NormalOk, ChangeOk, Status
    <3>5. s.commit # 0
      BY <1>1, <3>1, <3>2
    <3>6. PICK v \in View, n \in s.commit..MaxLog :
            /\ v < s.lastNormal + 1 /\ Chosen(L, B, nt, n, v)
            /\ \A x \in 1..n : L[s.lastNormal][x] = L[v][x]
      <4>1. s.lastNormal + 1 \in Nat /\ s.lastNormal + 1 <= s.lastNormal + 1
        BY <3>4
      <4>. QED  BY <1>1, <3>4, <3>5, <4>1, BelowIs, HoldsTypes DEF InView
    <3>7. n \in t..MaxLog /\ t \in 1..n /\ v \in Nat
      BY <1>1, <3>1, <3>2, Numbers
    <3>8. L[v][t] = s.log[t] /\ v <= s.view
      BY <1>1, <3>2, <3>4, <3>6, <3>7 DEF InView
    <3>. QED  BY <3>2, <3>6, <3>7, <3>8
  <2>. QED  BY <1>1, <1>6, <2>1, <2>2
<1>9. Holds(L, B, ns, nt, cm)
  BY <1>7, <1>8 DEF Holds
<1>. QED  BY <1>1, <1>3, <1>5, <1>6, <1>9 DEF cm, new
=============================================================================
