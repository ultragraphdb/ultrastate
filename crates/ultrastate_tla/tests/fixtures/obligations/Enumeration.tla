\* SPDX-License-Identifier: Apache-2.0
---- MODULE Enumeration ----
\* Each arm fails on one value only, at a place in the enumeration a skipped index or a
\* frozen digit misses.
EXTENDS Integers
Node == [x : 0..3, y : 0..1, t : (0..1) \X (0..1)]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Odd", "Fields", "Tuple"}] \cup [tag : {"Pair"}, a : 0..1, b : 0..1]
         \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Bad(s) == Quiet([s EXCEPT !.x = 9])
Step(s, e) ==
  CASE e.tag = "Odd" -> IF s.x = 1 THEN Bad(s) ELSE Quiet(s)
    [] e.tag = "Fields" -> IF s.x = 0 /\ s.y = 1 THEN Bad(s) ELSE Quiet(s)
    [] e.tag = "Tuple" -> IF s.t = <<0, 1>> THEN Bad(s) ELSE Quiet(s)
    [] e.tag = "Pair" -> IF e.a = 0 /\ e.b = 1 THEN Bad(s) ELSE Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
