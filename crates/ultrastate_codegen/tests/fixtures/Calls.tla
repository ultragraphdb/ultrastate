\* SPDX-License-Identifier: Apache-2.0
---- MODULE Calls ----
(* Operator calls: an operator called with arguments outside the integers it was printed for,
   and with sequences of another struct; IF and CASE branches typed by a later branch; locals
   named after operator functions; and events forwarded as messages. Expected holds what Step
   makes of every node and event. *)
EXTENDS Integers, FiniteSets, Sequences, BoundedSeq

Node == [q : BSeq(0..3, 2), r : BSeq(0..3, 1), v : 0..7]
Message == [tag : {"Nop"}] \cup [tag : {"Echo"}, l : 0..3]
Event == [tag : {"Load"}, n : 0..20, m : 0..4, v : 0..7] \cup Message
         \cup [tag : {"Wide", "Count", "Lens", "Else", "Arm", "Name", "Want"}, l : 0..3]
NodeOut == [node : Node, out : BSeq(Message, 1)]

InitNode(p) == [q |-> <<>>, r |-> <<>>, v |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]
Q(n) == IF n = 0 THEN <<>> ELSE IF n <= 4 THEN <<n - 1>> ELSE <<(n - 5) % 4, (n - 5) \div 4>>
R(m) == IF m = 0 THEN <<>> ELSE <<m - 1>>
\* The same code for every range of x.
Sq(x) == x * x - x
\* The same code for every range of k, whose widest the bitset type holds.
Count(k) == Cardinality({y \in 0..k : y % 2 = 0})
Len1(q) == Len(q) + 1
\* THEN branches that alone fix no type.
Pick(q, l) == IF l = 3 THEN <<l, l>> ELSE IF l = 2 THEN <<>> ELSE q
\* First arms that alone fix no type, of a function's CASE and of one inside an IF.
Mk(m, q) == CASE m.tag = "Arm" -> <<m.l, m.l>>
              [] OTHER -> q
Mk2(m, q) == IF q = <<>> THEN (CASE m.tag = "Arm" -> <<m.l, 1>> [] OTHER -> q) ELSE q
Pair(a, b) == <<a, b>>
Has(q, l) == \E pair_int_seq2 \in 0..3 : Pair(pair_int_seq2, l) = q

Step(s, e) ==
  CASE e.tag = "Load" -> Quiet([q |-> Q(e.n), r |-> R(e.m), v |-> e.v])
    \* Sq for 0..3 first, then for 100..3100.
    [] e.tag = "Wide" -> Quiet([s EXCEPT !.v = (Sq(e.l) + Sq(e.l * 1000 + 100)) % 8])
    [] e.tag = "Count" ->
         Quiet([s EXCEPT !.v = (Count(e.l) + Count(e.l + 30) + Count(e.l + 40)) % 8])
    [] e.tag = "Lens" -> Quiet([s EXCEPT !.v = Len1(s.q) + Len1(s.r)])
    [] e.tag = "Else" ->
         Quiet([s EXCEPT !.v = Len(Pick(s.q, e.l)) + Len(IF e.l = 0 THEN <<e.l, e.l>> ELSE s.q)])
    [] e.tag = "Arm" -> Quiet([s EXCEPT !.v = Len(Mk(e, s.q)) + Len(Mk2(e, s.q))])
    \* Locals named as the function of Pair for IntSeq2, printed after the local, in Has and in
    \* the arm, and as the second function of Len1.
    [] e.tag = "Name" ->
         Quiet([s EXCEPT !.v = IF \E pair_int_seq2 \in 0..3 : Pair(pair_int_seq2, e.l) = s.q
                               THEN 1
                               ELSE IF Has(s.q, 3 - e.l) THEN 3
                               ELSE IF \E len1_2 \in 0..1 : Len1(s.r) + len1_2 = e.l
                               THEN 2 ELSE 0])
    \* A definition with a parameter whose calls expect different sequences: inlined.
    [] e.tag = "Want" ->
         LET one(x) == <<x>>
         IN  Quiet([s EXCEPT !.q = one(e.l), !.r = one(1)])
    \* The event received, forwarded: as the arm's variant, and through Send, whose instance
    \* for an Event narrows it to a Message; and a message built from it.
    [] e.tag = "Nop" -> [node |-> s, out |-> <<e>>]
    [] e.tag = "Echo" ->
         IF e.l > 1 THEN Send(s, e) ELSE Send([s EXCEPT !.v = e.l], [tag |-> "Echo", l |-> e.l + 1])

\* Every node Load makes, as i = n + 21 * (m + 5 * v), and every other event, as 4 * tag + l,
\* then Nop.
St(i) == Step(InitNode(0), [tag |-> "Load", n |-> i % 21, m |-> (i \div 21) % 5,
                            v |-> i \div 105]).node
Tags == <<"Wide", "Count", "Lens", "Else", "Arm", "Name", "Want", "Echo">>
Ev(j) == IF j = 32 THEN [tag |-> "Nop"] ELSE [tag |-> Tags[(j \div 4) + 1], l |-> j % 4]
\* The message sent: none -1, Nop 9, Echo its l.
Sent(o) == IF Len(o.out) = 0 THEN -1 ELSE IF o.out[1].tag = "Nop" THEN 9 ELSE o.out[1].l
Outcome(o) == <<o.node.q, o.node.r, o.node.v, Len(o.out), Sent(o)>>
Expected == [k \in 0..(840 * 33 - 1) |-> Outcome(Step(St(k \div 33), Ev(k % 33)))]
====
