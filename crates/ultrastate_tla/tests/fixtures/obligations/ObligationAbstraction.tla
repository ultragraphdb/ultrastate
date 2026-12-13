\* SPDX-License-Identifier: Apache-2.0
---- MODULE ObligationAbstraction ----
\* One arm per outcome of the check, each checked alone.
EXTENDS Integers
Node == [x : 0..3, w : 0..3, flag : BOOLEAN, pair : (0..1) \X {"a", "b"},
         set : SUBSET (0..1), f : [0..1 -> 0..1]]
Message == [tag : {"Note"}, v : 0..3]
Event == [tag : {"Same", "Apart", "Burst", "Stray", "Bare", "Shrink", "Scalar", "Widen",
                 "Pair", "Flag", "Set", "Word", "Last"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
\* Two operators that read the same field: abstracted, they vary apart.
Low(s) == s.x
High(s) == s.x
\* Two operators over different fields.
Parity(s) == s.x % 2
Other(s) == s.w % 2
Step(s, e) ==
  CASE e.tag = "Same" ->
         IF Low(s) # High(s) THEN Quiet([s EXCEPT !.x = 9]) ELSE Quiet(s)
    [] e.tag = "Apart" ->
         IF s.flag /\ Parity(s) # Other(s) THEN Quiet([s EXCEPT !.w = 9]) ELSE Quiet(s)
    [] e.tag = "Burst" ->
         [node |-> s, out |-> <<[tag |-> "Note", v |-> 0], [tag |-> "Note", v |-> 1]>>]
    [] e.tag = "Stray" -> [node |-> s, out |-> <<[tag |-> "Note", v |-> 7]>>]
    [] e.tag = "Bare" -> s
    \* Each leaves Node in a different way.
    [] e.tag = "Shrink" -> Quiet([x |-> 0])
    [] e.tag = "Scalar" -> Quiet(1)
    [] e.tag = "Widen" -> Quiet([s EXCEPT !.f = [i \in 0..2 |-> 0]])
    [] e.tag = "Pair" -> Quiet([s EXCEPT !.pair = <<0>>])
    [] e.tag = "Flag" -> Quiet([s EXCEPT !.flag = 1])
    [] e.tag = "Set" -> Quiet([s EXCEPT !.set = {5}])
    [] e.tag = "Word" -> Quiet([s EXCEPT !.pair = <<0, "c">>])
    \* Fails on the last combination of results only: Low(s) = 3 and Other(s) = 1.
    [] e.tag = "Last" ->
         IF Low(s) = 3 /\ Other(s) = 1 THEN Quiet([s EXCEPT !.x = 9]) ELSE Quiet(s)
    [] e.tag = "Note" ->
         [node |-> [s EXCEPT !.f[e.v % 2] = 1 - @, !.set = @ \cup {0}],
          out |-> <<[tag |-> "Note", v |-> e.v]>>]
====
