\* SPDX-License-Identifier: Apache-2.0
---- MODULE FrameReads ----
\* Operators that read more of Step's frame than s, and one that fails where its arm never
\* calls it.
EXTENDS Integers
Node == [x : -1..3, f : [0..3 -> 0..3], y : 0..3]
Message == [tag : {"Note"}, v : 0..3]
Event == [tag : {"UsesE"}, k : 0..3] \cup [tag : {"UsesBound", "Guarded", "Unguarded"}]
         \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
\* Fails on x = -1.
Get(s) == s.f[s.x]
Step(s, e) ==
  LET Off(t) == t.x + e.k
  IN
  CASE e.tag = "UsesE" -> IF Off(s) > 5 THEN Quiet([s EXCEPT !.x = 9]) ELSE Quiet(s)
    [] e.tag = "UsesBound" ->
         IF \E i \in 2..3 : LET Plus(t) == t.x + i IN Plus(s) > 5
         THEN Quiet([s EXCEPT !.x = 9]) ELSE Quiet(s)
    [] e.tag = "Guarded" ->
         IF s.x # -1 /\ Get(s) + s.y > 6 THEN Quiet([s EXCEPT !.x = 9]) ELSE Quiet(s)
    [] e.tag = "Unguarded" ->
         IF Get(s) + s.y > 6 THEN Quiet([s EXCEPT !.x = 9]) ELSE Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
