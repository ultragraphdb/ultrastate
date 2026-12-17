-------------------------- MODULE ParliamentMoves ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What one step does to the cluster: legislator p takes event e, goes to  *)
(* state n and sends O; his votes grow by the one he casts.                *)
(***************************************************************************)
EXTENDS ParliamentSteps

Moves(p, e, n, O) ==
  /\ n \in Node /\ n.me = nodes[p].me /\ O \subseteq Message
  /\ Acts(nodes[p], e, n, O)
  /\ nodes' = [nodes EXCEPT ![p] = n] /\ nodes'[p] = n
  /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q] /\ votes'[q] = votes[q]
  /\ net' = net \cup O
  /\ e.tag # "BeginBallot" => votes' = votes
  /\ e.tag = "BeginBallot" =>
       /\ votes'[p][e.num] = votes[p][e.num] \cup {<<e.b, e.d>>}
       /\ \A k \in Number : k # e.num => votes'[p][k] = votes[p][k]

LEMMA TakeMoves ==
  ASSUME TypeOK, NEW p \in Legislator, NEW e \in Event, Take(p, e)
  PROVE  TypeOK' /\ \E n, O : Moves(p, e, n, O)
<1>. DEFINE s == nodes[p]
            r == Step(s, e)
            n == r.node
            O == Range(r.out)
<1>0. /\ s \in Node /\ nodes \in [Legislator -> Node] /\ net \subseteq Message
      /\ votes \in [Legislator -> [Number -> SUBSET (Ballot \X Decree)]]
  BY DEF TypeOK
<1>1. Does(s, e, r)
  <2>1. ~ Nothing(s, r)
    BY DEF Take, Nothing
  <2>. QED  BY <1>0, <2>1, StepActs
<1>2. /\ n \in Node /\ n.me = s.me /\ O \subseteq Message /\ Acts(s, e, n, O)
  BY <1>1 DEF Does
<1>3. /\ nodes' = [nodes EXCEPT ![p] = n] /\ net' = net \cup O
      /\ votes' = IF n.prevBal = s.prevBal /\ n.prevDec = s.prevDec THEN votes
                  ELSE [votes EXCEPT ![p] =
                          [k \in Number |->
                             IF \/ n.prevBal[k] # s.prevBal[k] \/ n.prevDec[k] # s.prevDec[k]
                             THEN votes[p][k] \cup {<<n.prevBal[k], n.prevDec[k]>>}
                             ELSE votes[p][k]]]
  BY DEF Take
<1>. HIDE DEF n, O, r
<1>4. nodes'[p] = n /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q] /\ votes'[q] = votes[q]
  BY <1>0, <1>3
<1>5. e.tag # "BeginBallot" => votes' = votes
  BY <1>2, <1>3 DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets,
                    SameVotes
<1>6. ASSUME e.tag = "BeginBallot"
      PROVE  /\ e.num \in Number /\ <<e.b, e.d>> \in Ballot \X Decree
             /\ votes'[p] \in [Number -> SUBSET (Ballot \X Decree)]
             /\ votes'[p][e.num] = votes[p][e.num] \cup {<<e.b, e.d>>}
             /\ \A k \in Number : k # e.num => votes'[p][k] = votes[p][k]
  <2>1. Casts(s, e, n, O)
    BY <1>2, <1>6 DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets
  <2>2. /\ e.num \in Number /\ e.b \in Ballot /\ e.d \in Decree
        /\ n.prevBal[e.num] = e.b /\ n.prevDec[e.num] = e.d /\ e.b > s.prevBal[e.num]
        /\ \A k \in Number : k # e.num =>
             n.prevBal[k] = s.prevBal[k] /\ n.prevDec[k] = s.prevDec[k]
    BY <2>1 DEF Casts
  <2>3. n.prevBal[e.num] # s.prevBal[e.num]
    BY <1>0, <2>2, NodeTypes, BallotInt
  <2>4. votes'[p] = [k \in Number |->
                       IF \/ n.prevBal[k] # s.prevBal[k] \/ n.prevDec[k] # s.prevDec[k]
                       THEN votes[p][k] \cup {<<n.prevBal[k], n.prevDec[k]>>}
                       ELSE votes[p][k]]
    BY <1>0, <1>3, <2>3
  <2>5. /\ votes'[p][e.num] = votes[p][e.num] \cup {<<e.b, e.d>>}
        /\ \A k \in Number : k # e.num => votes'[p][k] = votes[p][k]
    BY <2>2, <2>3, <2>4
  <2>6. \A k \in Number : votes'[p][k] \in SUBSET (Ballot \X Decree)
    BY <1>0, <2>2, <2>5
  <2>. QED  BY <2>2, <2>4, <2>5, <2>6
<1>7. TypeOK'
  <2>1. nodes' \in [Legislator -> Node] /\ net' \subseteq Message
    BY <1>0, <1>2, <1>3
  <2>2. votes' \in [Legislator -> [Number -> SUBSET (Ballot \X Decree)]]
    <3>1. CASE e.tag # "BeginBallot"
      BY <1>0, <1>5, <3>1
    <3>2. CASE e.tag = "BeginBallot"
      BY <1>0, <1>3, <1>6, <3>2
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <2>1, <2>2 DEF TypeOK
<1>8. Moves(p, e, n, O)
  BY <1>2, <1>3, <1>4, <1>5, <1>6 DEF Moves
<1>. QED  BY <1>7, <1>8
=============================================================================
