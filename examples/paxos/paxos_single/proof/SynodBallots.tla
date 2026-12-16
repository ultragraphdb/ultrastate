---------------------------- MODULE SynodBallots ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Each step keeps the parts of the invariant about a priest's slip of     *)
(* paper and about the BeginBallot messages.                               *)
(***************************************************************************)
EXTENDS SynodStable

\* What a vote in the ballot a polling priest conducts was cast for.
LEMMA VoteInMyBallot ==
  ASSUME TypeOK, LedgerInv, BeginInv, VotedInv, NEW p \in Priest, nodes[p].status = "polling",
         nodes[p].lastTried # NoBallot,
         NEW q \in Priest, NEW d, <<nodes[p].lastTried, d>> \in votes[q]
  PROVE  d = nodes[p].decree
<1>1. PICK m \in net : m.tag = "BeginBallot" /\ m.b = nodes[p].lastTried /\ m.d = d
  BY DEF VotedInv
<1>2. Owner(m.b) = p
  BY <1>1 DEF LedgerInv
<1>. QED  BY <1>1, <1>2 DEF BeginInv

LEMMA SlipStays ==
  ASSUME SynodInv, NEW p \in Priest, NEW e \in Event, FromNet(e), Take(p, e)
  PROVE  SlipInv'
<1>. USE DEF SynodInv
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ TypeOK' /\ Grows
  BY TakeTyped, TakeGrows DEF TypeOK
\* The slip of a priest whose state the step leaves as it is.
<1>1. ASSUME NEW r \in Priest,
             /\ nodes'[r].status = nodes[r].status /\ nodes'[r].lastTried = nodes[r].lastTried
             /\ nodes'[r].prevVotes = nodes[r].prevVotes
             /\ nodes'[r].quorum = nodes[r].quorum /\ nodes'[r].voters = nodes[r].voters
             /\ nodes'[r].decree = nodes[r].decree
      PROVE  SlipInv!(r)'
  <2>1. nodes[r] \in Node
    BY <1>0
  <2>2. nodes[r].status # "idle" => nodes[r].lastTried \in Ballot
    BY <2>1 DEF SlipInv, Node, OptBallot
  <2>3. nodes[r].status = "polling" => nodes[r].decree \in Decree
    BY <2>1 DEF SlipInv, Node, OptDecree
  <2>4. nodes[r].status # "idle" => \A q \in Priest : nodes[r].prevVotes[q].got =>
              Promise(q, nodes[r].lastTried, nodes[r].prevVotes[q].bal,
                      nodes[r].prevVotes[q].dec)'
    BY <1>0, <1>1, <2>2, PromiseStays DEF SlipInv
  <2>5. nodes[r].status = "polling" => Safe(nodes[r].lastTried, nodes[r].decree)'
    BY <1>0, <1>1, <2>2, <2>3, SafeStays DEF SlipInv
  <2>6. nodes[r].status = "polling" =>
          \A q \in nodes[r].voters : <<nodes[r].lastTried, nodes[r].decree>> \in votes'[q]
    BY <1>0, <2>1 DEF SlipInv, Grows, Node
  <2>7. nodes[r].status = "polling" => IsMajority(nodes[r].quorum) /\ nodes[r].decree # NoDecree
    BY DEF SlipInv
  <2>. QED  BY <1>1, <2>2, <2>4, <2>5, <2>6, <2>7 DEF SlipInv, IsMajority, Ballot, NoBallot
<1>2. CASE e.tag \in SendTags
  BY <1>1, <1>2, TakeSends DEF SlipInv
<1>3. CASE e.tag \notin SendTags
  <2>. DEFINE s == nodes[p]
              n == Step(s, e).node
  <2>1. n \in Node /\ nodes' = [nodes EXCEPT ![p] = n]
    BY <1>3, TakeQuiet
  <2>2. nodes'[p] = n /\ \A r \in Priest \ {p} : nodes'[r] = nodes[r]
    BY <1>0, <2>1
  <2>3. SUFFICES SlipInv!(p)'
    BY <1>1, <2>2 DEF SlipInv
  <2>4. ASSUME n = s PROVE SlipInv!(p)'
    BY <1>1, <2>2, <2>4
  <2>5. CASE e.tag \in {"NextBallot", "BeginBallot", "Succeed", "Success"}
    BY <1>0, <1>1, <1>3, <2>2, <2>5, QuietKeeps
  <2>6. CASE e.tag = "TryNewBallot"
    <3>1. CASE e.b > s.lastTried /\ Owner(e.b) = s.me
      <4>1. n = [Blank(s) EXCEPT !.lastTried = e.b, !.status = "trying"]
        BY <2>6, <3>1 DEF Step, Quiet
      <4>2. /\ n.status = "trying" /\ n.lastTried = e.b
            /\ \A q \in Priest : ~ n.prevVotes[q].got
        BY <1>0, <4>1 DEF Blank, Node, NoVote
      <4>3. e.b \in Ballot
        BY <2>6 DEF Event, LocalEvent, Message
      <4>4. e.b # NoBallot
        BY <4>3 DEF Ballot, NoBallot
      <4>. QED  BY <2>2, <4>2, <4>4
    <3>2. CASE ~ (e.b > s.lastTried /\ Owner(e.b) = s.me)
      BY <2>4, <2>6, <3>2 DEF Step, Quiet
    <3>. QED  BY <3>1, <3>2
  <2>7. CASE e.tag = "LastVote"
    <3>1. CASE s.status = "trying" /\ e.b = s.lastTried
      <4>1. n = [s EXCEPT !.prevVotes[e.pst] = [got |-> TRUE, bal |-> e.vbal, dec |-> e.vdec]]
        BY <2>7, <3>1 DEF Step, Quiet
      <4>2. e \in net /\ e.pst \in Priest /\ e.b \in Ballot
        BY <2>7, MessageTags DEF Event, LocalEvent, Message
      <4>3. /\ n.status = "trying" /\ n.lastTried = s.lastTried
            /\ n.prevVotes[e.pst] = [got |-> TRUE, bal |-> e.vbal, dec |-> e.vdec]
            /\ \A q \in Priest \ {e.pst} : n.prevVotes[q] = s.prevVotes[q]
        BY <1>0, <3>1, <4>1, <4>2 DEF Node
      <4>0. PICK pv : pv = s.prevVotes
        OBVIOUS
      <4>4. Promise(e.pst, e.b, e.vbal, e.vdec)'
        BY <1>0, <2>7, <4>2, PromiseStays DEF PromiseInv
      <4>5. \A q \in Priest : pv[q].got => Promise(q, e.b, pv[q].bal, pv[q].dec)'
        BY <1>0, <3>1, <4>0, <4>2, PromiseStays DEF SlipInv
      <4>6. s.lastTried # NoBallot
        BY <3>1 DEF SlipInv
      <4>. QED  BY <2>2, <3>1, <4>0, <4>3, <4>4, <4>5, <4>6
    <3>2. CASE ~ (s.status = "trying" /\ e.b = s.lastTried)
      BY <2>4, <2>7, <3>2 DEF Step, Quiet
    <3>. QED  BY <3>1, <3>2
  <2>8. CASE e.tag = "StartPolling"
    <3>. DEFINE G == /\ s.status = "trying" /\ IsMajority(e.q) /\ e.q \subseteq Senders(s)
                d == IF MaxVoteDec(s) = NoDecree THEN e.d ELSE MaxVoteDec(s)
    <3>1. CASE G
      <4>1. n = [s EXCEPT !.status = "polling", !.quorum = e.q, !.voters = {}, !.decree = d]
        BY <2>8, <3>1 DEF Step, Quiet
      <4>2. /\ n.status = "polling" /\ n.quorum = e.q /\ n.voters = {} /\ n.decree = d
            /\ n.lastTried = s.lastTried /\ n.prevVotes = s.prevVotes
        BY <1>0, <4>1 DEF Node
      <4>3. e.d \in Decree
        BY <2>8 DEF Event, LocalEvent, Message
      <4>4. d \in Decree /\ d # NoDecree
        BY <1>0, <4>3, MaxVoteDecType, Constants DEF OptDecree, Decree, NoDecree
      <4>5. s.lastTried \in Ballot /\ s.lastTried # NoBallot
        BY <1>0, <3>1 DEF SlipInv, Node, OptBallot
      <4>6. Senders(s) \in SUBSET Priest
        BY DEF Senders
      <4>7. IsMajority(Senders(s))
        BY <3>1, <4>6, LargerMajority
      <4>8. Safe(s.lastTried, d)
        BY <3>1, <4>4, <4>5, <4>7, ReportsShowSafe DEF SlipInv
      <4>0. PICK pv, b, c : pv = s.prevVotes /\ b = s.lastTried /\ c = d
        OBVIOUS
      <4>9. Safe(b, c)'
        BY <1>0, <4>0, <4>4, <4>5, <4>8, SafeStays
      <4>10. \A q \in Priest : pv[q].got => Promise(q, b, pv[q].bal, pv[q].dec)'
        BY <1>0, <3>1, <4>0, <4>5, PromiseStays DEF SlipInv
      <4>. QED  BY <2>2, <3>1, <4>0, <4>2, <4>4, <4>5, <4>9, <4>10 DEF IsMajority
    <3>2. CASE ~ G
      BY <2>4, <2>8, <3>2 DEF Step, Quiet
    <3>. QED  BY <3>1, <3>2
  <2>9. CASE e.tag = "Voted"
    <3>1. CASE s.status = "polling" /\ e.b = s.lastTried
      <4>1. n = [s EXCEPT !.voters = @ \cup {e.pst}]
        BY <2>9, <3>1 DEF Step, Quiet
      <4>2. /\ n.status = "polling" /\ n.quorum = s.quorum /\ n.decree = s.decree
            /\ n.voters = s.voters \cup {e.pst}
            /\ n.lastTried = s.lastTried /\ n.prevVotes = s.prevVotes
        BY <1>0, <3>1, <4>1 DEF Node
      <4>3. e \in net /\ e.pst \in Priest
        BY <2>9, MessageTags DEF Event, LocalEvent, Message
      <4>4. s.lastTried # NoBallot /\ s.lastTried \in Ballot /\ s.decree \in Decree
        BY <1>0, <3>1 DEF SlipInv, Node, OptBallot, OptDecree
      <4>5. <<s.lastTried, s.decree>> \in votes[e.pst]
        BY <2>9, <3>1, <4>3, <4>4, VoteInMyBallot DEF VotedInv
      <4>6. \A q \in n.voters : <<s.lastTried, s.decree>> \in votes'[q]
        BY <1>0, <3>1, <4>2, <4>3, <4>5 DEF SlipInv, Grows, Node
      <4>0. PICK pv, b, c : pv = s.prevVotes /\ b = s.lastTried /\ c = s.decree
        OBVIOUS
      <4>7. Safe(b, c)'
        BY <1>0, <3>1, <4>0, <4>4, SafeStays DEF SlipInv
      <4>8. \A q \in Priest : pv[q].got => Promise(q, b, pv[q].bal, pv[q].dec)'
        BY <1>0, <3>1, <4>0, <4>4, PromiseStays DEF SlipInv
      <4>9. IsMajority(s.quorum) /\ s.decree # NoDecree
        BY <3>1 DEF SlipInv
      <4>. QED  BY <2>2, <4>0, <4>2, <4>4, <4>6, <4>7, <4>8, <4>9 DEF IsMajority
    <3>2. CASE ~ (s.status = "polling" /\ e.b = s.lastTried)
      BY <2>4, <2>9, <3>2 DEF Step, Quiet
    <3>. QED  BY <3>1, <3>2
  <2>10. CASE e.tag = "Forget"
    <3>1. n.status = "idle"
      BY <1>0, <2>10 DEF Step, Quiet, Blank, Node
    <3>. QED  BY <2>2, <3>1
  <2>. QED
    BY <1>3, <2>5, <2>6, <2>7, <2>8, <2>9, <2>10 DEF SendTags, Event, LocalEvent, Message
<1>. QED  BY <1>2, <1>3

LEMMA BeginStays ==
  ASSUME SynodInv, NEW p \in Priest, NEW e \in Event, FromNet(e), Take(p, e)
  PROVE  BeginInv'
<1>. USE DEF SynodInv
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node] /\ net \subseteq Message
      /\ TypeOK' /\ Grows
  BY TakeTyped, TakeGrows DEF TypeOK
<1>1. ASSUME NEW m \in net, m.tag = "BeginBallot"
      PROVE  Safe(m.b, m.d)' /\ m.b \in Ballot /\ Owner(m.b) \in Priest
  <2>1. m.b \in Ballot /\ m.d \in Decree
    BY <1>0, <1>1 DEF Message
  <2>2. m.b \in Nat
    BY <2>1 DEF Ballot
  <2>. QED  BY <1>0, <1>1, <2>1, <2>2, SafeStays, OwnerType DEF BeginInv
<1>2. CASE e.tag \in SendTags
  <2>1. nodes' = nodes /\ votes' = votes
    BY <1>2, TakeSends
  <2>2. PICK m \in Message : net' = net \cup {m} /\ Sends(nodes[p], e, m)
    BY <1>2, TakeSends
  <2>3. CASE m.tag # "BeginBallot"
    BY <1>1, <2>1, <2>2, <2>3 DEF BeginInv
  <2>4. CASE m.tag = "BeginBallot"
    <3>1. nodes[p].status = "polling" /\ m.b = nodes[p].lastTried /\ m.d = nodes[p].decree
      BY <2>2, <2>4 DEF Sends
    <3>2. m.b \in Ballot /\ m.d \in Decree /\ Owner(m.b) = p
      BY <2>4, <3>1 DEF Message, LedgerInv, SlipInv
    <3>3. Safe(m.b, m.d)'
      BY <1>0, <3>1, <3>2, SafeStays DEF SlipInv
    <3>4. \A x \in net : x.tag = "BeginBallot" /\ x.b = m.b => x.d = m.d
      BY <3>1, <3>2 DEF BeginInv
    <3>5. nodes[p].lastTried >= m.b
      BY <3>1, <3>2 DEF Ballot
    <3>. QED  BY <1>1, <2>1, <2>2, <2>4, <3>1, <3>2, <3>3, <3>4, <3>5 DEF BeginInv
  <2>. QED  BY <2>3, <2>4
<1>3. CASE e.tag \notin SendTags
  <2>. DEFINE s == nodes[p]
              n == Step(s, e).node
  <2>1. n \in Node /\ nodes' = [nodes EXCEPT ![p] = n] /\ net' = net
    BY <1>3, TakeQuiet
  <2>2. nodes'[p] = n /\ \A r \in Priest \ {p} : nodes'[r] = nodes[r]
    BY <1>0, <2>1
  <2>3. SUFFICES ASSUME NEW m \in net, m.tag = "BeginBallot", Owner(m.b) = p
                 PROVE  /\ n.lastTried >= m.b
                        /\ n.lastTried = m.b =>
                             n.status # "trying" /\ (n.status = "polling" => n.decree = m.d)
    BY <1>1, <2>1, <2>2 DEF BeginInv
  <2>4. /\ s.lastTried >= m.b
        /\ s.lastTried = m.b =>
             s.status # "trying" /\ (s.status = "polling" => s.decree = m.d)
    BY <2>3 DEF BeginInv
  <2>5. m.b \in Int /\ s.lastTried \in Int
    BY <1>0, <1>1, <2>3, Constants DEF Node, OptBallot, NoBallot, Ballot
  <2>6. CASE e.tag \in {"NextBallot", "BeginBallot", "Succeed", "Success"}
    BY <1>0, <1>3, <2>4, <2>6, QuietKeeps
  <2>7. CASE e.tag = "TryNewBallot"
    <3>1. CASE e.b > s.lastTried /\ Owner(e.b) = s.me
      <4>1. n = [Blank(s) EXCEPT !.lastTried = e.b, !.status = "trying"]
        BY <2>7, <3>1 DEF Step, Quiet
      <4>2. n.lastTried = e.b
        BY <1>0, <4>1 DEF Blank, Node
      <4>3. e.b \in Int
        BY <2>7, Constants DEF Event, LocalEvent, Message, Ballot
      <4>. QED  BY <2>4, <2>5, <3>1, <4>2, <4>3
    <3>2. CASE ~ (e.b > s.lastTried /\ Owner(e.b) = s.me)
      <4>1. n = s
        BY <2>7, <3>2 DEF Step, Quiet
      <4>. QED  BY <2>4, <4>1
    <3>. QED  BY <3>1, <3>2
  <2>8. CASE e.tag = "LastVote"
    <3>1. n.lastTried = s.lastTried /\ n.status = s.status /\ n.decree = s.decree
      BY <1>0, <2>8 DEF Step, Quiet, Node
    <3>. QED  BY <2>4, <3>1
  <2>9. CASE e.tag = "StartPolling"
    <3>1. n.lastTried = s.lastTried
      BY <1>0, <1>3, <2>9, QuietKeeps
    <3>2. s.status = "trying" \/ n = s
      BY <2>9 DEF Step, Quiet
    <3>. QED  BY <2>4, <3>1, <3>2
  <2>10. CASE e.tag = "Voted"
    <3>1. n.lastTried = s.lastTried /\ n.status = s.status /\ n.decree = s.decree
      BY <1>0, <2>10 DEF Step, Quiet, Node
    <3>. QED  BY <2>4, <3>1
  <2>11. CASE e.tag = "Forget"
    <3>1. n.lastTried = s.lastTried /\ n.status = "idle"
      BY <1>0, <2>11 DEF Step, Quiet, Blank, Node
    <3>. QED  BY <2>4, <3>1
  <2>. QED
    BY <1>3, <2>6, <2>7, <2>8, <2>9, <2>10, <2>11 DEF SendTags, Event, LocalEvent, Message
<1>. QED  BY <1>2, <1>3
=============================================================================
