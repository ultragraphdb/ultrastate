---------------------------- MODULE RaftTransfer -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A server's part in handing the leadership to another, written in TLA-   *)
(* core (Ongaro's dissertation, section 3.10).                             *)
(*                                                                         *)
(* The leader takes no new commands while a transfer is under way. Once    *)
(* the target holds the leader's whole log, the leader tells it to stand   *)
(* for election at once, without waiting for its timeout. A transfer ends  *)
(* with the term it began in, or when the program aborts it.               *)
(*                                                                         *)
(* Raft lets any server stand at any time, so a transfer cannot harm its   *)
(* safety. What can go wrong is a transfer that never ends.                *)
(*                                                                         *)
(* term and leads repeat what the server's Raft says. The program passes   *)
(* them on with the event Raft after every step of its Raft, before it     *)
(* takes another event.                                                    *)
(*                                                                         *)
(* Step(s, e) takes the server s and the event e to the next server and    *)
(* the messages it sends, at most one.                                     *)
(***************************************************************************)
EXTENDS Integers

CONSTANTS N,        \* the number of servers
          MaxTerm,  \* the largest term
          Buggy     \* TRUE: the deliberate bug, a transfer that outlives its term

Server == 0..(N - 1)
Term == 0..MaxTerm
Nil == -1

Node == [me : Server,
         \* Raft's current term, and whether this server leads it
         term : Term, leads : BOOLEAN,
         \* the server the leader hands over to: while there is one, the program
         \* refuses commands
         target : Server \cup {Nil},
         \* told to stand: the program gives its Raft the event Timeout
         stand : BOOLEAN]

Message == [tag : {"TimeoutNow"}, to : Server, term : Term]
\* Holds: the server's log is the leader's (its matchIndex is the log's length).
LocalEvent == [tag : {"Raft"}, term : Term, leads : BOOLEAN]
         \cup [tag : {"Transfer", "Holds"}, server : Server]
         \cup [tag : {"Abort", "Restart"}]
Event == LocalEvent \cup Message

InitNode(p) == [me |-> p, term |-> 0, leads |-> FALSE, target |-> Nil, stand |-> FALSE]

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Raft" ->
         IF e.term = s.term /\ e.leads = s.leads THEN Quiet(s)
         ELSE Quiet([s EXCEPT !.term = e.term, !.leads = e.leads, !.stand = FALSE,
                              !.target = IF Buggy THEN @ ELSE Nil])
    [] e.tag = "Transfer" ->
         IF s.leads /\ s.target = Nil /\ e.server # s.me
         THEN Quiet([s EXCEPT !.target = e.server])
         ELSE Quiet(s)
    [] e.tag = "Holds" ->
         IF s.leads /\ s.target = e.server
         THEN Send(s, [tag |-> "TimeoutNow", to |-> e.server, term |-> s.term])
         ELSE Quiet(s)
    [] e.tag = "Abort" -> Quiet([s EXCEPT !.target = Nil])
    [] e.tag = "TimeoutNow" ->
         IF e.term = s.term /\ ~ s.leads THEN Quiet([s EXCEPT !.stand = TRUE]) ELSE Quiet(s)
    [] e.tag = "Restart" -> Quiet(InitNode(s.me))
=============================================================================
