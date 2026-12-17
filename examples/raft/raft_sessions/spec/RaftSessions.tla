---------------------------- MODULE RaftSessions -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A server's table of clients, written in TLA-core: how a command that    *)
(* its client sends again takes effect once (Raft, section 8).             *)
(*                                                                         *)
(* A client numbers its commands and sends the next one only after it has  *)
(* an answer to the last. The table holds the number of each client's      *)
(* latest command. Raft gives every server the same commands in the same   *)
(* order, so every server decides alike, and no server asks another.       *)
(*                                                                         *)
(* The table is part of the state that the commands change: a snapshot     *)
(* carries it, and a server that restarts and applies its log again begins *)
(* with an empty one.                                                      *)
(*                                                                         *)
(* Step(s, e) takes the server s and the event e to the next server and    *)
(* the messages it sends, at most one.                                     *)
(***************************************************************************)
EXTENDS Integers

CONSTANTS N,          \* the number of servers
          MaxClient,  \* the clients are 0..MaxClient
          MaxSerial,  \* the most commands of a client
          MaxIndex,   \* the longest log
          Buggy       \* TRUE: the deliberate bug, a snapshot without the table

Server == 0..(N - 1)
Client == 0..MaxClient
Index == 0..MaxIndex
Serial == 1..MaxSerial
\* 0 stands for a client without a command.
Table == [Client -> 0..MaxSerial]

Node == [me : Server,
         \* the entries applied, and the table they give
         at : Index, last : Table,
         \* whether the entry applied last takes effect: the program runs its
         \* command, or else repeats the answer it gave before
         run : BOOLEAN]

Message == [tag : {"Snapshot"}, to : Server, at : Index, last : Table]
\* Apply: Raft's next committed entry. Ship: send the state to a server that
\* lags behind, or to this one, which saves it for after a restart.
LocalEvent == [tag : {"Apply"}, client : Client, serial : Serial]
         \cup [tag : {"Ship"}, to : Server]
         \cup [tag : {"Restart"}]
Event == LocalEvent \cup Message

InitNode(p) == [me |-> p, at |-> 0, last |-> [c \in Client |-> 0], run |-> FALSE]

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Apply" ->
         IF s.at = MaxIndex THEN Quiet(s)
         ELSE IF e.serial > s.last[e.client]
         THEN Quiet([s EXCEPT !.at = @ + 1, !.last[e.client] = e.serial, !.run = TRUE])
         ELSE Quiet([s EXCEPT !.at = @ + 1, !.run = FALSE])
    [] e.tag = "Ship" ->
         Send(s, [tag |-> "Snapshot", to |-> e.to, at |-> s.at, last |-> s.last])
    [] e.tag = "Snapshot" ->
         IF e.at > s.at
         THEN Quiet([s EXCEPT !.at = e.at, !.last = IF Buggy THEN @ ELSE e.last, !.run = FALSE])
         ELSE Quiet(s)
    [] e.tag = "Restart" -> Quiet(InitNode(s.me))
=============================================================================
