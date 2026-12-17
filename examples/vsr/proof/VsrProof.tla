------------------------------ MODULE VsrProof ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Viewstamped Replication is safe: the invariant holds in every state of  *)
(* VsrCluster, for any number 2f + 1 of replicas and any bounds, with a    *)
(* view-number that survives a crash; and from it follow the claims of     *)
(* VsrCluster.                                                             *)
(***************************************************************************)
EXTENDS VsrTakes

LEMMA InitHolds == Init => VsrInv
<1>. SUFFICES ASSUME Init PROVE VsrInv
  OBVIOUS
<1>. DEFINE L == [v \in View |-> <<>>]
            B == [v \in View |-> IF v = 0 THEN 0 ELSE NoView]
<1>1. nodes = [i \in Replica |-> InitNode(i)] /\ net = {} /\ committed = <<>>
  BY DEF Init
<1>2. /\ <<>> \in Log /\ 0 \in OpNum /\ 0 \in View /\ 0 \in OptNonce /\ NoView \in OptView
      /\ NoCommit \in OptCommit /\ NoAcks \in [Replica -> OpNum] /\ "normal" \in Status
  BY LogIs, Numbers, Constants DEF OptNonce, NoNonce, OptView, OptCommit, NoAcks, Status
<1>3. ASSUME NEW i \in Replica
      PROVE  /\ nodes[i] \in Node /\ nodes[i] = InitNode(i)
  BY <1>1, <1>2 DEF InitNode, Node, NoNonce
<1>4. Types(nodes, net, committed)
  <2>1. committed \in BSeq(Commitment, MaxLog)
    BY <1>1, BSeqIs, Constants
  <2>. QED  BY <1>1, <1>3, <2>1 DEF Types
<1>5. Tables(L, B)
  BY <1>2 DEF Tables, NoView
<1>6. \A v \in View : L[v] = <<>> /\ (Started(B, v) => v = 0)
  BY DEF Started
<1>7. Started(B, 0) /\ InView(L, B, <<>>, 0)
  BY <1>2 DEF Started, InView, NoView
<1>8. \A q, n, v : n \in 1..MaxLog => ~ Accepted(L, B, net, q, n, v)
  BY <1>1, <1>6, Numbers DEF Accepted, Started
<1>. HIDE DEF L, B
<1>9. StartsInv(B, nodes)
  <2>. SUFFICES ASSUME NEW v \in View, Started(B, v)
                PROVE  /\ nodes[Primary(v)].view >= v
                       /\ nodes[Primary(v)].view = v => nodes[Primary(v)].status # "viewChange"
    BY DEF StartsInv
  <2>. QED  BY <1>3, <1>6, PrimaryType DEF InitNode
<1>10. ReplicasInv(L, B, nodes, net)
  <2>. SUFFICES ASSUME NEW i \in Replica PROVE ReplicaOk(L, B, net, i, InitNode(i))
    BY <1>3 DEF ReplicasInv
  <2>1. /\ InitNode(i).me = i /\ InitNode(i).status = "normal" /\ InitNode(i).view = 0
        /\ InitNode(i).lastNormal = 0 /\ InitNode(i).log = <<>> /\ InitNode(i).commit = 0
        /\ InitNode(i).acked = NoAcks
    BY DEF InitNode
  <2>2. NormalOk(L, B, net, i, InitNode(i))
    <3>1. \A j \in Replica, n \in 1..MaxLog : ~ (n <= NoAcks[j])
      BY Numbers DEF NoAcks
    <3>. QED  BY <1>2, <1>6, <2>1, <3>1 DEF NormalOk
  <2>. QED  BY <1>7, <2>1, <2>2 DEF ReplicaOk, Below
<1>11. MessagesInv(L, B, nodes, net)
  BY <1>1 DEF MessagesInv
<1>12. KeepsInv(L, B, nodes, net)
  BY <1>8 DEF KeepsInv, Brings
<1>13. GathersInv(L, B, nodes, net)
  BY <1>3 DEF GathersInv, InitNode
<1>14. CompleteInv(L, B, nodes, net)
  BY <1>6, Numbers DEF CompleteInv
<1>15. CommittedInv(L, B, net, committed)
  BY <1>1 DEF CommittedInv
<1>16. \A i \in Replica : nodes[i].commit <= Len(committed)
  BY <1>1, <1>3 DEF InitNode
<1>17. Holds(L, B, nodes, net, committed)
  BY <1>4, <1>5, <1>9, <1>10, <1>11, <1>12, <1>13, <1>14, <1>15 DEF Holds
<1>18. L \in [View -> Log] /\ B \in [View -> OpNum \cup {NoView}]
  BY <1>5 DEF Tables
<1>. QED  BY <1>16, <1>17, <1>18 DEF VsrInv

-----------------------------------------------------------------------------
LEMMA NextHolds == VsrInv /\ [Next]_vars => VsrInv'
<1>. SUFFICES ASSUME VsrInv, [Next]_vars PROVE VsrInv'
  OBVIOUS
<1>1. CASE UNCHANGED vars
  BY <1>1 DEF VsrInv, vars
<1>2. CASE Next
  <2>1. PICK L, B : Holds(L, B, nodes, net, committed)
    BY DEF VsrInv
  <2>2. PICK p \in Replica :
               \E e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <1>2 DEF Next
  <2>3. PICK e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <2>2
  <2>. DEFINE r == Step(nodes[p], e)
  <2>4. /\ nodes' = [nodes EXCEPT ![p] = r.node] /\ net' = net \cup Range(r.out)
        /\ committed' = committed \o NewlyCommitted(r.node, committed)
    BY <2>3 DEF Take
  <2>5. Goes(nodes, net, committed, p, r)
    <3>. HIDE DEF Holds, Goes
    <3>. QED  BY <2>1, <2>3, StepGoes
  <2>. HIDE DEF r
  <2>6. PICK M \in [View -> Log], C \in [View -> OpNum \cup {NoView}] :
               Holds(M, C, nodes', net', committed)
    BY <2>4, <2>5 DEF Goes
  <2>7. nodes'[p] = r.node /\ \A q \in Replica : q # p => nodes'[q] = nodes[q]
    BY <2>1, <2>4, HoldsTypes
  <2>8. /\ Holds(M, C, nodes', net', committed')
        /\ Len(committed) <= Len(committed') /\ nodes'[p].commit <= Len(committed')
        /\ Len(committed) \in Nat /\ Len(committed') \in Nat
    <3>. HIDE DEF Holds
    <3>. QED  BY <2>4, <2>6, <2>7, HistoryGrows
  <2>9. ASSUME NEW q \in Replica PROVE nodes'[q].commit <= Len(committed')
    <3>1. nodes[q].commit <= Len(committed) /\ nodes[q].commit \in Nat
      BY <2>1, HoldsTypes, NodeTypes, Numbers DEF VsrInv
    <3>. QED  BY <2>7, <2>8, <3>1
  <2>. QED  BY <2>8, <2>9 DEF VsrInv
<1>. QED  BY <1>1, <1>2

THEOREM VsrInvariant == Spec => []VsrInv
BY InitHolds, NextHolds, PTL DEF Spec

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims.                                                             *)
(***************************************************************************)
THEOREM TypesHold == Spec => []TypeOK
<1>1. VsrInv => TypeOK
  BY DEF VsrInv, Holds, Types, TypeOK
<1>. QED  BY <1>1, VsrInvariant, PTL

\* What a replica holds as committed, some view committed.
LEMMA CommitIs ==
  ASSUME NEW L, NEW B, Holds(L, B, nodes, net, committed), NEW i \in Replica
  PROVE  /\ nodes[i].commit \in Nat /\ Len(nodes[i].log) \in Nat
         /\ nodes[i].commit <= Len(nodes[i].log)
         /\ \A n \in 1..nodes[i].commit :
              \E v \in View, m \in 1..MaxLog :
                n <= m /\ Chosen(L, B, net, m, v) /\ nodes[i].log[n] = L[v][n]
<1>. DEFINE s == nodes[i]
<1>1. /\ s \in Node /\ ReplicaOk(L, B, net, i, s) /\ Tables(L, B)
      /\ MessagesInv(L, B, nodes, net) /\ CompleteInv(L, B, nodes, net)
  BY HoldsTypes
<1>2. /\ s.commit \in Nat /\ s.commit \in OpNum /\ Len(s.log) \in Nat /\ s.lastNormal \in View
      /\ s.lastNormal \in Nat
  BY <1>1, NodeTypes, LogTypes, Numbers
<1>3. CASE s.status = "recovering"
  <2>1. s.log = <<>> /\ s.commit = 0
    BY <1>1, <1>3 DEF ReplicaOk, RecoveringOk
  <2>. QED  BY <1>2, <2>1
<1>4. CASE s.status # "recovering"
  <2>1. /\ InView(L, B, s.log, s.lastNormal) /\ s.commit <= Len(s.log)
        /\ Below(L, B, net, s.lastNormal + 1, s.commit)
    BY <1>1, <1>4 DEF ReplicaOk
  <2>2. ASSUME NEW n \in 1..s.commit
        PROVE  \E v \in View, m \in 1..MaxLog :
                 n <= m /\ Chosen(L, B, net, m, v) /\ s.log[n] = L[v][n]
    <3>1. s.commit # 0 /\ s.lastNormal + 1 \in Nat /\ s.lastNormal + 1 <= s.lastNormal + 1
      BY <1>2
    <3>2. PICK v \in View, m \in s.commit..MaxLog :
            /\ m \in 1..MaxLog /\ Chosen(L, B, net, m, v)
            /\ \A t \in 1..m : L[s.lastNormal][t] = L[v][t]
      <4>. HIDE DEF s
      <4>. QED  BY <1>1, <1>2, <2>1, <3>1, BelowIs DEF InView
    <3>3. n \in 1..m /\ n \in 1..Len(s.log) /\ n <= m
      BY <1>2, <2>1, <3>2
    <3>. QED  BY <2>1, <3>2, <3>3 DEF InView
  <2>. QED  BY <1>2, <2>1, <2>2
<1>. QED  BY <1>3, <1>4

LEMMA HistoryIs ==
  ASSUME NEW L, NEW B, Holds(L, B, nodes, net, committed), NEW n \in 1..Len(committed)
  PROVE  \E v \in View, m \in 1..MaxLog :
           /\ n <= m /\ v <= committed[n].view /\ Chosen(L, B, net, m, v)
           /\ L[v][n] = committed[n].op
<1>1. PICK v \in View, m \in n..MaxLog :
             v <= committed[n].view /\ Chosen(L, B, net, m, v) /\ L[v][n] = committed[n].op
  BY DEF Holds, CommittedInv
<1>2. m \in 1..MaxLog /\ n <= m
  BY Constants
<1>. QED  BY <1>1, <1>2

THEOREM CommitInLogHolds == Spec => []CommitInLog
<1>1. VsrInv => CommitInLog
  BY CommitIs DEF VsrInv, CommitInLog
<1>. QED  BY <1>1, VsrInvariant, PTL

THEOREM CommittedAgreeHolds == Spec => []CommittedAgree
<1>1. ASSUME VsrInv, NEW i \in Replica, NEW j \in Replica, NEW n \in 1..MaxLog,
             n <= Min(nodes[i].commit, Len(nodes[i].log)),
             n <= Min(nodes[j].commit, Len(nodes[j].log))
      PROVE  nodes[i].log[n] = nodes[j].log[n]
  <2>1. PICK L, B : Holds(L, B, nodes, net, committed)
    BY <1>1 DEF VsrInv
  <2>2. n \in 1..nodes[i].commit /\ n \in 1..nodes[j].commit /\ n \in Nat /\ n >= 1
    BY <1>1, <2>1, CommitIs, MaxMin
  <2>3. PICK v \in View, m \in 1..MaxLog :
               n <= m /\ Chosen(L, B, net, m, v) /\ nodes[i].log[n] = L[v][n]
    BY <2>1, <2>2, CommitIs
  <2>4. PICK w \in View, x \in 1..MaxLog :
               n <= x /\ Chosen(L, B, net, x, w) /\ nodes[j].log[n] = L[w][n]
    BY <2>1, <2>2, CommitIs
  <2>5. Tables(L, B) /\ MessagesInv(L, B, nodes, net) /\ CompleteInv(L, B, nodes, net)
    BY <2>1, HoldsTypes
  <2>6. L[v][n] = L[w][n]
    BY <2>2, <2>3, <2>4, <2>5, ChosenAgree
  <2>. QED  BY <2>3, <2>4, <2>6
<1>2. VsrInv => CommittedAgree
  BY <1>1 DEF CommittedAgree
<1>. QED  BY <1>2, VsrInvariant, PTL

THEOREM CommittedKeptHolds == Spec => []CommittedKept
<1>1. ASSUME VsrInv, NEW i \in Replica, NEW n \in 1..Len(committed),
             n <= Min(nodes[i].commit, Len(nodes[i].log))
      PROVE  nodes[i].log[n] = committed[n].op
  <2>1. PICK L, B : Holds(L, B, nodes, net, committed)
    BY <1>1 DEF VsrInv
  <2>2. n \in 1..nodes[i].commit /\ n \in Nat /\ n >= 1
    BY <1>1, <2>1, CommitIs, MaxMin
  <2>3. PICK v \in View, m \in 1..MaxLog :
               n <= m /\ Chosen(L, B, net, m, v) /\ nodes[i].log[n] = L[v][n]
    BY <2>1, <2>2, CommitIs
  <2>4. PICK w \in View, x \in 1..MaxLog :
               n <= x /\ Chosen(L, B, net, x, w) /\ L[w][n] = committed[n].op
    BY <2>1, HistoryIs
  <2>5. Tables(L, B) /\ MessagesInv(L, B, nodes, net) /\ CompleteInv(L, B, nodes, net)
    BY <2>1, HoldsTypes
  <2>6. L[v][n] = L[w][n]
    BY <2>2, <2>3, <2>4, <2>5, ChosenAgree
  <2>. QED  BY <2>3, <2>4, <2>6
<1>2. VsrInv => CommittedKept
  BY <1>1 DEF CommittedKept
<1>. QED  BY <1>2, VsrInvariant, PTL

THEOREM CommittedSurvivesHolds == Spec => []CommittedSurvives
<1>1. ASSUME VsrInv, NEW i \in Replica, NEW n \in 1..Len(committed),
             nodes[i].status = "normal", committed[n].view < nodes[i].view
      PROVE  n <= Len(nodes[i].log) /\ nodes[i].log[n] = committed[n].op
  <2>1. PICK L, B : Holds(L, B, nodes, net, committed)
    BY <1>1 DEF VsrInv
  <2>2. PICK v \in View, m \in 1..MaxLog :
               /\ n <= m /\ v <= committed[n].view /\ Chosen(L, B, net, m, v)
               /\ L[v][n] = committed[n].op
    BY <2>1, HistoryIs
  <2>. DEFINE u == nodes[i].view
              l == nodes[i].log
  <2>3. u \in View /\ u \in Nat /\ InView(L, B, l, u) /\ Len(l) \in Nat
    BY <1>1, <2>1, NormalIs
  <2>4. committed[n].view \in Nat /\ v \in Nat /\ n \in Nat /\ n >= 1
    <3>1. committed \in Seq(Commitment)
      BY <2>1, BSeqIs, Constants DEF Holds, Types
    <3>2. committed[n] \in Commitment
      BY <3>1
    <3>. QED  BY <3>2, Numbers DEF Commitment
  <2>5. m <= B[u] /\ \A t \in 1..m : L[u][t] = L[v][t]
    BY <1>1, <2>1, <2>2, <2>3, <2>4, ChosenStarts, HoldsTypes DEF InView
  <2>6. B[u] \in Int /\ B[u] <= Len(l)
    BY <2>1, <2>3, TableTypes, HoldsTypes DEF InView
  <2>7. n \in 1..m /\ n \in 1..Len(l)
    BY <2>2, <2>3, <2>4, <2>5, <2>6
  <2>. QED  BY <2>2, <2>3, <2>5, <2>7 DEF InView
<1>2. VsrInv => CommittedSurvives
  BY <1>1 DEF CommittedSurvives
<1>. QED  BY <1>2, VsrInvariant, PTL
=============================================================================
