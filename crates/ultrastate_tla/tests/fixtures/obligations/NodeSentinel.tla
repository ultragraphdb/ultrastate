\* SPDX-License-Identifier: Apache-2.0
---- MODULE NodeSentinel ----
\* A sentinel on Node itself: a node is a record of Node's fields, so it is refused.
EXTENDS Integers
NoNode == [x |-> 5, y |-> 0]
Node == {NoNode} \cup [x : 0..1, y : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Go" -> IF s.x = 5 THEN Quiet([s EXCEPT !.y = 7]) ELSE Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
