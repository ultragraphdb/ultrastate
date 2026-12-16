----------------------------- MODULE SynodSteps -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What one step of the cluster does to the nodes, the network and the     *)
(* votes, and that it keeps them typed.                                    *)
(***************************************************************************)
EXTENDS SynodMajorities

-----------------------------------------------------------------------------
(***************************************************************************)
(* What a step does: it sends one message and changes nothing else, or it  *)
(* changes the priest's state and sends nothing.                           *)
(***************************************************************************)
SendTags == {"SendNextBallot", "SendLastVote", "SendBeginBallot", "SendVoted", "SendSuccess"}

\* The message a sending event puts in the network, and when.
Sends(s, e, m) ==
  \/ /\ e.tag = "SendNextBallot"
     /\ m.tag = "NextBallot"
  \/ /\ e.tag = "SendLastVote" /\ s.nextBal > s.prevBal
     /\ m.tag = "LastVote" /\ m.b = s.nextBal /\ m.pst = s.me
     /\ m.vbal = s.prevBal /\ m.vdec = s.prevDec
  \/ /\ e.tag = "SendBeginBallot" /\ s.status = "polling"
     /\ m.tag = "BeginBallot" /\ m.b = s.lastTried /\ m.d = s.decree
  \/ /\ e.tag = "SendVoted" /\ s.prevBal # NoBallot
     /\ m.tag = "Voted" /\ m.b = s.prevBal /\ m.pst = s.me
  \/ /\ e.tag = "SendSuccess" /\ s.outcome # NoDecree
     /\ m.tag = "Success" /\ m.d = s.outcome

LEMMA SendStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag \in SendTags
  PROVE  \/ Step(s, e) = Quiet(s)
         \/ \E m \in Message : Step(s, e) = Send(s, m) /\ Sends(s, e, m)
<1>. USE DEF OptBallot, OptDecree, NoBallot, NoDecree
<1>1. CASE e.tag = "SendNextBallot"
  <2>. DEFINE m == [tag |-> "NextBallot", to |-> e.to, b |-> s.lastTried]
  <2>1. e.to \in Priest
    BY <1>1 DEF Event, LocalEvent, Message
  <2>2. CASE s.status = "trying" /\ s.lastTried # NoBallot
    <3>1. Step(s, e) = Send(s, m)
      BY <1>1, <2>2 DEF Step
    <3>2. m \in Message
      BY <2>1, <2>2 DEF Message, Node
    <3>. QED  BY <1>1, <3>1, <3>2 DEF Sends
  <2>3. CASE ~ (s.status = "trying" /\ s.lastTried # NoBallot)
    BY <1>1, <2>3 DEF Step
  <2>. QED  BY <2>2, <2>3
<1>2. CASE e.tag = "SendLastVote"
  <2>. DEFINE m == [tag |-> "LastVote", to |-> Owner(s.nextBal), b |-> s.nextBal,
                    pst |-> s.me, vbal |-> s.prevBal, vdec |-> s.prevDec]
  <2>2. CASE s.nextBal > s.prevBal
    <3>1. Step(s, e) = Send(s, m)
      BY <1>2, <2>2 DEF Step
    <3>2. s.nextBal \in Ballot /\ Owner(s.nextBal) \in Priest
      BY <2>2, OwnerType, Constants DEF Node, Ballot
    <3>3. m \in Message
      BY <3>2 DEF Message, Node
    <3>. QED  BY <1>2, <2>2, <3>1, <3>3 DEF Sends
  <2>3. CASE ~ (s.nextBal > s.prevBal)
    BY <1>2, <2>3 DEF Step
  <2>. QED  BY <2>2, <2>3
<1>3. CASE e.tag = "SendBeginBallot"
  <2>. DEFINE m == [tag |-> "BeginBallot", to |-> e.to, b |-> s.lastTried, d |-> s.decree]
              G == /\ s.status = "polling" /\ e.to \in s.quorum
                   /\ s.lastTried # NoBallot /\ s.decree # NoDecree
  <2>1. e.to \in Priest
    BY <1>3 DEF Event, LocalEvent, Message
  <2>2. CASE G
    <3>1. Step(s, e) = Send(s, m)
      BY <1>3, <2>2 DEF Step
    <3>2. m \in Message
      BY <2>1, <2>2 DEF Message, Node
    <3>. QED  BY <1>3, <2>2, <3>1, <3>2 DEF Sends
  <2>3. CASE ~ G
    BY <1>3, <2>3 DEF Step
  <2>. QED  BY <2>2, <2>3
<1>4. CASE e.tag = "SendVoted"
  <2>. DEFINE m == [tag |-> "Voted", to |-> Owner(s.prevBal), b |-> s.prevBal, pst |-> s.me]
  <2>2. CASE s.prevBal # NoBallot
    <3>1. Step(s, e) = Send(s, m)
      BY <1>4, <2>2 DEF Step
    <3>2. s.prevBal \in Ballot /\ Owner(s.prevBal) \in Priest
      BY <2>2, OwnerType, Constants DEF Node, Ballot
    <3>3. m \in Message
      BY <3>2 DEF Message, Node
    <3>. QED  BY <1>4, <2>2, <3>1, <3>3 DEF Sends
  <2>3. CASE s.prevBal = NoBallot
    BY <1>4, <2>3 DEF Step
  <2>. QED  BY <2>2, <2>3
<1>5. CASE e.tag = "SendSuccess"
  <2>. DEFINE m == [tag |-> "Success", to |-> e.to, d |-> s.outcome]
  <2>1. e.to \in Priest
    BY <1>5 DEF Event, LocalEvent, Message
  <2>2. CASE s.outcome # NoDecree
    <3>1. Step(s, e) = Send(s, m)
      BY <1>5, <2>2 DEF Step
    <3>2. m \in Message
      BY <2>1, <2>2 DEF Message, Node
    <3>. QED  BY <1>5, <2>2, <3>1, <3>2 DEF Sends
  <2>3. CASE s.outcome = NoDecree
    BY <1>5, <2>3 DEF Step
  <2>. QED  BY <2>2, <2>3
<1>. QED  BY <1>1, <1>2, <1>3, <1>4, <1>5 DEF SendTags

LEMMA BlankTyped ==
  ASSUME NEW s \in Node
  PROVE  Blank(s) \in Node
BY DEF Node, Blank, VoteSlot, OptDecree, Status

LEMMA QuietStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag \notin SendTags
  PROVE  Step(s, e).node \in Node /\ Step(s, e).out = <<>>
<1>. USE DEF Node, Quiet, OptBallot, OptDecree, Status
<1>1. CASE e.tag = "TryNewBallot"
  <2>1. e.b \in Ballot
    BY <1>1 DEF Event, LocalEvent, Message
  <2>2. ASSUME NEW t \in Node
        PROVE  [t EXCEPT !.lastTried = e.b, !.status = "trying"] \in Node
    BY <2>1
  <2>. HIDE DEF Node
  <2>3. [Blank(s) EXCEPT !.lastTried = e.b, !.status = "trying"] \in Node
    BY <2>2, BlankTyped
  <2>. QED  BY <1>1, <2>3 DEF Step
<1>2. CASE e.tag = "NextBallot"
  BY <1>2 DEF Step, Event, LocalEvent, Message
<1>3. CASE e.tag = "LastVote"
  <2>1. e.pst \in Priest /\ [got |-> TRUE, bal |-> e.vbal, dec |-> e.vdec] \in VoteSlot
    BY <1>3 DEF Event, LocalEvent, Message, VoteSlot
  <2>2. ASSUME NEW slot \in VoteSlot, NEW q \in Priest
        PROVE  [s EXCEPT !.prevVotes[q] = slot] \in Node
    OBVIOUS
  <2>. QED  BY <1>3, <2>1, <2>2 DEF Step
<1>4. CASE e.tag = "StartPolling"
  BY <1>4, MaxVoteDecType DEF Step, Event, LocalEvent, Message
<1>5. CASE e.tag = "BeginBallot"
  BY <1>5 DEF Step, Event, LocalEvent, Message
<1>6. CASE e.tag = "Voted"
  BY <1>6 DEF Step, Event, LocalEvent, Message
<1>7. CASE e.tag = "Succeed"
  BY <1>7 DEF Step
<1>8. CASE e.tag = "Success"
  BY <1>8 DEF Step, Event, LocalEvent, Message
<1>9. CASE e.tag = "Forget"
  BY <1>9, BlankTyped DEF Step
<1>. QED
  BY <1>1, <1>2, <1>3, <1>4, <1>5, <1>6, <1>7, <1>8, <1>9
     DEF Event, LocalEvent, Message, SendTags

(***************************************************************************)
(* The same of the cluster's step.                                         *)
(***************************************************************************)
LEMMA TakeSends ==
  ASSUME TypeOK, NEW p \in Priest, NEW e \in Event, e.tag \in SendTags, Take(p, e)
  PROVE  /\ nodes' = nodes /\ votes' = votes
         /\ \E m \in Message : net' = net \cup {m} /\ Sends(nodes[p], e, m)
<1>1. nodes[p] \in Node
  BY DEF TypeOK
<1>2. Range(<<>>) = {} /\ \A m \in Message : Range(<<m>>) = {m}
  BY DEF Range
<1>3. Step(nodes[p], e) # Quiet(nodes[p])
  BY <1>2 DEF Take, Quiet
<1>4. PICK m \in Message : Step(nodes[p], e) = Send(nodes[p], m) /\ Sends(nodes[p], e, m)
  BY <1>1, <1>3, SendStep
<1>5. Step(nodes[p], e).node = nodes[p] /\ Step(nodes[p], e).out = <<m>>
  BY <1>4 DEF Send
<1>. QED  BY <1>2, <1>4, <1>5 DEF Take, TypeOK

LEMMA TakeQuiet ==
  ASSUME TypeOK, NEW p \in Priest, NEW e \in Event, e.tag \notin SendTags, Take(p, e)
  PROVE  /\ Step(nodes[p], e).node \in Node
         /\ nodes' = [nodes EXCEPT ![p] = Step(nodes[p], e).node]
         /\ net' = net
         /\ votes' = IF Step(nodes[p], e).node.prevBal # nodes[p].prevBal
                     THEN [votes EXCEPT ![p] = @ \cup {<<Step(nodes[p], e).node.prevBal,
                                                         Step(nodes[p], e).node.prevDec>>}]
                     ELSE votes
<1>1. nodes[p] \in Node
  BY DEF TypeOK
<1>2. Step(nodes[p], e).node \in Node /\ Step(nodes[p], e).out = <<>>
  BY <1>1, QuietStep
<1>3. Range(<<>>) = {}
  BY DEF Range
<1>. QED  BY <1>2, <1>3 DEF Take

(***************************************************************************)
(* What a step that sends nothing leaves of the priest's state.            *)
(***************************************************************************)
LEMMA QuietKeeps ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag \notin SendTags
  PROVE  LET n == Step(s, e).node
         IN  /\ n.me = s.me
             /\ e.tag # "NextBallot" => n.nextBal = s.nextBal
             /\ e.tag # "BeginBallot" => n.prevBal = s.prevBal /\ n.prevDec = s.prevDec
             /\ e.tag # "TryNewBallot" => n.lastTried = s.lastTried
             /\ e.tag \notin {"Succeed", "Success"} => n.outcome = s.outcome
             /\ e.tag \in {"NextBallot", "BeginBallot", "Succeed", "Success"} =>
                  /\ n.status = s.status /\ n.prevVotes = s.prevVotes
                  /\ n.quorum = s.quorum /\ n.voters = s.voters /\ n.decree = s.decree
<1>. USE DEF Node, Quiet
<1>1. CASE e.tag = "TryNewBallot"
  BY <1>1 DEF Step, Blank
<1>2. CASE e.tag = "NextBallot"
  BY <1>2 DEF Step
<1>3. CASE e.tag = "LastVote"
  BY <1>3 DEF Step
<1>4. CASE e.tag = "StartPolling"
  BY <1>4 DEF Step
<1>5. CASE e.tag = "BeginBallot"
  BY <1>5 DEF Step
<1>6. CASE e.tag = "Voted"
  BY <1>6 DEF Step
<1>7. CASE e.tag = "Succeed"
  BY <1>7 DEF Step
<1>8. CASE e.tag = "Success"
  BY <1>8 DEF Step
<1>9. CASE e.tag = "Forget"
  BY <1>9 DEF Step, Blank
<1>. QED
  BY <1>1, <1>2, <1>3, <1>4, <1>5, <1>6, <1>7, <1>8, <1>9
     DEF Event, LocalEvent, Message, SendTags

\* The vote a step casts, if any: in the ballot the priest last promised,
\* above every ballot he voted in, as a BeginBallot message asks.
LEMMA TakeVotes ==
  ASSUME TypeOK, NEW p \in Priest, NEW e \in Event, Take(p, e)
  PROVE  \/ /\ votes' = votes
            /\ nodes'[p].prevBal = nodes[p].prevBal /\ nodes'[p].prevDec = nodes[p].prevDec
         \/ /\ e.tag = "BeginBallot" /\ e.b \in Ballot /\ e.d \in Decree
            /\ e.b = nodes[p].nextBal /\ e.b > nodes[p].prevBal
            /\ votes' = [votes EXCEPT ![p] = @ \cup {<<e.b, e.d>>}]
            /\ nodes'[p].prevBal = e.b /\ nodes'[p].prevDec = e.d
            /\ nodes'[p].nextBal = nodes[p].nextBal
<1>0. nodes[p] \in Node /\ nodes \in [Priest -> Node]
  BY DEF TypeOK
<1>1. CASE e.tag \in SendTags
  BY <1>1, TakeSends
<1>2. CASE e.tag \notin SendTags /\ e.tag # "BeginBallot"
  BY <1>0, <1>2, TakeQuiet, QuietKeeps
<1>3. CASE e.tag = "BeginBallot"
  <2>1. e.b \in Ballot /\ e.d \in Decree
    BY <1>3 DEF Event, LocalEvent, Message
  <2>2. e.tag \notin SendTags
    BY <1>3 DEF SendTags
  <2>3. CASE e.b = nodes[p].nextBal /\ e.b > nodes[p].prevBal
    <3>1. Step(nodes[p], e).node = [nodes[p] EXCEPT !.prevBal = e.b, !.prevDec = e.d]
      BY <1>3, <2>3 DEF Step, Quiet
    <3>2. /\ Step(nodes[p], e).node.prevBal = e.b /\ Step(nodes[p], e).node.prevDec = e.d
          /\ Step(nodes[p], e).node.nextBal = nodes[p].nextBal
          /\ e.b # nodes[p].prevBal
      BY <1>0, <2>1, <2>3, <3>1, Constants DEF Node, OptBallot, NoBallot, Ballot
    <3>. QED  BY <1>0, <1>3, <2>1, <2>2, <2>3, <3>2, TakeQuiet
  <2>4. CASE ~ (e.b = nodes[p].nextBal /\ e.b > nodes[p].prevBal)
    <3>1. Step(nodes[p], e).node = nodes[p]
      BY <1>3, <2>4, Constants DEF Step, Quiet
    <3>. QED  BY <1>0, <2>2, <3>1, TakeQuiet
  <2>. QED  BY <2>3, <2>4
<1>. QED  BY <1>1, <1>2, <1>3

LEMMA TakeTyped ==
  ASSUME TypeOK, NEW p \in Priest, NEW e \in Event, Take(p, e)
  PROVE  TypeOK'
<1>1. net' \subseteq Message /\ nodes' \in [Priest -> Node]
  BY TakeSends, TakeQuiet DEF TypeOK
<1>2. votes' \in [Priest -> SUBSET (Ballot \X Decree)]
  BY TakeVotes DEF TypeOK
<1>. QED  BY <1>1, <1>2 DEF TypeOK

\* A message taken from the network, as Next takes it.
FromNet(e) == e \in LocalEvent \/ e \in net

LEMMA MessageTags ==
  ASSUME NEW e \in Event, FromNet(e),
         e.tag \in {"NextBallot", "LastVote", "BeginBallot", "Voted", "Success"}
  PROVE  e \in net
BY DEF FromNet, LocalEvent
=============================================================================
