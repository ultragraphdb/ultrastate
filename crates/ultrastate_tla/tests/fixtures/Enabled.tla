\* SPDX-License-Identifier: Apache-2.0
---- MODULE Enabled ----
EXTENDS Integers
Node == [v : 0..2]
Message == [tag : {"Reset"}, to : 0..2]
Event == [tag : {"Inc"}] \cup Message
InitNode(p) == [v |-> 0]
VARIABLE x
Step(s, e) ==
  CASE e.tag = "Inc" -> [node |-> [s EXCEPT !.v = (@ + 1) % 3], out |-> <<>>]
    [] ENABLED (x' = 0) /\ e.tag = "Reset" -> [node |-> [v |-> 0], out |-> <<>>]
====
