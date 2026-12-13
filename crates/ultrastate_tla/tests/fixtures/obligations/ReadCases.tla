\* SPDX-License-Identifier: Apache-2.0
---- MODULE ReadCases ----
\* One arm per way an arm reads, or does not read, a field of s.
EXTENDS Integers
NoSlot == [got |-> FALSE, n |-> 0]
Slot == {NoSlot} \cup [got : {TRUE}, n : 0..1]
Node == [f : [1..2 -> 0..1], r : [a : 0..1, b : 0..1], v : Slot, t : (0..1) \X (0..1),
         g : [1..2 -> [a : 0..1, b : 0..1]], x : 0..1, y : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"PartFunction", "PartRecord", "PartSentinel", "PartTuple", "Deep", "At",
                 "PlacedInUpdate", "Boxed", "Tupled", "Through", "FunctionDef", "Constant",
                 "BoxedUpdate", "Copy"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Keep(t) == t
Peek(r) == r.n.x
Seven == 7
Step(s, e) ==
  CASE e.tag = "PartFunction" -> Quiet([s EXCEPT !.f[1] = 0])
    [] e.tag = "PartRecord" -> Quiet([s EXCEPT !.r.a = 0])
    [] e.tag = "PartSentinel" -> Quiet([s EXCEPT !.v.n = 0])
    [] e.tag = "PartTuple" -> Quiet([s EXCEPT !.t[1] = 0])
    [] e.tag = "Deep" -> Quiet([s EXCEPT !.g[1].a = 0])
    [] e.tag = "At" -> Quiet([s EXCEPT !.x = 1 - @])
    [] e.tag = "PlacedInUpdate" -> Quiet([s EXCEPT !.y = s])
    [] e.tag = "Boxed" -> IF Peek([n |-> s]) = 1 THEN Quiet(s) ELSE Quiet(s)
    [] e.tag = "Tupled" -> IF <<s>>[1].x = 1 THEN Quiet(s) ELSE Quiet(s)
    [] e.tag = "Through" -> Quiet(Keep(s))
    [] e.tag = "FunctionDef" ->
         LET h[i \in 0..1] == s.x + i IN IF h[0] = 1 THEN Quiet(s) ELSE Quiet(s)
    [] e.tag = "Constant" -> IF Seven = 7 THEN Quiet(s) ELSE Quiet(s)
    [] e.tag = "BoxedUpdate" -> [[node |-> s, out |-> <<>>] EXCEPT !.node.x = 0]
    [] e.tag = "Copy" -> Quiet([s EXCEPT !.y = s.x])
    [] e.tag = "Note" -> Quiet(s)
====
