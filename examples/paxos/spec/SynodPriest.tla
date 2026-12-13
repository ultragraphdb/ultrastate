---------------------------- MODULE SynodPriest -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A priest of the Synod's basic protocol (The Part-Time Parliament,       *)
(* appendix A1, with A2's Forget), written in TLA-core.                    *)
(*                                                                         *)
(* The priest is a value of type Node. Step(s, e) is his step: from state  *)
(* s and event e, the next state and the messages he sends, at most one.   *)
(* Every action of A1 is an event. A Receive action's event is the message *)
(* itself; a local action's event carries the choices the paper leaves     *)
(* free. An event whose action is not enabled changes nothing.             *)
(*                                                                         *)
(* -1 stands for the paper's -infinity (no ballot) and for BLANK (no       *)
(* decree). examples/paxos/paper/README.md lists every departure from the  *)
(* paper.                                                                  *)
(***************************************************************************)
EXTENDS Integers, FiniteSets

CONSTANTS N,          \* the number of priests
          MaxBallot,  \* the largest ballot number
          MaxDecree,  \* the largest decree
          Buggy       \* TRUE: the deliberate bug, a vote below nextBal

Priest == 0..(N - 1)
Ballot == 0..MaxBallot
Decree == 0..MaxDecree
NoBallot == -1
NoDecree == -1
OptBallot == Ballot \cup {NoBallot}
OptDecree == Decree \cup {NoDecree}
Status == {"idle", "trying", "polling"}

\* The vote a LastVote message reported, if one arrived from that priest.
NoVote == [got |-> FALSE, bal |-> NoBallot, dec |-> NoDecree]
VoteSlot == {NoVote} \cup [got : {TRUE}, bal : OptBallot, dec : OptDecree]

Node == [me : Priest,
         \* the ledger, kept across a crash
         outcome : OptDecree, lastTried : OptBallot, prevBal : OptBallot,
         prevDec : OptDecree, nextBal : OptBallot,
         \* the slip of paper, lost in a crash
         status : Status, prevVotes : [Priest -> VoteSlot],
         quorum : SUBSET Priest, voters : SUBSET Priest, decree : OptDecree]

Message ==
       [tag : {"NextBallot"}, to : Priest, b : Ballot]
  \cup [tag : {"LastVote"}, to : Priest, b : Ballot, pst : Priest,
        vbal : OptBallot, vdec : OptDecree]
  \cup [tag : {"BeginBallot"}, to : Priest, b : Ballot, d : Decree]
  \cup [tag : {"Voted"}, to : Priest, b : Ballot, pst : Priest]
  \cup [tag : {"Success"}, to : Priest, d : Decree]

LocalEvent ==
       [tag : {"TryNewBallot"}, b : Ballot]
  \cup [tag : {"SendNextBallot", "SendBeginBallot", "SendSuccess"}, to : Priest]
  \cup [tag : {"StartPolling"}, q : SUBSET Priest, d : Decree]
  \cup [tag : {"SendLastVote", "SendVoted", "Succeed", "Forget"}]

Event == LocalEvent \cup Message

InitNode(p) ==
  [me |-> p, outcome |-> NoDecree, lastTried |-> NoBallot,
   prevBal |-> NoBallot, prevDec |-> NoDecree, nextBal |-> NoBallot,
   status |-> "idle", prevVotes |-> [x \in Priest |-> NoVote],
   quorum |-> {}, voters |-> {}, decree |-> NoDecree]

\* Ballot numbers partitioned among the priests (A1, owner(b)).
Owner(b) == b % N

IsMajority(q) == 2 * Cardinality(q) > N

\* The priests whose LastVote for the current ballot arrived.
Senders(s) == {p \in Priest : s.prevVotes[p].got}

\* A reported vote with a ballot.
HasBal(s, p) == s.prevVotes[p].got /\ s.prevVotes[p].bal # NoBallot

\* The greatest ballot among the reported votes, NoBallot if none has one.
MaxVoteBal(s) ==
  IF \E p \in Priest : HasBal(s, p)
  THEN CHOOSE x \in Ballot :
         /\ \E p \in Priest : HasBal(s, p) /\ s.prevVotes[p].bal = x
         /\ \A p \in Priest : HasBal(s, p) => s.prevVotes[p].bal <= x
  ELSE NoBallot

\* The decree of the greatest reported vote, the lowest priest's among
\* votes of that ballot; NoDecree if no vote has a ballot.
MaxVoteDec(s) ==
  LET mb == MaxVoteBal(s)
      top(p) == HasBal(s, p) /\ s.prevVotes[p].bal = mb
  IN  IF mb = NoBallot THEN NoDecree
      ELSE s.prevVotes[CHOOSE p \in Priest :
                         top(p) /\ \A x \in 0..(p - 1) : ~ top(x)].dec

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

\* The slip of paper back to its initial values.
Blank(s) == [s EXCEPT !.status = "idle", !.prevVotes = [x \in Priest |-> NoVote],
                      !.quorum = {}, !.voters = {}, !.decree = NoDecree]

Step(s, e) ==
  CASE e.tag = "TryNewBallot" ->
         IF e.b > s.lastTried /\ Owner(e.b) = s.me
         THEN Quiet([Blank(s) EXCEPT !.lastTried = e.b, !.status = "trying"])
         ELSE Quiet(s)
    [] e.tag = "SendNextBallot" ->
         IF s.status = "trying" /\ s.lastTried # NoBallot
         THEN Send(s, [tag |-> "NextBallot", to |-> e.to, b |-> s.lastTried])
         ELSE Quiet(s)
    [] e.tag = "NextBallot" ->
         IF e.b >= s.nextBal THEN Quiet([s EXCEPT !.nextBal = e.b])
         ELSE Quiet(s)
    [] e.tag = "SendLastVote" ->
         IF s.nextBal > s.prevBal
         THEN Send(s, [tag |-> "LastVote", to |-> Owner(s.nextBal),
                       b |-> s.nextBal, pst |-> s.me,
                       vbal |-> s.prevBal, vdec |-> s.prevDec])
         ELSE Quiet(s)
    [] e.tag = "LastVote" ->
         IF s.status = "trying" /\ e.b = s.lastTried
         THEN Quiet([s EXCEPT !.prevVotes[e.pst] =
                       [got |-> TRUE, bal |-> e.vbal, dec |-> e.vdec]])
         ELSE Quiet(s)
    [] e.tag = "StartPolling" ->
         IF /\ s.status = "trying"
            /\ IsMajority(e.q)
            /\ e.q \subseteq Senders(s)
         THEN Quiet([s EXCEPT !.status = "polling", !.quorum = e.q,
                       !.voters = {},
                       !.decree = IF MaxVoteDec(s) = NoDecree THEN e.d
                                  ELSE MaxVoteDec(s)])
         ELSE Quiet(s)
    [] e.tag = "SendBeginBallot" ->
         IF /\ s.status = "polling" /\ e.to \in s.quorum
            /\ s.lastTried # NoBallot /\ s.decree # NoDecree
         THEN Send(s, [tag |-> "BeginBallot", to |-> e.to,
                       b |-> s.lastTried, d |-> s.decree])
         ELSE Quiet(s)
    [] e.tag = "BeginBallot" ->
         IF (Buggy \/ e.b = s.nextBal) /\ e.b > s.prevBal
         THEN Quiet([s EXCEPT !.prevBal = e.b, !.prevDec = e.d])
         ELSE Quiet(s)
    [] e.tag = "SendVoted" ->
         IF s.prevBal # NoBallot
         THEN Send(s, [tag |-> "Voted", to |-> Owner(s.prevBal),
                       b |-> s.prevBal, pst |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Voted" ->
         IF s.status = "polling" /\ e.b = s.lastTried
         THEN Quiet([s EXCEPT !.voters = @ \cup {e.pst}])
         ELSE Quiet(s)
    [] e.tag = "Succeed" ->
         IF /\ s.status = "polling" /\ s.outcome = NoDecree
            /\ s.quorum \subseteq s.voters /\ s.decree # NoDecree
         THEN Quiet([s EXCEPT !.outcome = s.decree])
         ELSE Quiet(s)
    [] e.tag = "SendSuccess" ->
         IF s.outcome # NoDecree
         THEN Send(s, [tag |-> "Success", to |-> e.to, d |-> s.outcome])
         ELSE Quiet(s)
    [] e.tag = "Success" ->
         IF s.outcome = NoDecree THEN Quiet([s EXCEPT !.outcome = e.d])
         ELSE Quiet(s)
    [] e.tag = "Forget" -> Quiet(Blank(s))
=============================================================================
