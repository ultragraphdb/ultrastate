\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqExcept ----
(* EXCEPT on sequences, and sequences of sequences and of functions: an item updated, an item
   of an item, an entry of an item, and an item in a record. Each update's index is guarded to
   1..Len, so the obligations hold. Expected holds what Step makes of every node and event. *)
EXTENDS Integers, Sequences, BoundedSeq

Holder == [q : BSeq(0..1, 1)]
Node == [q : BSeq(0..1, 2), w : BSeq(BSeq(0..1, 1), 2), a : BSeq([0..1 -> 0..1], 1), r : Holder]
Message == [tag : {"Nop"}]
Event == [tag : {"Load"}, n : 0..1364] \cup Message
         \cup [tag : {"SetQ", "AddQ", "Both", "Deep", "Inner", "Fun", "Rec", "Push", "Read"},
               i : 0..2, v : 0..1]
NodeOut == [node : Node, out : BSeq(Message, 1)]

InitNode(p) == [q |-> <<>>, w |-> <<>>, a |-> <<>>, r |-> [q |-> <<>>]]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Load" ->
         LET In(n) == IF n = 0 THEN <<>> ELSE <<n - 1>>
             Q(n) == IF n = 0 THEN <<>>
                     ELSE IF n <= 2 THEN <<n - 1>>
                     ELSE <<(n - 3) % 2, (n - 3) \div 2>>
             W(n) == IF n = 0 THEN <<>>
                     ELSE IF n <= 3 THEN <<In(n - 1)>>
                     ELSE <<In((n - 4) % 3), In((n - 4) \div 3)>>
             m == (e.n \div 91) % 5
         IN Quiet([s EXCEPT !.q = Q(e.n % 7), !.w = W((e.n \div 7) % 13),
                            !.a = IF m = 0 THEN <<>>
                                  ELSE <<[x \in 0..1 |-> IF x = 0 THEN (m - 1) % 2 ELSE (m - 1) \div 2]>>,
                            !.r = [q |-> In(e.n \div 455)]])
    [] e.tag = "SetQ" ->
         IF e.i >= 1 /\ e.i <= Len(s.q) THEN Quiet([s EXCEPT !.q[e.i] = e.v]) ELSE Quiet(s)
    [] e.tag = "AddQ" ->
         IF e.i >= 1 /\ e.i <= Len(s.q) THEN Quiet([s EXCEPT !.q[e.i] = (@ + e.v) % 2])
         ELSE Quiet(s)
    [] e.tag = "Both" ->
         IF Len(s.q) = 2 THEN Quiet([s EXCEPT !.q[1] = s.q[2], !.q[2] = (s.q[1] + e.v) % 2])
         ELSE Quiet(s)
    [] e.tag = "Deep" ->
         IF e.i >= 1 /\ e.i <= Len(s.w) /\ Len(s.w[e.i]) = 1 THEN Quiet([s EXCEPT !.w[e.i][1] = e.v])
         ELSE Quiet(s)
    [] e.tag = "Inner" ->
         IF e.i >= 1 /\ e.i <= Len(s.w)
         THEN Quiet([s EXCEPT !.w[e.i] = IF @ = <<>> THEN Append(@, e.v) ELSE Tail(@)])
         ELSE Quiet(s)
    [] e.tag = "Fun" ->
         IF s.a # <<>> THEN Quiet([s EXCEPT !.a[1][e.i % 2] = e.v]) ELSE Quiet(s)
    [] e.tag = "Rec" ->
         IF e.i >= 1 /\ e.i <= Len(s.r.q) THEN Quiet([s EXCEPT !.r.q[e.i] = 1 - @]) ELSE Quiet(s)
    [] e.tag = "Push" ->
         Quiet([s EXCEPT !.w = IF Len(@) < 2 THEN Append(@, <<e.v>>) ELSE Tail(@),
                         !.a = IF @ = <<>> THEN <<[x \in 0..1 |-> (x + e.v) % 2]>> ELSE <<>>])
    [] e.tag = "Read" ->
         Quiet([s EXCEPT !.q = IF s.w # <<>> /\ s.w[1] # <<>> THEN <<s.w[1][1]>> ELSE <<>>,
                         !.r.q = IF s.a # <<>> THEN <<Head(s.a)[e.i % 2]>> ELSE <<>>])
    [] e.tag = "Nop" -> [node |-> s, out |-> <<[tag |-> "Nop"]>>]

\* Every node Load makes, and every edit event, as 6 per tag: i = j % 3, v = (j \div 3) % 2.
St(k) == Step(InitNode(0), [tag |-> "Load", n |-> k]).node
Tags == <<"SetQ", "AddQ", "Both", "Deep", "Inner", "Fun", "Rec", "Push", "Read">>
Ev(j) == [tag |-> Tags[(j \div 6) + 1], i |-> j % 3, v |-> (j \div 3) % 2]
Fn(f) == <<f[0], f[1]>>
Outcome(o) == <<o.node.q, o.node.w, [k \in 1..Len(o.node.a) |-> Fn(o.node.a[k])], o.node.r.q>>
Expected == [k \in 0..(1365 * 54 - 1) |-> Outcome(Step(St(k \div 54), Ev(k % 54)))]
====
