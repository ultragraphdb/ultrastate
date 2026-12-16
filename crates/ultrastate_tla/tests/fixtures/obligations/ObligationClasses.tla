\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE ObligationClasses ----
\* Arms whose calls the obligations abstract: what each keeps of the node, and a field of each
\* kind of type.
EXTENDS Integers
None == [got |-> FALSE, v |-> 1]
Slot == {None} \cup [got : {TRUE}, v : 0..1]
Node == [x : 0..3, w : 0..3, one : {7}, flag : BOOLEAN, f : [0..1 -> Slot],
         pair : (0..2) \X {"a", "b"}, set : SUBSET (0..1)]
Message == [tag : {"Note"}, v : 0..3]
Event == [tag : {"Free", "Shared", "Part", "Leak", "Joint"}, d : 0..1] \cup Message
InitNode(p) == [x |-> 0, w |-> 0, one |-> 7, flag |-> FALSE, f |-> [i \in 0..1 |-> None],
                pair |-> <<0, "a">>, set |-> {}]
Quiet(s) == [node |-> s, out |-> <<>>]
Parity(s) == s.x % 2
Step(s, e) ==
  \* Reads flag outside the call, writes w, and keeps the rest, x among it.
  CASE e.tag = "Free" ->
         IF s.flag THEN Quiet([s EXCEPT !.w = Parity(s) + e.d]) ELSE Quiet(s)
  \* Reads x in the call and outside it.
    [] e.tag = "Shared" ->
         [node |-> [s EXCEPT !.w = IF Parity(s) = 1 THEN s.x ELSE 0],
          out |-> <<[tag |-> "Note", v |-> s.x]>>]
  \* Keeps a part of f alone.
    [] e.tag = "Part" ->
         IF Parity(s) = e.d THEN Quiet([s EXCEPT !.f[0] = None]) ELSE Quiet(s)
    [] e.tag = "Joint" -> Quiet([s EXCEPT !.flag = TRUE])
    [] e.tag = "Leak" -> Quiet([s EXCEPT !.x = 3 - Parity(s)])
    [] e.tag = "Note" -> Quiet(s)
====
