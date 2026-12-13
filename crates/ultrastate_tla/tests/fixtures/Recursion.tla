\* SPDX-License-Identifier: Apache-2.0
---- MODULE Recursion ----
EXTENDS Integers
Node == [v : 0..2]
Message == [tag : {"Reset"}, to : 0..2]
Event == [tag : {"Inc"}] \cup Message
InitNode(p) == [v |-> 0]
RECURSIVE Down(_)
Down(n) == IF n = 0 THEN 0 ELSE Down(n - 1)
Step(s, e) ==
  CASE e.tag = "Inc" -> [node |-> [s EXCEPT !.v = (@ + 1) % 3], out |-> <<>>]
    [] e.tag = "Reset" -> [node |-> [v |-> Down(2)], out |-> <<>>]
====
