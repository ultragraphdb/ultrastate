\* SPDX-License-Identifier: Apache-2.0
---- MODULE Built ----
\* A machine that keeps a negative value in a record no definition names.
EXTENDS Integers
Small == 0..2
Node == [n : Small]
Message == [tag : {"Moved"}]
Event == [tag : {"Move"}, by : Small]
InitNode == [n |-> 0]
Pair(s, by) == [before |-> s.n, change |-> s.n - by]
Step(s, e) ==
  CASE e.tag = "Move" ->
         LET p == Pair(s, e.by)
         IN IF p.change >= 0
            THEN [node |-> [s EXCEPT !.n = p.change], out |-> <<[tag |-> "Moved"]>>]
            ELSE [node |-> s, out |-> <<>>]
====
