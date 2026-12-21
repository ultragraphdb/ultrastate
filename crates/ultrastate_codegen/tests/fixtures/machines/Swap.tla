\* SPDX-License-Identifier: Apache-2.0
-------------------------------- MODULE Swap --------------------------------
\* A machine whose updates read fields that they also write, for the step in place: the values of
\* an EXCEPT are those of the node before it.
EXTENDS Integers

CONSTANTS Max

Val == 0..Max
Key == 0..1
Pair == [lo : Val, hi : Val]

Node == [a : Val, b : Val, on : BOOLEAN, m : [Key -> Val], p : [Key -> Pair]]
Message == [tag : {"Told"}, v : Val]
LocalEvent ==
  [tag : {"Swap"}] \cup [tag : {"Turn"}, k : Key] \cup [tag : {"Sum"}] \cup [tag : {"Cap"}, v : Val]
    \cup [tag : {"Told"}, v : Val] \cup [tag : {"Pick"}, k : Key] \cup [tag : {"Whole"}]
    \cup [tag : {"Same"}]
Event == LocalEvent

InitNode ==
  [a |-> 0, b |-> Max, on |-> FALSE, m |-> [k \in Key |-> k],
   p |-> [k \in Key |-> [lo |-> 0, hi |-> k]]]

Quiet(s) == [node |-> s, out |-> <<>>]
Tell(s, v) == [node |-> s, out |-> <<[tag |-> "Told", v |-> v]>>]
Least(s) == IF s.a < s.b THEN s.a ELSE s.b
Up(x) == IF x < Max THEN x + 1 ELSE x
Clear(s) == [s EXCEPT !.a = 0, !.b = 0]

Step(s, e) ==
  CASE e.tag = "Swap" -> Quiet([s EXCEPT !.a = s.b, !.b = s.a])
    [] e.tag = "Turn" ->
         Tell([s EXCEPT !.m[e.k] = s.m[1 - e.k], !.m[1 - e.k] = s.m[e.k]], s.m[e.k])
    [] e.tag = "Sum" -> Tell([s EXCEPT !.a = Up(@), !.b = Least(s), !.on = Least(s) = 0], Least(s))
    [] e.tag = "Cap" ->
         LET c == IF s.b < e.v THEN s.b ELSE e.v
         IN IF s.on THEN Tell([s EXCEPT !.a = c], c) ELSE Quiet(s)
    [] e.tag = "Told" ->
         Quiet(IF e.v = s.a
               THEN IF s.on THEN [s EXCEPT !.b = e.v] ELSE [s EXCEPT !.on = TRUE]
               ELSE [s EXCEPT !.a = e.v, !.p[0].lo = s.a])
    [] e.tag = "Pick" ->
         Quiet([s EXCEPT !.p[e.k].lo = Up(@), !.p[e.k].hi = s.p[e.k].lo,
                         !.m[e.k] = Up(s.p[e.k].lo)])
    [] e.tag = "Whole" ->
         LET t == Clear(s) IN IF s.on THEN Tell(t, s.a) ELSE Tell([t EXCEPT !.a = s.b], t.b)
    [] e.tag = "Same" -> IF s.on THEN Quiet(s) ELSE [node |-> [s EXCEPT !.a = s.b], out |-> <<>>]
=============================================================================
