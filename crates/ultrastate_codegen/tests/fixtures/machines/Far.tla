\* SPDX-License-Identifier: Apache-2.0
---- MODULE Far ----
\* A machine whose sum passes i32, which --unsigned computes, and i64 when `Times` is 5.
EXTENDS Integers
CONSTANT Times
Big == 0..2000000000
Node == [n : Big]
Message == [tag : {"Far"}]
Event == [tag : {"Add"}, by : Big]
InitNode == [n |-> 0]
Square(x) == x * x * Times
Step(s, e) ==
  CASE e.tag = "Add" ->
         IF Square(s.n) > e.by
         THEN [node |-> s, out |-> <<[tag |-> "Far"]>>]
         ELSE [node |-> [s EXCEPT !.n = e.by], out |-> <<>>]
====
