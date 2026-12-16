--------------------------- MODULE SynodMessages ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Each step keeps the parts of the invariant about the ledgers, the       *)
(* LastVote and Voted messages and the outcomes.                           *)
(***************************************************************************)
EXTENDS SynodStable

LEMMA LedgerStays ==
  ASSUME TypeOK, LedgerInv, NEW p \in Priest, NEW e \in Event, Take(p, e)
  PROVE  LedgerInv'
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]
  BY DEF TypeOK
<1>1. CASE e.tag \in SendTags
  BY <1>1, TakeSends DEF LedgerInv
<1>2. CASE e.tag \notin SendTags
  <2>. DEFINE n == Step(nodes[p], e).node
  <2>1. n \in Node /\ nodes' = [nodes EXCEPT ![p] = n]
    BY <1>2, TakeQuiet
  <2>2. nodes'[p] = n /\ \A q \in Priest \ {p} : nodes'[q] = nodes[q] /\ votes'[q] = votes[q]
    BY <1>0, <2>1, TakeVotes
  <2>3. n.me = p
    BY <1>0, <1>2, QuietKeeps DEF LedgerInv
  <2>4. /\ nodes[p].nextBal \in Int /\ nodes[p].prevBal \in Int
        /\ n.nextBal \in Int /\ n.nextBal >= nodes[p].nextBal
    <3>1. n.nextBal >= nodes[p].nextBal
      BY <2>2, TakeGrows DEF Grows
    <3>. QED  BY <1>0, <2>1, <3>1, Constants DEF Node, OptBallot, NoBallot, Ballot
  <2>5. /\ n.prevBal <= n.nextBal
        /\ n.prevBal # NoBallot => <<n.prevBal, n.prevDec>> \in votes'[p]
        /\ \A vt \in votes'[p] : vt[1] <= n.prevBal
    <3>1. CASE /\ votes' = votes
               /\ n.prevBal = nodes[p].prevBal /\ n.prevDec = nodes[p].prevDec
      BY <2>4, <3>1 DEF LedgerInv
    <3>2. CASE /\ e.b \in Ballot /\ e.d \in Decree
               /\ e.b = nodes[p].nextBal /\ e.b > nodes[p].prevBal
               /\ votes' = [votes EXCEPT ![p] = @ \cup {<<e.b, e.d>>}]
               /\ n.prevBal = e.b /\ n.prevDec = e.d /\ n.nextBal = nodes[p].nextBal
      <4>1. votes'[p] = votes[p] \cup {<<e.b, e.d>>}
        BY <1>0, <3>2
      <4>2. \A vt \in votes[p] : vt[1] \in Int /\ vt[1] <= nodes[p].prevBal
        BY <1>0, Constants DEF LedgerInv, Ballot
      <4>. QED  BY <2>4, <3>2, <4>1, <4>2
    <3>. QED  BY <2>2, <3>1, <3>2, TakeVotes
  <2>6. n.lastTried # NoBallot => Owner(n.lastTried) = p
    <3>1. CASE e.tag = "TryNewBallot"
      <4>1. CASE e.b > nodes[p].lastTried /\ Owner(e.b) = nodes[p].me
        BY <1>0, <3>1, <4>1 DEF Step, Quiet, Blank, Node, LedgerInv
      <4>2. CASE ~ (e.b > nodes[p].lastTried /\ Owner(e.b) = nodes[p].me)
        BY <3>1, <4>2 DEF Step, Quiet, LedgerInv
      <4>. QED  BY <4>1, <4>2
    <3>2. CASE e.tag # "TryNewBallot"
      BY <1>0, <1>2, <3>2, QuietKeeps DEF LedgerInv
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <2>2, <2>3, <2>5, <2>6 DEF LedgerInv
<1>. QED  BY <1>1, <1>2

LEMMA PromiseInvStays ==
  ASSUME TypeOK, LedgerInv, PromiseInv, NEW p \in Priest, NEW e \in Event, Take(p, e)
  PROVE  PromiseInv'
<1>1. TypeOK' /\ Grows
  BY TakeTyped, TakeGrows
<1>2. ASSUME NEW m \in net, m.tag = "LastVote"
      PROVE  Promise(m.pst, m.b, m.vbal, m.vdec)'
  <2>1. m.pst \in Priest /\ m.b \in Ballot
    BY <1>2 DEF TypeOK, Message
  <2>. QED  BY <1>1, <1>2, <2>1, PromiseStays DEF PromiseInv
<1>3. ASSUME NEW m \in Message, Sends(nodes[p], e, m), m.tag = "LastVote",
             nodes' = nodes, votes' = votes
      PROVE  Promise(m.pst, m.b, m.vbal, m.vdec)'
  <2>1. /\ nodes[p].nextBal > nodes[p].prevBal
        /\ m.b = nodes[p].nextBal /\ m.pst = p
        /\ m.vbal = nodes[p].prevBal /\ m.vdec = nodes[p].prevDec
    BY <1>3 DEF Sends, LedgerInv
  <2>2. nodes[p].nextBal \in Int /\ nodes[p].prevBal \in Int
    BY Constants DEF TypeOK, Node, OptBallot, NoBallot, Ballot
  <2>. QED  BY <1>3, <2>1, <2>2 DEF Promise, LedgerInv
<1>4. CASE e.tag \in SendTags
  BY <1>2, <1>3, <1>4, TakeSends DEF PromiseInv
<1>5. CASE e.tag \notin SendTags
  BY <1>2, <1>5, TakeQuiet DEF PromiseInv
<1>. QED  BY <1>4, <1>5

LEMMA VotedStays ==
  ASSUME SynodInv, NEW p \in Priest, NEW e \in Event, FromNet(e), Take(p, e)
  PROVE  VotedInv'
<1>. USE DEF SynodInv
<1>0. /\ nodes[p] \in Node /\ net \subseteq Message /\ net \subseteq net'
      /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]
      /\ TypeOK' /\ Grows
  BY TakeTyped, TakeGrows, TakeSends, TakeQuiet DEF TypeOK
<1>1. ASSUME NEW m \in net, m.tag = "Voted"
      PROVE  \E d \in Decree : <<m.b, d>> \in votes'[m.pst]
  <2>1. m.pst \in Priest
    BY <1>0, <1>1 DEF Message
  <2>. QED  BY <1>0, <1>1, <2>1 DEF VotedInv, Grows
<1>2. ASSUME NEW m \in Message, Sends(nodes[p], e, m), m.tag = "Voted", votes' = votes
      PROVE  \E d \in Decree : <<m.b, d>> \in votes'[m.pst]
  <2>1. nodes[p].prevBal # NoBallot /\ m.b = nodes[p].prevBal /\ m.pst = p
    BY <1>2 DEF Sends, LedgerInv
  <2>2. <<m.b, nodes[p].prevDec>> \in votes[p]
    BY <2>1 DEF LedgerInv
  <2>3. nodes[p].prevDec \in Decree
    BY <1>0, <2>2
  <2>. QED  BY <1>2, <2>1, <2>2, <2>3
<1>3. \A m \in net' : m.tag = "Voted" => \E d \in Decree : <<m.b, d>> \in votes'[m.pst]
  <2>1. CASE e.tag \in SendTags
    BY <1>1, <1>2, <2>1, TakeSends
  <2>2. CASE e.tag \notin SendTags
    BY <1>1, <2>2, TakeQuiet
  <2>. QED  BY <2>1, <2>2
<1>4. ASSUME NEW q \in Priest, NEW vt \in votes'[q]
      PROVE  \E m \in net' : m.tag = "BeginBallot" /\ m.b = vt[1] /\ m.d = vt[2]
  <2>1. CASE vt \in votes[q]
    BY <1>0, <2>1 DEF VotedInv
  <2>2. CASE vt \notin votes[q]
    <3>1. /\ e.tag = "BeginBallot"
          /\ votes' = [votes EXCEPT ![p] = @ \cup {<<e.b, e.d>>}]
      BY <1>4, <2>2, TakeVotes
    <3>2. vt = <<e.b, e.d>>
      BY <1>0, <1>4, <2>2, <3>1
    <3>3. e \in net
      BY <3>1, MessageTags
    <3>. QED  BY <1>0, <3>1, <3>2, <3>3
  <2>. QED  BY <2>1, <2>2
<1>. QED  BY <1>3, <1>4 DEF VotedInv

LEMMA OutcomeStays ==
  ASSUME SynodInv, NEW p \in Priest, NEW e \in Event, FromNet(e), Take(p, e)
  PROVE  OutcomeInv'
<1>. USE DEF SynodInv
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ V!chosen \subseteq V!chosen'
  BY TakeGrows, ChosenStays DEF TypeOK
<1>1. \A q \in Priest : nodes[q].outcome # NoDecree => nodes[q].outcome \in V!chosen
  BY DEF OutcomeInv, OutcomeChosen
<1>2. \A m \in net : m.tag = "Success" => m.d \in V!chosen
  BY DEF OutcomeInv
<1>3. CASE e.tag \in SendTags
  <2>1. nodes' = nodes
    BY <1>3, TakeSends
  <2>2. PICK m \in Message : net' = net \cup {m} /\ Sends(nodes[p], e, m)
    BY <1>3, TakeSends
  <2>3. m.tag = "Success" => m.d \in V!chosen
    BY <1>1, <2>2 DEF Sends
  <2>4. \A q \in Priest : nodes'[q].outcome # NoDecree => nodes'[q].outcome \in V!chosen'
    BY <1>0, <1>1, <2>1
  <2>5. \A x \in net' : x.tag = "Success" => x.d \in V!chosen'
    BY <1>0, <1>2, <2>2, <2>3
  <2>. QED  BY <2>4, <2>5 DEF OutcomeInv, OutcomeChosen
<1>4. CASE e.tag \notin SendTags
  <2>. DEFINE s == nodes[p]
              n == Step(s, e).node
  <2>1. n \in Node /\ nodes' = [nodes EXCEPT ![p] = n] /\ net' = net
    BY <1>4, TakeQuiet
  <2>2. nodes'[p] = n /\ \A r \in Priest \ {p} : nodes'[r] = nodes[r]
    BY <1>0, <2>1
  <2>3. n.outcome # NoDecree => n.outcome \in V!chosen
    <3>1. CASE e.tag \notin {"Succeed", "Success"}
      BY <1>0, <1>1, <1>4, <3>1, QuietKeeps
    <3>2. CASE e.tag = "Success"
      <4>1. e \in net
        BY <3>2, MessageTags
      <4>2. n = s \/ n = [s EXCEPT !.outcome = e.d]
        BY <3>2 DEF Step, Quiet
      <4>3. n = s \/ n.outcome = e.d
        BY <1>0, <4>2 DEF Node
      <4>. QED  BY <1>1, <1>2, <3>2, <4>1, <4>3
    <3>3. CASE e.tag = "Succeed"
      <4>. DEFINE G == /\ s.status = "polling" /\ s.outcome = NoDecree
                       /\ s.quorum \subseteq s.voters /\ s.decree # NoDecree
      <4>1. CASE G
        <5>1. n = [s EXCEPT !.outcome = s.decree]
          BY <3>3, <4>1 DEF Step, Quiet
        <5>2. n.outcome = s.decree /\ s.decree \in Decree /\ s.quorum \in SUBSET Priest
          BY <1>0, <4>1, <5>1 DEF Node, OptDecree
        <5>3. /\ IsMajority(s.quorum) /\ s.lastTried \in Nat
              /\ \A q \in s.quorum : <<s.lastTried, s.decree>> \in votes[q]
          BY <1>0, <4>1 DEF SlipInv, Node, OptBallot, Ballot
        <5>. QED  BY <5>2, <5>3 DEF V!chosen, V!ChosenAt, V!VotedFor, V!Ballot
      <4>2. CASE ~ G
        <5>1. n = s
          BY <3>3, <4>2 DEF Step, Quiet
        <5>. QED  BY <1>1, <5>1
      <4>. QED  BY <4>1, <4>2
    <3>. QED  BY <3>1, <3>2, <3>3
  <2>4. \A q \in Priest : nodes'[q].outcome # NoDecree => nodes'[q].outcome \in V!chosen'
    BY <1>0, <1>1, <2>2, <2>3
  <2>5. \A x \in net' : x.tag = "Success" => x.d \in V!chosen'
    BY <1>0, <1>2, <2>1
  <2>. QED  BY <2>4, <2>5 DEF OutcomeInv, OutcomeChosen
<1>. QED  BY <1>3, <1>4
=============================================================================
