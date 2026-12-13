\* SPDX-License-Identifier: Apache-2.0
---- MODULE Bounds ----
(* Sets whose greatest value is 8, one past a u8; set filters over a range and over a bitset;
   membership in a set literal; quantifiers over sets; a definition whose constant name an unnamed
   set would take. *)
EXTENDS Integers, FiniteSets

Priest == 1..8
Dom == 5..7

Node == [votes : SUBSET Priest, seen : SUBSET (0..3), n : 0..12, b : BOOLEAN]
Message == [tag : {"Vote"}, p : Priest] \cup [tag : {"Probe"}, l : 0..7]
Event == Message

InitNode(p) == [votes |-> {}, seen |-> {}, n |-> 0, b |-> FALSE]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

InDom(l) == \E y \in Dom : y = l

Step(s, e) ==
  CASE e.tag = "Vote" ->
         IF e.p = 1 THEN Send(s, [tag |-> "Probe", l |-> 0])
         ELSE Quiet([s EXCEPT !.votes = @ \cup {e.p},
                              !.n = Cardinality(s.votes \cup {e.p}),
                              !.b = \A q \in s.votes \cup {e.p} : q >= 2])
    [] e.tag = "Probe" ->
         Quiet([s EXCEPT !.seen = @ \cup {Cardinality(s.seen)},
                         !.n = Cardinality({y \in 2..8 : y >= e.l})
                               + Cardinality({y \in s.seen : y > 1}),
                         !.b = InDom(e.l) \/ e.l \in {3, 8} \/ \E q \in s.votes : q = 8])

\* Definitions the tests print on their own; Step does not reach them.
CardSeen(s) == Cardinality(s.seen)
Gapped == {1, 3, 5}
Slot == 0..3
LeastGapped(q) == CHOOSE y \in Gapped : y \in q /\ \A z \in 0..(y - 1) : ~(z \in q)
LeastSlot(q) == CHOOSE y \in Slot : y \in q /\ \A z \in 0..(y - 1) : ~(z \in q)

\* The events the tests apply, and what Step makes of them from two states.
Probes == <<[tag |-> "Vote", p |-> 8], [tag |-> "Vote", p |-> 3], [tag |-> "Vote", p |-> 1],
            [tag |-> "Probe", l |-> 0], [tag |-> "Probe", l |-> 3], [tag |-> "Probe", l |-> 6],
            [tag |-> "Probe", l |-> 7]>>
Outcome(o) == <<o.node.votes, o.node.seen, o.node.n, o.node.b, o.out # <<>>>>
Prepared == Step(Step(Step(Step(InitNode(0), Probes[1]).node, [tag |-> "Probe", l |-> 2]).node,
                      [tag |-> "Probe", l |-> 2]).node, [tag |-> "Probe", l |-> 2]).node
Fresh == [i \in 1..7 |-> Outcome(Step(InitNode(0), Probes[i]))]
Later == [i \in 1..7 |-> Outcome(Step(Prepared, Probes[i]))]
====
