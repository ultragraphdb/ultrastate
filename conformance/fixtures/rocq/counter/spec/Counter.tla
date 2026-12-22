------------------------------- MODULE Counter -------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A server that counts to Max and, once there, tells others. It keeps the *)
(* first of which it hears.                                                *)
(***************************************************************************)
EXTENDS Integers

CONSTANTS N,   \* the number of servers
          Max  \* where a server stops counting

Server == 0..(N - 1)
Nil == -1

Node == [me : Server, count : 0..Max, heard : Server \cup {Nil}]

Message == [tag : {"Full"}, to : Server, from : Server]
LocalEvent == [tag : {"Tick"}] \cup [tag : {"Tell"}, server : Server]
Event == LocalEvent \cup Message

InitNode(p) == [me |-> p, count |-> 0, heard |-> Nil]

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Tick" ->
         IF s.count < Max THEN Quiet([s EXCEPT !.count = @ + 1]) ELSE Quiet(s)
    [] e.tag = "Tell" ->
         IF s.count = Max
         THEN Send(s, [tag |-> "Full", to |-> e.server, from |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Full" ->
         IF s.heard = Nil THEN Quiet([s EXCEPT !.heard = e.from]) ELSE Quiet(s)
=============================================================================
