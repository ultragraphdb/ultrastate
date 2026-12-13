\* SPDX-License-Identifier: Apache-2.0
---- MODULE Choose ----
(* CHOOSE of the least or greatest element: each node field holds one CHOOSE over the set q
   the events build, or -1 when it has no witness. The greatest is a reverse scan over a domain
   without gaps whose greatest value bounds the conjunct, and a search otherwise. *)
EXTENDS Integers

Priest == 0..7
Slot == 0..3
Dom == 5..7
Gapped == {1, 3, 5}
SlotTop == 3

Node == [q : SUBSET Priest, slot : -1..7, top : -1..7, dom : -1..7, gapped : -1..7,
         short : -1..7, skip : -1..7, other : -1..7, same : -1..7, sub : -1..7,
         least : -1..7, ldom : -1..7]
Message == [tag : {"Add"}, p : Priest] \cup [tag : {"Ping"}]
Event == Message

\* Reverse scans: the conjunct's bound is the domain's greatest value, written or named.
GreatestSlot(q) ==
  IF \E y \in Slot : y \in q /\ \A z \in (y + 1)..3 : ~(z \in q)
  THEN CHOOSE y \in Slot : y \in q /\ \A z \in (y + 1)..3 : ~(z \in q) ELSE -1
GreatestTop(q) ==
  IF \E y \in Slot : y \in q /\ \A z \in (y + 1)..SlotTop : ~(z \in q)
  THEN CHOOSE y \in Slot : y \in q /\ \A z \in (y + 1)..SlotTop : ~(z \in q) ELSE -1
GreatestDom(q) ==
  IF \E y \in Dom : y \in q /\ \A z \in (y + 1)..7 : ~(z \in q)
  THEN CHOOSE y \in Dom : y \in q /\ \A z \in (y + 1)..7 : ~(z \in q) ELSE -1

\* Searches: a domain with gaps, a bound short of the greatest value, a conjunct from y + 2, a
\* conjunct over another predicate, a conjunct that reads y, a bitset domain.
GreatestGapped(q) ==
  IF \E y \in Gapped : y \in q /\ \A z \in (y + 1)..5 : ~(z \in q)
  THEN CHOOSE y \in Gapped : y \in q /\ \A z \in (y + 1)..5 : ~(z \in q) ELSE -1
GreatestShort(q) ==
  IF \E y \in Slot : y \in q /\ \A z \in (y + 1)..2 : ~(z \in q)
  THEN CHOOSE y \in Slot : y \in q /\ \A z \in (y + 1)..2 : ~(z \in q) ELSE -1
GreatestSkip(q) ==
  IF \E y \in Slot : y \in q /\ \A z \in (y + 2)..3 : ~(z \in q)
  THEN CHOOSE y \in Slot : y \in q /\ \A z \in (y + 2)..3 : ~(z \in q) ELSE -1
GreatestOther(q) ==
  IF \E y \in Slot : y \in q /\ \A z \in (y + 1)..3 : ~(z + 1 \in q)
  THEN CHOOSE y \in Slot : y \in q /\ \A z \in (y + 1)..3 : ~(z + 1 \in q) ELSE -1
GreatestSame(q) ==
  IF \E y \in Slot : y \in q /\ y <= y /\ \A z \in (y + 1)..3 : ~(z \in q /\ z <= y)
  THEN CHOOSE y \in Slot : y \in q /\ y <= y /\ \A z \in (y + 1)..3 : ~(z \in q /\ z <= y)
  ELSE -1
GreatestSub(q) ==
  IF \E y \in q : y \in q /\ \A z \in (y + 1)..7 : ~(z \in q)
  THEN CHOOSE y \in q : y \in q /\ \A z \in (y + 1)..7 : ~(z \in q) ELSE -1

\* The least: a forward scan over a domain of 0..n, a search over one that starts above 0.
LeastSlot(q) ==
  IF \E y \in Slot : y \in q /\ \A z \in 0..(y - 1) : ~(z \in q)
  THEN CHOOSE y \in Slot : y \in q /\ \A z \in 0..(y - 1) : ~(z \in q) ELSE -1
LeastDom(q) ==
  IF \E y \in Dom : y \in q /\ \A z \in 0..(y - 1) : ~(z \in q)
  THEN CHOOSE y \in Dom : y \in q /\ \A z \in 0..(y - 1) : ~(z \in q) ELSE -1

InitNode(p) == [q |-> {}, slot |-> -1, top |-> -1, dom |-> -1, gapped |-> -1, short |-> -1,
                skip |-> -1, other |-> -1, same |-> -1, sub |-> -1, least |-> -1, ldom |-> -1]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Add" ->
         LET q == s.q \cup {e.p}
         IN  Quiet([s EXCEPT !.q = q, !.slot = GreatestSlot(q), !.top = GreatestTop(q),
                             !.dom = GreatestDom(q), !.gapped = GreatestGapped(q),
                             !.short = GreatestShort(q), !.skip = GreatestSkip(q),
                             !.other = GreatestOther(q), !.same = GreatestSame(q),
                             !.sub = GreatestSub(q), !.least = LeastSlot(q),
                             !.ldom = LeastDom(q)])
    [] e.tag = "Ping" -> Send(s, [tag |-> "Ping"])

\* Every CHOOSE over the set m encodes, bit p for the element p, for every m but the empty set.
Pow2 == <<1, 2, 4, 8, 16, 32, 64, 128>>
Q(m) == {p \in Priest : (m \div Pow2[p + 1]) % 2 = 1}
Expected == [m \in 1..255 |-> <<GreatestSlot(Q(m)), GreatestTop(Q(m)), GreatestDom(Q(m)),
                                GreatestGapped(Q(m)), GreatestShort(Q(m)), GreatestSkip(Q(m)),
                                GreatestOther(Q(m)), GreatestSame(Q(m)), GreatestSub(Q(m)),
                                LeastSlot(Q(m)), LeastDom(Q(m))>>]
====
