\* SPDX-License-Identifier: Apache-2.0
---- MODULE Boxed ----
\* s placed whole in a record, then read through it.
EXTENDS Integers
Node == [x : 0..1, y : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Peek(r) == r.n.x
Step(s, e) ==
  CASE e.tag = "Go" -> IF Peek([n |-> s]) = 1 THEN Quiet([s EXCEPT !.y = 5]) ELSE Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
