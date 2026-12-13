\* SPDX-License-Identifier: Apache-2.0
---- MODULE DuplicateTagReferenced ----
EXTENDS Integers
Node == [v : 0..2]
Message == [tag : {"Reset"}, to : 0..2]
Event == [tag : {"Inc"}] \cup Message \cup [tag : {"Reset"}]
InitNode(p) == [v |-> 0]
Step(s, e) ==
  CASE e.tag = "Inc" -> [node |-> [s EXCEPT !.v = (@ + 1) % 3], out |-> <<>>]
    [] e.tag = "Reset" -> [node |-> [v |-> 0], out |-> <<>>]
====
