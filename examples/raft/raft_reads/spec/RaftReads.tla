------------------------------ MODULE RaftReads ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A server's part in a read that writes nothing to the log, written in    *)
(* TLA-core (Raft, section 8; Ongaro's dissertation, section 6.4).         *)
(*                                                                         *)
(* A leader that has been replaced may not know it, and would answer a     *)
(* read from old data. So it asks the others whether they are still in its *)
(* term. Once a majority, itself included, has answered since the read     *)
(* began, no other leader had committed anything when the read began. The  *)
(* program answers the read once it has applied every entry up to index.   *)
(*                                                                         *)
(* term and ready repeat what the server's Raft says. The program passes   *)
(* them on with the event Raft after every step of its Raft, before it     *)
(* takes another event.                                                    *)
(*                                                                         *)
(* Step(s, e) takes the server s and the event e to the next server and    *)
(* the messages it sends, at most one to each other server.                *)
(***************************************************************************)
EXTENDS Integers, FiniteSets, BoundedSeq

CONSTANTS N,         \* the number of servers
          MaxTerm,   \* the largest term
          MaxIndex,  \* the longest log
          MaxRead,   \* the most reads of a leader
          Buggy      \* TRUE: the deliberate bug, a leader that asks nobody

Server == 0..(N - 1)
Term == 0..MaxTerm
Index == 0..MaxIndex
Read == 0..MaxRead

Node == [me : Server,
         \* Raft's current term, and its commitIndex if this server leads the
         \* term and has committed an entry of it, or else 0
         term : Term, ready : Index,
         \* a leader's reads in this term: how many began, how many are confirmed,
         \* ready as the last one began, and who answered for it so far
         sent : Read, done : Read, index : Index, answers : SUBSET Server]

Message ==
       [tag : {"Check"}, to : Server, from : Server, term : Term, read : Read]
  \cup [tag : {"Answer"}, to : Server, from : Server, term : Term, read : Read]
LocalEvent == [tag : {"Raft"}, term : Term, ready : Index] \cup [tag : {"Ask", "Restart"}]
Event == LocalEvent \cup Message
NodeOut == [node : Node, out : BSeq(Message, N - 1)]

InitNode(p) == [me |-> p, term |-> 0, ready |-> 0,
                sent |-> 0, done |-> 0, index |-> 0, answers |-> {}]

IsMajority(q) == 2 * Cardinality(q) > N

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

\* The i-th of the servers other than p.
Other(p, i) == IF i <= p THEN i - 1 ELSE i

Confirm(s) ==
  IF Buggy \/ IsMajority(s.answers) THEN [s EXCEPT !.done = s.sent] ELSE s

Step(s, e) ==
  CASE e.tag = "Raft" ->
         IF e.term = s.term /\ e.ready > 0
         THEN Quiet([s EXCEPT !.ready = e.ready])
         \* A new term, or no leader any more: the reads of before are void.
         ELSE Quiet([s EXCEPT !.term = e.term, !.ready = e.ready, !.sent = 0, !.done = 0,
                                !.index = 0, !.answers = {}])
    [] e.tag = "Ask" ->
         \* Not in term 0, which has no leader: a server that restarted is there
         \* until its Raft reports, and would answer.
         IF s.term > 0 /\ s.ready > 0 /\ s.sent = s.done /\ s.sent < MaxRead
         THEN [node |-> Confirm([s EXCEPT !.sent = @ + 1, !.index = s.ready,
                                          !.answers = {s.me}]),
               out |-> [i \in 1..(N - 1) |->
                          [tag |-> "Check", to |-> Other(s.me, i), from |-> s.me,
                           term |-> s.term, read |-> s.sent + 1]]]
         ELSE Quiet(s)
    [] e.tag = "Check" ->
         IF e.term = s.term
         THEN Send(s, [tag |-> "Answer", to |-> e.from, from |-> s.me,
                       term |-> s.term, read |-> e.read])
         ELSE Quiet(s)
    [] e.tag = "Answer" ->
         IF e.term = s.term /\ e.read = s.sent /\ s.done < s.sent
         THEN Quiet(Confirm([s EXCEPT !.answers = @ \cup {e.from}]))
         ELSE Quiet(s)
    [] e.tag = "Restart" -> Quiet(InitNode(s.me))
=============================================================================
