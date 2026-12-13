\* SPDX-License-Identifier: Apache-2.0
---- MODULE Override ----
\* The configuration replaces Get by MyGet, which reads z: the arm reads z, not x.
EXTENDS Integers
Node == [x : 0..1, y : 0..1, z : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Get(t) == t.x
MyGet(t) == t.z
Step(s, e) ==
  CASE e.tag = "Go" -> IF Get(s) = 1 THEN Quiet([s EXCEPT !.y = 5]) ELSE Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
