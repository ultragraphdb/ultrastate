\* SPDX-License-Identifier: Apache-2.0
---- MODULE WideDomain ----
EXTENDS Integers
CONSTANT Max
Time == 0..Max
Node == [at : Time, on : BOOLEAN]
Message == [tag : {"M"}]
Event == [tag : {"E"}]
InitNode(p) == [at |-> Max, on |-> TRUE]
Step(s, e) ==
  CASE e.tag = "E" -> [node |-> [s EXCEPT !.on = FALSE], out |-> <<>>]
====
