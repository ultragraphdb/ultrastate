------------------------- MODULE ParliamentLegislator -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A legislator of the multi-decree Parliament (The Part-Time Parliament,  *)
(* section 3.1), written in TLA-core: one instance of the basic Synod      *)
(* protocol (appendix A1, with A2's Forget) for each decree number, under  *)
(* one ballot whose first two steps serve every instance.                  *)
(*                                                                         *)
(* The legislator is a value of type Node. Step(s, e) is his step: from    *)
(* state s and event e, the next state and the messages he sends, at most  *)
(* one to each legislator. Every action is an event. A Receive action's    *)
(* event is the message itself; a local action's event carries the        *)
(* choices the paper leaves free. An event whose action is not enabled     *)
(* changes nothing.                                                        *)
(*                                                                         *)
(* -1 stands for the paper's -infinity (no ballot), for BLANK (no decree)  *)
(* and for "no decree number". ../paper/README.md lists every departure    *)
(* from the paper.                                                         *)
(***************************************************************************)
EXTENDS Integers, FiniteSets, BoundedSeq

CONSTANTS N,          \* the number of legislators
          MaxBallot,  \* the largest ballot number
          MaxDecree,  \* the largest decree; decree 0 is the olive-day decree
          MaxNumber,  \* the largest decree number, the ledger's last entry
          Buggy       \* TRUE: the deliberate bug, a LastVote that hides the ledger

Legislator == 0..(N - 1)
Ballot == 0..MaxBallot
Decree == 0..MaxDecree
Number == 0..MaxNumber
NoBallot == -1
NoDecree == -1
NoNumber == -1
OptBallot == Ballot \cup {NoBallot}
OptDecree == Decree \cup {NoDecree}
OptNumber == Number \cup {NoNumber}
Status == {"idle", "trying", "polling"}

\* "The ides of February is national olive day" (section 3.1): the decree
\* that fills a gap in the ledger. Every other decree is important.
OliveDay == 0

\* A vote: its ballot and its decree, or NoVote.
Vote == [bal : OptBallot, dec : OptDecree]
NoVote == [bal |-> NoBallot, dec |-> NoDecree]

Node == [me : Legislator,
         \* the ledger, kept across a crash
         outcome : [Number -> OptDecree], lastTried : OptBallot,
         nextBal : OptBallot, prevBal : [Number -> OptBallot],
         prevDec : [Number -> OptDecree],
         \* the slip of paper, lost in a crash
         status : Status, senders : SUBSET Legislator,
         maxVote : [Number -> Vote], quorum : SUBSET Legislator,
         decree : [Number -> OptDecree],
         voters : [Number -> SUBSET Legislator]]

Message ==
       [tag : {"NextBallot"}, to : Legislator, b : Ballot, n : OptNumber]
  \cup [tag : {"LastVote"}, to : Legislator, b : Ballot, pst : Legislator,
        vote : [Number -> Vote], known : [Number -> OptDecree]]
  \cup [tag : {"BeginBallot"}, to : Legislator, b : Ballot,
        q : SUBSET Legislator, num : Number, d : Decree]
  \cup [tag : {"Voted"}, to : Legislator, b : Ballot, num : Number,
        pst : Legislator]
  \cup [tag : {"Success"}, to : Legislator, num : Number, d : Decree]

LocalEvent ==
       [tag : {"TryNewBallot"}, b : Ballot]
  \cup [tag : {"Propose"}, num : Number, d : Decree]
  \cup [tag : {"Forget"}]

Event == LocalEvent \cup Message

\* A step sends at most one message to each legislator.
NodeOut == [node : Node, out : BSeq(Message, N)]

InitNode(p) ==
  [me |-> p, outcome |-> [k \in Number |-> NoDecree], lastTried |-> NoBallot,
   nextBal |-> NoBallot, prevBal |-> [k \in Number |-> NoBallot],
   prevDec |-> [k \in Number |-> NoDecree],
   status |-> "idle", senders |-> {}, maxVote |-> [k \in Number |-> NoVote],
   quorum |-> {}, decree |-> [k \in Number |-> NoDecree],
   voters |-> [k \in Number |-> {}]]

\* Ballot numbers partitioned among the legislators (A1, owner(b)).
Owner(b) == b % N

IsMajority(q) == 2 * Cardinality(q) > N

\* The n of NextBallot(b, n): the greatest decree number up to which every
\* decree is in the ledger, NoNumber when the first is missing.
Prefix(s) ==
  IF \A k \in Number : s.outcome[k] # NoDecree THEN MaxNumber
  ELSE (CHOOSE k \in Number :
          s.outcome[k] = NoDecree /\ \A j \in 0..(k - 1) : s.outcome[j] # NoDecree) - 1

\* Decree number k is not free for a new decree: B3 fixes its decree, it is
\* in the ledger, or this ballot already proposed a decree for it.
Taken(s, k) ==
  \/ s.maxVote[k].dec # NoDecree
  \/ s.outcome[k] # NoDecree
  \/ s.decree[k] # NoDecree

\* What a LastVote reports for decree number k in reply to NextBallot(b, n):
\* nothing at or below n; above n, the decree if it is in the ledger, else
\* the vote. The bug reports neither for a decree in the ledger.
Reported(s, n, k) ==
  IF k <= n \/ s.outcome[k] # NoDecree THEN NoVote
  ELSE [bal |-> s.prevBal[k], dec |-> s.prevDec[k]]
Known(s, n, k) == IF Buggy \/ k <= n THEN NoDecree ELSE s.outcome[k]

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

\* The slip of paper back to its initial values.
Blank(s) == [s EXCEPT !.status = "idle", !.senders = {},
                      !.maxVote = [k \in Number |-> NoVote], !.quorum = {},
                      !.decree = [k \in Number |-> NoDecree],
                      !.voters = [k \in Number |-> {}]]

Step(s, e) ==
  CASE e.tag = "TryNewBallot" ->
         IF e.b > s.lastTried /\ Owner(e.b) = s.me
         THEN [node |-> [Blank(s) EXCEPT !.lastTried = e.b, !.status = "trying"],
               out |-> [k \in 1..N |-> [tag |-> "NextBallot", to |-> k - 1,
                                         b |-> e.b, n |-> Prefix(s)]]]
         ELSE Quiet(s)
    [] e.tag = "NextBallot" ->
         \* The first NextBallot of a ballot above nextBal is answered.
         IF e.b > s.nextBal
         THEN Send([s EXCEPT !.nextBal = e.b],
                   [tag |-> "LastVote", to |-> Owner(e.b), b |-> e.b,
                    pst |-> s.me,
                    vote |-> [k \in Number |-> Reported(s, e.n, k)],
                    known |-> [k \in Number |-> Known(s, e.n, k)]])
         ELSE Quiet(s)
    [] e.tag = "LastVote" ->
         \* The reply that completes a majority starts polling, with the
         \* senders as the quorum.
         LET t == [s EXCEPT
                     !.senders = @ \cup {e.pst},
                     !.maxVote = [k \in Number |->
                                    IF e.vote[k].bal > s.maxVote[k].bal
                                    THEN e.vote[k] ELSE s.maxVote[k]],
                     !.outcome = [k \in Number |->
                                    IF s.outcome[k] = NoDecree
                                    THEN e.known[k] ELSE s.outcome[k]]]
         IN  IF s.status = "trying" /\ e.b = s.lastTried
             THEN IF IsMajority(t.senders)
                  THEN Quiet([t EXCEPT !.status = "polling", !.quorum = t.senders])
                  ELSE Quiet(t)
             ELSE Quiet(s)
    [] e.tag = "Propose" ->
         \* B3 fixes the decree; else a gap below a taken number gets the
         \* olive-day decree; else the lowest free number gets e.d.
         LET dec == IF s.maxVote[e.num].dec # NoDecree
                    THEN s.maxVote[e.num].dec
                    ELSE IF \E k \in Number : k > e.num /\ Taken(s, k)
                    THEN OliveDay
                    ELSE IF /\ e.d # OliveDay
                            /\ \A k \in Number : k < e.num => Taken(s, k)
                    THEN e.d
                    ELSE NoDecree
         IN  IF /\ s.status = "polling" /\ s.lastTried # NoBallot
                /\ s.decree[e.num] = NoDecree /\ s.outcome[e.num] = NoDecree
                /\ dec # NoDecree
             THEN [node |-> [s EXCEPT !.decree[e.num] = dec],
                   out |-> [k \in 1..N |->
                              [tag |-> "BeginBallot", to |-> k - 1,
                               b |-> s.lastTried, q |-> s.quorum,
                               num |-> e.num, d |-> dec]]]
             ELSE Quiet(s)
    [] e.tag = "BeginBallot" ->
         IF s.me \in e.q /\ e.b = s.nextBal /\ e.b > s.prevBal[e.num]
         THEN Send([s EXCEPT !.prevBal[e.num] = e.b, !.prevDec[e.num] = e.d],
                   [tag |-> "Voted", to |-> Owner(e.b), b |-> e.b,
                    num |-> e.num, pst |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Voted" ->
         \* The vote that completes the quorum passes the decree.
         LET t == [s EXCEPT !.voters[e.num] = @ \cup {e.pst}]
         IN  IF s.status = "polling" /\ e.b = s.lastTried
             THEN IF /\ t.outcome[e.num] = NoDecree
                     /\ t.decree[e.num] # NoDecree
                     /\ t.quorum \subseteq t.voters[e.num]
                  THEN [node |-> [t EXCEPT !.outcome[e.num] = t.decree[e.num]],
                        out |-> [k \in 1..N |->
                                   [tag |-> "Success", to |-> k - 1,
                                    num |-> e.num, d |-> t.decree[e.num]]]]
                  ELSE Quiet(t)
             ELSE Quiet(s)
    [] e.tag = "Success" ->
         IF s.outcome[e.num] = NoDecree
         THEN Quiet([s EXCEPT !.outcome[e.num] = e.d])
         ELSE Quiet(s)
    [] e.tag = "Forget" -> Quiet(Blank(s))
=============================================================================
