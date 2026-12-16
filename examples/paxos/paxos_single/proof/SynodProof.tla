----------------------------- MODULE SynodProof -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* SynodCluster is safe, proved for every number of priests, every largest *)
(* ballot and every largest decree:                                        *)
(*                                                                         *)
(*   SynodInvariantHolds   SynodInv holds in every state                   *)
(*   SynodRefinesVoting    the cluster refines Voting                      *)
(*   SynodOutcomeChosen    a written outcome is a decree Voting has chosen *)
(*   SynodConsistent       two written outcomes are equal                  *)
(***************************************************************************)
EXTENDS SynodInvariant, FiniteSetTheorems, NaturalsInduction, TLAPS

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxBallot \in Nat
                    /\ MaxDecree \in Nat
                    /\ Buggy = FALSE

Majorities == {Q \in SUBSET Priest : IsMajority(Q)}

VP == INSTANCE VotingProof WITH Value <- Decree, Acceptor <- Priest,
        Quorum <- Majorities,
        votes <- votes, maxBal <- [p \in Priest |-> nodes[p].nextBal]

-----------------------------------------------------------------------------
(***************************************************************************)
(* Priests, ballots and majorities.                                        *)
(***************************************************************************)
LEMMA OwnerType == \A b \in Nat : Owner(b) \in Priest
BY Constants DEF Owner, Priest

LEMMA PriestFinite == IsFiniteSet(Priest) /\ Cardinality(Priest) = N
BY Constants, FS_Interval DEF Priest

LEMMA CardinalityOfPriests ==
  ASSUME NEW Q \in SUBSET Priest
  PROVE  Cardinality(Q) \in Nat
BY PriestFinite, FS_Subset, FS_CardinalityType

LEMMA LargerMajority ==
  ASSUME NEW Q \in SUBSET Priest, NEW R \in SUBSET Priest, Q \subseteq R, IsMajority(Q)
  PROVE  IsMajority(R)
<1>1. IsFiniteSet(R) /\ Cardinality(Q) <= Cardinality(R)
  BY PriestFinite, FS_Subset
<1>. QED  BY <1>1, CardinalityOfPriests, Constants DEF IsMajority

LEMMA MajoritiesMeet ==
  /\ \A Q \in Majorities : Q \subseteq Priest
  /\ \A Q, R \in Majorities : Q \cap R # {}
<1>1. SUFFICES ASSUME NEW Q \in Majorities, NEW R \in Majorities
               PROVE  Q \cap R # {}
  BY DEF Majorities
<1>2. /\ Q \subseteq Priest /\ R \subseteq Priest
      /\ 2 * Cardinality(Q) > N /\ 2 * Cardinality(R) > N
  BY DEF Majorities, IsMajority
<1>3. Cardinality(Q) + Cardinality(R) > Cardinality(Priest)
  BY <1>2, CardinalityOfPriests, PriestFinite, Constants
<1>. QED  BY <1>2, <1>3, PriestFinite, FS_MajoritiesIntersect

-----------------------------------------------------------------------------
(***************************************************************************)
(* The decree of the greatest reported vote.                               *)
(***************************************************************************)
LEMMA GreatestBallot ==
  ASSUME NEW T \in SUBSET Ballot, T # {}
  PROVE  \E x \in T : \A y \in T : y <= x
<1>. DEFINE P(k) == MaxBallot - k \in T
<1>1. PICK t \in T : TRUE
  OBVIOUS
<1>2. MaxBallot - t \in Nat /\ P(MaxBallot - t)
  BY Constants DEF Ballot
<1>. HIDE DEF P
<1>3. PICK m \in Nat : P(m) /\ \A k \in 0..(m-1) : ~ P(k)
  BY <1>2, SmallestNatural, Isa
<1>4. ASSUME NEW y \in T, y > MaxBallot - m PROVE FALSE
  <2>1. MaxBallot - y \in 0..(m-1) /\ P(MaxBallot - y)
    BY <1>4, Constants DEF Ballot, P
  <2>. QED  BY <1>3, <2>1
<1>. QED  BY <1>3, <1>4, Constants DEF P, Ballot

LEMMA MaxVoteBalIs ==
  ASSUME NEW s \in Node, NEW r \in Priest, HasBal(s, r)
  PROVE  /\ MaxVoteBal(s) \in Ballot
         /\ \E p \in Priest : HasBal(s, p) /\ s.prevVotes[p].bal = MaxVoteBal(s)
         /\ \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal <= MaxVoteBal(s)
<1>. DEFINE T == {s.prevVotes[p].bal : p \in {q \in Priest : HasBal(s, q)}}
            Is(x) == /\ \E p \in Priest : HasBal(s, p) /\ s.prevVotes[p].bal = x
                     /\ \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal <= x
<1>1. \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal \in Ballot
  BY DEF HasBal, Node, VoteSlot, NoVote, OptBallot
<1>2. T \in SUBSET Ballot /\ T # {}
  BY <1>1
<1>3. PICK x \in T : \A y \in T : y <= x
  BY <1>2, GreatestBallot
<1>4. x \in Ballot /\ Is(x)
  BY <1>2, <1>3
<1>5. MaxVoteBal(s) = CHOOSE y \in Ballot : Is(y)
  BY DEF MaxVoteBal
<1>6. MaxVoteBal(s) \in Ballot /\ Is(MaxVoteBal(s))
  BY <1>4, <1>5
<1>. QED  BY <1>6

LEMMA MaxVoteDecIs ==
  ASSUME NEW s \in Node, NEW r \in Priest, HasBal(s, r)
  PROVE  \E p \in Priest : /\ HasBal(s, p)
                           /\ s.prevVotes[p].bal = MaxVoteBal(s)
                           /\ s.prevVotes[p].dec = MaxVoteDec(s)
<1>. DEFINE top(p) == HasBal(s, p) /\ s.prevVotes[p].bal = MaxVoteBal(s)
            First(p) == top(p) /\ \A x \in 0..(p - 1) : ~ top(x)
            P(k) == k \in Priest /\ top(k)
<1>1. MaxVoteBal(s) \in Ballot /\ \E p \in Priest : top(p)
  BY MaxVoteBalIs
<1>2. PICK p \in Priest : top(p)
  BY <1>1
<1>3. p \in Nat /\ P(p)
  BY <1>2 DEF Priest
<1>. HIDE DEF P
<1>4. PICK m \in Nat : P(m) /\ \A k \in 0..(m-1) : ~ P(k)
  BY <1>3, SmallestNatural, Isa
<1>5. m \in Priest /\ First(m)
  BY <1>4, Constants DEF P, Priest
<1>6. MaxVoteDec(s) = s.prevVotes[CHOOSE q \in Priest : First(q)].dec
  <2>1. MaxVoteBal(s) # NoBallot
    BY <1>1, Constants DEF Ballot, NoBallot
  <2>. QED  BY <2>1, Zenon DEF MaxVoteDec
<1>. DEFINE c == CHOOSE q \in Priest : First(q)
<1>7. c \in Priest /\ First(c)
  BY <1>5
<1>. QED  BY <1>6, <1>7

LEMMA NoVoteReported ==
  ASSUME NEW s \in Node, \A p \in Priest : ~ HasBal(s, p)
  PROVE  MaxVoteDec(s) = NoDecree
BY DEF MaxVoteDec, MaxVoteBal

LEMMA MaxVoteDecType ==
  ASSUME NEW s \in Node
  PROVE  MaxVoteDec(s) \in OptDecree
<1>1. CASE \E r \in Priest : HasBal(s, r)
  BY <1>1, MaxVoteDecIs DEF Node, VoteSlot, NoVote, OptDecree
<1>2. CASE \A r \in Priest : ~ HasBal(s, r)
  BY <1>2, NoVoteReported DEF OptDecree
<1>. QED  BY <1>1, <1>2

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

-----------------------------------------------------------------------------
(***************************************************************************)
(* Promises only rise and votes only grow, in ballots not yet passed. So a *)
(* promise, a decree's safety and a decree's choice outlast every step.    *)
(***************************************************************************)
Grows == \A q \in Priest :
  /\ nodes'[q].nextBal >= nodes[q].nextBal
  /\ votes[q] \subseteq votes'[q]
  /\ \A vt \in votes'[q] : vt \in votes[q] \/ vt[1] >= nodes[q].nextBal

LEMMA NextBalType == TypeOK => \A q \in Priest : nodes[q].nextBal \in Int
<1>. SUFFICES ASSUME TypeOK, NEW q \in Priest PROVE nodes[q].nextBal \in Int
  OBVIOUS
<1>1. nodes[q] \in Node
  BY DEF TypeOK
<1>. QED  BY <1>1, Constants DEF Node, OptBallot, NoBallot, Ballot

LEMMA NextBalTypeNext == TypeOK' => \A q \in Priest : nodes'[q].nextBal \in Int
<1>1. TypeOK' => (\A q \in Priest : nodes[q].nextBal \in Int)'
  BY NextBalType, PTL
<1>. QED  BY <1>1

LEMMA TakeGrows ==
  ASSUME TypeOK, NEW p \in Priest, NEW e \in Event, Take(p, e)
  PROVE  Grows
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]
  BY DEF TypeOK
<1>1. \A q \in Priest : nodes[q].nextBal \in Int
  BY NextBalType
<1>2. \A q \in Priest : nodes'[q].nextBal >= nodes[q].nextBal
  <2>1. CASE e.tag \in SendTags
    BY <1>1, <2>1, TakeSends
  <2>2. CASE e.tag \notin SendTags
    <3>1. nodes' = [nodes EXCEPT ![p] = Step(nodes[p], e).node]
      BY <2>2, TakeQuiet
    <3>2. CASE e.tag = "NextBallot"
      <4>1. e.b \in Int
        BY <3>2, Constants DEF Event, LocalEvent, Message, Ballot
      <4>2. Step(nodes[p], e).node.nextBal >= nodes[p].nextBal
        <5>1. CASE e.b >= nodes[p].nextBal
          <6>1. Step(nodes[p], e).node = [nodes[p] EXCEPT !.nextBal = e.b]
            BY <3>2, <5>1 DEF Step, Quiet
          <6>2. Step(nodes[p], e).node.nextBal = e.b
            BY <1>0, <6>1 DEF Node
          <6>. QED  BY <5>1, <6>2
        <5>2. CASE ~ (e.b >= nodes[p].nextBal)
          <6>1. Step(nodes[p], e).node = nodes[p]
            BY <3>2, <5>2 DEF Step, Quiet
          <6>. QED  BY <1>1, <6>1
        <5>. QED  BY <5>1, <5>2
      <4>. QED  BY <1>0, <1>1, <3>1, <4>2
    <3>3. CASE e.tag # "NextBallot"
      BY <1>0, <1>1, <2>2, <3>1, <3>3, QuietKeeps
    <3>. QED  BY <3>2, <3>3
  <2>. QED  BY <2>1, <2>2
<1>3. \A q \in Priest :
        /\ votes[q] \subseteq votes'[q]
        /\ \A vt \in votes'[q] : vt \in votes[q] \/ vt[1] >= nodes[q].nextBal
  BY <1>0, <1>1, TakeVotes
<1>. QED  BY <1>2, <1>3 DEF Grows

LEMMA PromiseStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW q \in Priest, NEW b \in Ballot, NEW vb, NEW vd,
         Promise(q, b, vb, vd)
  PROVE  Promise(q, b, vb, vd)'
<1>1. nodes[q].nextBal \in Int /\ nodes'[q].nextBal \in Int /\ b \in Int
  BY NextBalType, NextBalTypeNext DEF Ballot
<1>2. \A vt \in votes'[q] : vt[1] \in Int
  BY Constants DEF TypeOK, Ballot
<1>. QED  BY <1>1, <1>2 DEF Promise, Grows

LEMMA ShowsStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW Q \in SUBSET Priest, NEW b \in Ballot, NEW d \in Decree,
         V!ShowsSafeAt(Q, b, d)
  PROVE  V!ShowsSafeAt(Q, b, d)'
<1>. USE DEF V!ShowsSafeAt, V!VotedFor, V!DidNotVoteAt
<1>1. \A q \in Priest : nodes[q].nextBal \in Int /\ nodes'[q].nextBal \in Int /\ b \in Int
  BY NextBalType, NextBalTypeNext DEF Ballot
<1>2. \A q \in Q : nodes[q].nextBal >= b /\ nodes'[q].nextBal >= b
  BY <1>1 DEF Grows
<1>3. PICK c \in -1..(b-1) :
         /\ (c # -1) => \E a \in Q : <<c, d>> \in votes[a]
         /\ \A x \in (c+1)..(b-1), a \in Q : \A w \in Decree : <<x, w>> \notin votes[a]
  OBVIOUS
<1>4. (c # -1) => \E a \in Q : <<c, d>> \in votes'[a]
  BY <1>3 DEF Grows
<1>5. \A x \in (c+1)..(b-1), a \in Q : \A w \in Decree : <<x, w>> \notin votes'[a]
  <2>1. SUFFICES ASSUME NEW x \in (c+1)..(b-1), NEW a \in Q, NEW w \in Decree,
                        <<x, w>> \in votes'[a]
                 PROVE  FALSE
    OBVIOUS
  <2>2. <<x, w>> \in votes[a] \/ x >= nodes[a].nextBal
    BY <2>1 DEF Grows
  <2>. QED  BY <1>1, <1>2, <1>3, <2>2
<1>. QED  BY <1>2, <1>3, <1>4, <1>5

LEMMA SafeStays ==
  ASSUME TypeOK, TypeOK', Grows, NEW b \in Ballot, NEW d \in Decree, Safe(b, d)
  PROVE  Safe(b, d)'
BY ShowsStays DEF Safe, IsMajority

LEMMA ChosenStays ==
  ASSUME Grows
  PROVE  V!chosen \subseteq V!chosen'
<1>. SUFFICES ASSUME NEW v \in Decree, NEW b \in Nat, NEW Q \in Majorities,
                     \A a \in Q : <<b, v>> \in votes[a]
              PROVE  \A a \in Q : <<b, v>> \in votes'[a]
  BY DEF V!chosen, V!ChosenAt, V!VotedFor, V!Ballot, Majorities
<1>. QED  BY DEF Grows, Majorities

-----------------------------------------------------------------------------
(***************************************************************************)
(* The choice of a decree: the greatest vote a majority reported makes its *)
(* decree safe, and a majority that reports no vote makes every decree so. *)
(***************************************************************************)
LEMMA ReportsShowSafe ==
  ASSUME TypeOK, NEW p \in Priest, NEW b \in Ballot, NEW d \in Decree,
         IsMajority(Senders(nodes[p])),
         \A q \in Priest : nodes[p].prevVotes[q].got =>
            Promise(q, b, nodes[p].prevVotes[q].bal, nodes[p].prevVotes[q].dec),
         MaxVoteDec(nodes[p]) = NoDecree \/ d = MaxVoteDec(nodes[p])
  PROVE  Safe(b, d)
<1>. DEFINE s == nodes[p]
            Q == Senders(s)
<1>1. s \in Node /\ Q \in SUBSET Priest
  BY DEF TypeOK, Senders
<1>2. \A q \in Q : Promise(q, b, s.prevVotes[q].bal, s.prevVotes[q].dec)
  BY DEF Senders
<1>3. \A q \in Q : V!VotedFor(q, s.prevVotes[q].bal, s.prevVotes[q].dec)
                     \/ s.prevVotes[q].bal = NoBallot
  BY <1>2 DEF Promise, V!VotedFor
<1>4. \A q \in Q : nodes[q].nextBal >= b
  BY <1>2 DEF Promise
<1>5. \A q \in Q : s.prevVotes[q].bal \in OptBallot
  BY <1>1 DEF Node, VoteSlot, NoVote, OptBallot
<1>6. ASSUME NEW c \in -1..(b-1),
             (c # -1) => \E q \in Q : <<c, d>> \in votes[q],
             \A q \in Q : s.prevVotes[q].bal <= c
      PROVE  V!ShowsSafeAt(Q, b, d)
  <2>1. ASSUME NEW x \in (c+1)..(b-1), NEW q \in Q, NEW w \in Decree, <<x, w>> \in votes[q]
        PROVE  FALSE
    <3>1. x <= s.prevVotes[q].bal
      BY <1>2, <2>1 DEF Promise, Ballot
    <3>2. s.prevVotes[q].bal \in Int /\ b \in Int
      BY <1>5, Constants DEF OptBallot, NoBallot, Ballot
    <3>. QED  BY <1>6, <2>1, <3>1, <3>2
  <2>2. \A q \in Q : [r \in Priest |-> nodes[r].nextBal][q] >= b
    BY <1>1, <1>4
  <2>. QED  BY <1>6, <2>1, <2>2 DEF V!ShowsSafeAt, V!VotedFor, V!DidNotVoteAt
<1>7. CASE \E r \in Priest : HasBal(s, r)
  <2>1. PICK q \in Priest : /\ HasBal(s, q)
                            /\ s.prevVotes[q].bal = MaxVoteBal(s)
                            /\ s.prevVotes[q].dec = MaxVoteDec(s)
    BY <1>1, <1>7, MaxVoteDecIs
  <2>2. /\ MaxVoteBal(s) \in Ballot
        /\ \A r \in Priest : HasBal(s, r) => s.prevVotes[r].bal <= MaxVoteBal(s)
    BY <1>1, <1>7, MaxVoteBalIs
  <2>3. q \in Q /\ s.prevVotes[q].bal # NoBallot
    BY <2>1 DEF HasBal, Senders
  <2>4. <<MaxVoteBal(s), MaxVoteDec(s)>> \in votes[q] /\ MaxVoteBal(s) < b
    BY <1>2, <2>1, <2>3 DEF Promise
  <2>5. MaxVoteDec(s) \in Decree
    BY <2>4 DEF TypeOK
  <2>6. d = MaxVoteDec(s)
    BY <2>5, Constants DEF Decree, NoDecree
  <2>7. MaxVoteBal(s) \in -1..(b-1) /\ MaxVoteBal(s) # -1
    BY <2>2, <2>4 DEF Ballot
  <2>8. \A r \in Q : s.prevVotes[r].bal <= MaxVoteBal(s)
    BY <2>2, <1>5 DEF HasBal, Senders, NoBallot, Ballot
  <2>9. V!ShowsSafeAt(Q, b, d)
    BY <1>6, <2>3, <2>4, <2>6, <2>7, <2>8
  <2>. QED  BY <1>1, <2>9 DEF Safe
<1>8. CASE \A r \in Priest : ~ HasBal(s, r)
  <2>1. \A q \in Q : s.prevVotes[q].bal <= -1
    BY <1>8 DEF HasBal, Senders, NoBallot
  <2>2. -1 \in -1..(b-1)
    BY DEF Ballot
  <2>3. V!ShowsSafeAt(Q, b, d)
    BY <1>6, <2>1, <2>2
  <2>. QED  BY <1>1, <2>3 DEF Safe
<1>. QED  BY <1>7, <1>8

-----------------------------------------------------------------------------
(***************************************************************************)
(* Each part of the invariant outlasts a step. FromNet: a message taken    *)
(* from the network, as Next takes it.                                     *)
(***************************************************************************)
FromNet(e) == e \in LocalEvent \/ e \in net

LEMMA MessageTags ==
  ASSUME NEW e \in Event, FromNet(e),
         e.tag \in {"NextBallot", "LastVote", "BeginBallot", "Voted", "Success"}
  PROVE  e \in net
BY DEF FromNet, LocalEvent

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

-----------------------------------------------------------------------------
(***************************************************************************)
(* The invariant holds in every state.                                     *)
(***************************************************************************)
LEMMA InitTyped == \A p \in Priest : InitNode(p) \in Node
BY DEF InitNode, Node, OptBallot, OptDecree, Status, VoteSlot

LEMMA InvInit == Init => SynodInv
<1>. SUFFICES ASSUME Init PROVE SynodInv
  OBVIOUS
<1>1. /\ net = {} /\ votes = [p \in Priest |-> {}]
      /\ \A p \in Priest : nodes[p] = InitNode(p) /\ votes[p] = {}
  BY DEF Init
<1>2. TypeOK
  BY <1>1, InitTyped DEF Init, TypeOK
<1>3. LedgerInv /\ SlipInv
  BY <1>1 DEF LedgerInv, SlipInv, InitNode, NoBallot
<1>4. PromiseInv /\ BeginInv /\ VotedInv /\ OutcomeInv
  BY <1>1 DEF PromiseInv, BeginInv, VotedInv, OutcomeInv, OutcomeChosen, InitNode
<1>. QED  BY <1>2, <1>3, <1>4 DEF SynodInv

LEMMA NextTakes ==
  ASSUME TypeOK, Next
  PROVE  \E p \in Priest, e \in Event : FromNet(e) /\ Take(p, e)
BY DEF Next, TypeOK, FromNet, Event

LEMMA InvStep == SynodInv /\ [Next]_vars => SynodInv'
<1>1. ASSUME SynodInv, Next PROVE SynodInv'
  <2>1. PICK p \in Priest, e \in Event : FromNet(e) /\ Take(p, e)
    BY <1>1, NextTakes DEF SynodInv
  <2>2. TypeOK' /\ LedgerInv' /\ PromiseInv'
    BY <1>1, <2>1, TakeTyped, LedgerStays, PromiseInvStays DEF SynodInv
  <2>3. SlipInv' /\ BeginInv' /\ VotedInv' /\ OutcomeInv'
    BY <1>1, <2>1, SlipStays, BeginStays, VotedStays, OutcomeStays
  <2>. QED  BY <2>2, <2>3 DEF SynodInv
<1>2. ASSUME SynodInv, UNCHANGED vars PROVE SynodInv'
  <2>1. nodes' = nodes /\ net' = net /\ votes' = votes
    BY <1>2 DEF vars
  <2>. QED
    BY <1>2, <2>1 DEF SynodInv, TypeOK, LedgerInv, SlipInv, PromiseInv, BeginInv, VotedInv,
       OutcomeInv, OutcomeChosen, Promise, Safe, V!ShowsSafeAt, V!VotedFor, V!DidNotVoteAt,
       V!chosen, V!ChosenAt
<1>. QED  BY <1>1, <1>2

THEOREM SynodInvariantHolds == Spec => []SynodInv
BY InvInit, InvStep, PTL DEF Spec

-----------------------------------------------------------------------------
(***************************************************************************)
(* Each step of the cluster is a step of Voting, or changes nothing Voting *)
(* sees.                                                                   *)
(***************************************************************************)
LEMMA RefineInit == Init => V!Init
BY DEF Init, V!Init, InitNode, NoBallot

LEMMA RefineTake ==
  ASSUME SynodInv, NEW p \in Priest, NEW e \in Event, FromNet(e), Take(p, e)
  PROVE  \/ V!Next
         \/ UNCHANGED <<votes, [q \in Priest |-> nodes[q].nextBal]>>
<1>. USE DEF SynodInv
<1>. DEFINE mb == [q \in Priest |-> nodes[q].nextBal]
            mbn == [q \in Priest |-> nodes'[q].nextBal]
<1>0. /\ nodes[p] \in Node /\ nodes \in [Priest -> Node]
      /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]
      /\ TypeOK' /\ Grows
  BY TakeTyped, TakeGrows DEF TypeOK
<1>1. \A q \in Priest \ {p} : nodes'[q] = nodes[q]
  BY <1>0, TakeSends, TakeQuiet
<1>2. mbn = [mb EXCEPT ![p] = nodes'[p].nextBal]
  BY <1>1
<1>3. CASE votes' = votes
  <2>1. CASE nodes'[p].nextBal = nodes[p].nextBal
    BY <1>2, <1>3, <2>1
  <2>2. CASE nodes'[p].nextBal # nodes[p].nextBal
    <3>1. /\ nodes[p].nextBal \in Int /\ nodes'[p].nextBal \in Int
          /\ nodes'[p].nextBal > nodes[p].nextBal /\ nodes[p].nextBal >= -1
      <4>1. nodes[p].nextBal >= -1
        BY <1>0, Constants DEF Node, OptBallot, NoBallot, Ballot
      <4>. QED  BY <1>0, <2>2, <4>1, NextBalType, NextBalTypeNext DEF Grows
    <3>2. nodes'[p].nextBal \in V!Ballot
      BY <3>1 DEF V!Ballot
    <3>3. V!IncreaseMaxBal(p, nodes'[p].nextBal)
      BY <1>2, <1>3, <3>1 DEF V!IncreaseMaxBal
    <3>. QED  BY <3>2, <3>3 DEF V!Next
  <2>. QED  BY <2>1, <2>2
<1>4. CASE votes' # votes
  <2>1. /\ e.tag = "BeginBallot" /\ e.b \in Ballot /\ e.d \in Decree
        /\ e.b = nodes[p].nextBal /\ e.b > nodes[p].prevBal
        /\ votes' = [votes EXCEPT ![p] = @ \cup {<<e.b, e.d>>}]
        /\ nodes'[p].nextBal = nodes[p].nextBal
    BY <1>4, TakeVotes
  <2>2. e \in net /\ e.b \in V!Ballot
    BY <2>1, MessageTags DEF Ballot, V!Ballot
  <2>3. mb[p] <= e.b
    BY <2>1 DEF Ballot
  <2>4. \A vt \in votes[p] : vt[1] # e.b
    <3>1. nodes[p].prevBal \in Int /\ e.b \in Int
      BY <1>0, <2>1, Constants DEF Node, OptBallot, NoBallot, Ballot
    <3>2. \A vt \in votes[p] : vt[1] \in Int /\ vt[1] <= nodes[p].prevBal
      BY <1>0, Constants DEF LedgerInv, Ballot
    <3>. QED  BY <2>1, <3>1, <3>2
  <2>5. \A c \in Priest \ {p} : \A vt \in votes[c] : vt[1] = e.b => vt[2] = e.d
    BY <2>1, <2>2 DEF VotedInv, BeginInv
  <2>6. \E Q \in {R \in SUBSET Priest : IsMajority(R)} : V!ShowsSafeAt(Q, e.b, e.d)
    BY <2>1, <2>2 DEF BeginInv, Safe
  <2>7. mbn = [mb EXCEPT ![p] = e.b]
    BY <1>2, <2>1
  <2>8. V!VoteFor(p, e.b, e.d)
    BY <2>1, <2>3, <2>4, <2>5, <2>6, <2>7 DEF V!VoteFor
  <2>. QED  BY <2>1, <2>2, <2>8 DEF V!Next
<1>. QED  BY <1>3, <1>4

LEMMA RefineStep ==
  SynodInv /\ [Next]_vars => [V!Next]_<<votes, [p \in Priest |-> nodes[p].nextBal]>>
<1>1. ASSUME SynodInv, Next
      PROVE  [V!Next]_<<votes, [p \in Priest |-> nodes[p].nextBal]>>
  BY <1>1, NextTakes, RefineTake DEF SynodInv
<1>2. ASSUME UNCHANGED vars
      PROVE  UNCHANGED <<votes, [p \in Priest |-> nodes[p].nextBal]>>
  BY <1>2 DEF vars
<1>. QED  BY <1>1, <1>2

THEOREM SynodRefinesVoting == Spec => VotingSpec
<1>1. Spec => V!Init
  BY RefineInit, PTL DEF Spec
<1>2. Spec => [][V!Next]_<<votes, [p \in Priest |-> nodes[p].nextBal]>>
  BY RefineStep, SynodInvariantHolds, PTL DEF Spec
<1>. QED  BY <1>1, <1>2 DEF VotingSpec, V!Spec

THEOREM SynodOutcomeChosen == Spec => []OutcomeChosen
<1>1. SynodInv => OutcomeChosen
  BY DEF SynodInv, OutcomeInv
<1>. QED  BY <1>1, SynodInvariantHolds, PTL

(***************************************************************************)
(* Voting chooses at most one decree, and a written outcome is chosen, so  *)
(* two written outcomes are equal.                                         *)
(***************************************************************************)
LEMMA SameVoting == VotingSpec <=> VP!Spec
BY DEF VotingSpec, V!Spec, VP!Spec, V!Init, VP!Init, V!Next, VP!Next, Majorities,
       V!Ballot, VP!Ballot, V!IncreaseMaxBal, VP!IncreaseMaxBal, V!VoteFor, VP!VoteFor,
       V!ShowsSafeAt, VP!ShowsSafeAt, V!VotedFor, VP!VotedFor, V!DidNotVoteAt, VP!DidNotVoteAt

THEOREM SynodConsistent == Spec => []Consistent
<1>1. VP!Spec => []VP!AtMostOneChosen
  BY MajoritiesMeet, VP!VotingConsistent
<1>2. V!chosen = VP!chosen
  BY DEF V!chosen, VP!chosen, V!ChosenAt, VP!ChosenAt, V!VotedFor, VP!VotedFor,
         V!Ballot, VP!Ballot, Majorities
<1>3. OutcomeChosen /\ VP!AtMostOneChosen => Consistent
  BY <1>2 DEF OutcomeChosen, VP!AtMostOneChosen, Consistent
<1>. QED  BY <1>1, <1>3, SameVoting, SynodRefinesVoting, SynodOutcomeChosen, PTL
=============================================================================
