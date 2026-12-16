\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE SetsNode ----
(* Sets a step builds and does not store: their elements may lie outside the sets of Node. *)
EXTENDS Integers, FiniteSets, Sequences
Id == 0..1
Val == 0..1
Node == [me : Id, acc : SUBSET Val, q : SUBSET Val, h : SUBSET (Val \X Val), n : 0..2]
Message == [tag : {"Ping"}, to : Id]
LocalEvent == [tag : {"Put", "Keep", "Union", "Literal"}, k : Val]
              \cup [tag : {"Order", "Field", "Anon", "Pairs", "Same", "Local", "Paren"}]
Event == LocalEvent \cup Message
InitNode(p) == [me |-> p, acc |-> {}, q |-> {}, h |-> {}, n |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
\* The node of `s`, its other fields as they were at first, and whether `b`.
Flag(s, b) == Quiet([InitNode(s.me) EXCEPT !.acc = s.acc, !.n = IF b THEN 1 ELSE 2])
\* A parameter and a bound variable that take the names of a fold's locals.
Keep(acc, t) == {IF x \in acc THEN x ELSE 0 : x \in t}
Shift(t) == {(acc + 1) % 2 : acc \in t}
Inc(t) == {y + 1 : y \in t}
Next1(t) == {x + 1 : x \in t}
OfAcc(r) == Inc(r.acc)
High(t) == {x + 6 : x \in t}
OfQ(r) == Inc(r.q)
Step(s, e) ==
  CASE e.tag = "Put" ->
         [node |-> [InitNode(s.me) EXCEPT !.acc = {e.k} \cup {x \in s.acc : x # e.k}],
          out |-> <<[tag |-> "Ping", to |-> 1 - s.me]>>]
    [] e.tag = "Keep" -> Quiet([s EXCEPT !.q = Keep(s.acc, {e.k, 1}) \cup Shift(s.acc), !.n = 0])
    \* A union wider than its first set.
    [] e.tag = "Union" -> Flag(s, 8 \in Inc(s.acc \cup High(s.acc)) /\ e.k = 0)
    \* A LET set written out, wider than its first element.
    [] e.tag = "Literal" ->
         LET t == s.acc \cup {e.k + 6} IN Flag(s, \E y \in t : 8 \in {y + 1})
    \* An operator called with a narrow set first.
    [] e.tag = "Order" -> Flag(s, 0 \in Next1(s.acc) \/ 8 \in Next1(High(s.acc)))
    \* A field that holds a wider set within the step.
    [] e.tag = "Field" ->
         LET t == [s EXCEPT !.acc = High(@)] IN Flag(s, 8 \in OfAcc(t) \/ 3 \in OfAcc(s))
    \* Records no definition names: the third holds a set the first does not.
    [] e.tag = "Anon" ->
         Flag(s, \/ 3 \in OfQ([q |-> s.acc, z |-> 1])
                 \/ 9 \in [q |-> {x + 14 : x \in s.acc}, z |-> 2].q
                 \/ 16 \in OfQ([q |-> {x + 14 : x \in s.acc}, z |-> 2]))
    \* Pairs whose range holds one outside Val \X Val, stored; none is.
    [] e.tag = "Pairs" ->
         Quiet([InitNode(s.me) EXCEPT !.acc = s.acc,
                                      !.h = {<<x, IF x > 0 THEN x - 1 ELSE 0>> : x \in s.acc}])
    \* Pairs inside Val \X Val, compared.
    [] e.tag = "Same" -> Flag(s, s.h = {<<x, 0>> : x \in s.acc})
    \* A LET used in set maps.
    [] e.tag = "Local" ->
         LET m == Cardinality(Inc(s.acc))
         IN  Quiet([s EXCEPT !.q = {(x + m) % 2 : x \in s.acc} \cup {(x * m) % 2 : x \in Val},
                             !.n = m])
    \* Bounds in parentheses.
    [] e.tag = "Paren" ->
         Flag(s, \E x \in ((s.acc) \cup {0}) : \A y \in (s.q) : x = y)
    [] e.tag = "Ping" -> Quiet([s EXCEPT !.q = {}, !.h = {}, !.n = 0])
====
