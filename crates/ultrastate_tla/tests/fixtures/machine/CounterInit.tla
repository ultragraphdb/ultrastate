\* SPDX-License-Identifier: Apache-2.0
---- MODULE CounterInit ----
EXTENDS Integers
CONSTANT Max
Node == [n : 0..Max]
Message == [tag : {"Full"}]
Event == [tag : {"Add", "Reset"}]
InitNode == [n |-> 0]
Init == InitNode
Step(s, e) ==
  CASE e.tag = "Add" /\ s.n < Max -> [node |-> [s EXCEPT !.n = @ + 1], out |-> <<>>]
    [] e.tag = "Add" /\ s.n = Max -> [node |-> s, out |-> <<[tag |-> "Full"]>>]
    [] e.tag = "Reset" -> [node |-> [s EXCEPT !.n = 0], out |-> <<>>]
====
