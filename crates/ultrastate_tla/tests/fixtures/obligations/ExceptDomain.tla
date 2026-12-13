\* SPDX-License-Identifier: Apache-2.0
---- MODULE ExceptDomain ----
\* EXCEPT at keys inside and outside the domain of the function or sequence it updates.
EXTENDS Integers, Sequences, BoundedSeq
Node == [q : BSeq(0..1, 2), f : [0..1 -> 0..1], w : BSeq(BSeq(0..1, 1), 1)]
Message == [tag : {"Note"}]
Event == [tag : {"SeqIn", "SeqOut", "FunOut", "Again", "Refill", "Fields", "Deep", "ViaOp"},
          i : 0..2]
         \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
First(s) == [s.q EXCEPT ![1] = 1]
Step(s, e) ==
  CASE e.tag = "SeqIn" ->
         IF e.i >= 1 /\ e.i <= Len(s.q) THEN Quiet([s EXCEPT !.q[e.i] = 1]) ELSE Quiet(s)
    [] e.tag = "SeqOut" -> Quiet([s EXCEPT !.q[e.i] = 1])
    [] e.tag = "FunOut" -> Quiet([s EXCEPT !.f[e.i] = 1])
    \* The second update's key leaves the domain of the item the first one empties, and
    \* enters the domain of the item the first one fills.
    [] e.tag = "Again" ->
         IF s.w # <<>> /\ s.w[1] # <<>> THEN Quiet([s EXCEPT !.w[1] = <<>>, !.w[1][1] = 0])
         ELSE Quiet(s)
    [] e.tag = "Refill" ->
         IF s.w # <<>> THEN Quiet([s EXCEPT !.w[1] = <<1>>, !.w[1][1] = 0]) ELSE Quiet(s)
    [] e.tag = "Fields" -> Quiet([s EXCEPT !.f[e.i % 2] = 1, !.q = <<>>, !.f[0] = @])
    [] e.tag = "Deep" ->
         IF s.w # <<>> /\ s.w[1] # <<>> THEN Quiet([s EXCEPT !.w[1][1] = 1 - @]) ELSE Quiet(s)
    [] e.tag = "ViaOp" -> IF s.q # <<>> THEN Quiet([s EXCEPT !.q = First(s)]) ELSE Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
