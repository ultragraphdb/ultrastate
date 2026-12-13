\* SPDX-License-Identifier: Apache-2.0
---- MODULE Names ----
(* Names the printer must not let clash: locals named after helpers, after functions the
   definition calls, after the printer's own locals and after Rust keywords; a local named after
   the field binding of a CASE around it; a tag named after the bitset type; and functions and
   sets over equal domains written apart. Expected holds what Step makes of every pair. *)
EXTENDS Integers, FiniteSets, Sequences

Two == 0..1
Three == 0..2
Node == [n : 0..3, f : [0..1 -> 0..3], g : SUBSET (0..2)]
Message == [tag : {"Load"}, n : 0..3, a : 0..3, b : 0..3, m : 0..7]
             \cup [tag : {"Set", "Helpers", "Calls", "Keyword", "Temps", "Field", "Domains"},
                   l : 0..3]
Event == Message

InitNode(p) == [n |-> 0, f |-> [x \in Two |-> 0], g |-> {}]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]
W(x) == IF x = 0 THEN 1 ELSE IF x = 1 THEN 2 ELSE 4
Flag(b) == IF b THEN 1 ELSE 0

\* Parameters named after a function the body calls and after a keyword.
Wrap(s, quiet) == Quiet([s EXCEPT !.n = quiet])
Inc(match) == LET up == match + 1 IN IF up = 4 THEN 0 ELSE up
Twice(x) == 2 * x
\* Operators named after the printer's own locals of an EXCEPT.
R(x) == (x + 1) % 4
Old(x) == (x + 2) % 4
Slot(x) == (x + 3) % 4
\* A CASE inside an IF, whose field binding e_l the bound variable e_l must not shadow.
Val(s, e) == IF s.n = 3 THEN FALSE
             ELSE CASE e.tag = "Field" -> \E e_l \in 0..3 : e_l > e.l
                    [] OTHER -> FALSE

Step(s, e) ==
  CASE e.tag = "Load" ->
         Quiet([n |-> e.n, f |-> [x \in 0..1 |-> IF x = 0 THEN e.a ELSE e.b],
                g |-> {x \in 0..2 : (e.m \div W(x)) % 2 = 1}])
    [] e.tag = "Set" -> IF e.l = 3 THEN Send(s, [tag |-> "Set", l |-> 0])
                        ELSE Quiet([s EXCEPT !.g = @ \cup {e.l}])
    \* Bound variables named after helpers called in their scope.
    [] e.tag = "Helpers" ->
         Quiet([s EXCEPT !.n = (Flag(\E at \in 0..1 : s.f[at] = e.l)
                                + Flag(\E bit \in 0..2 : {bit} \subseteq s.g /\ bit = e.l)
                                + Flag(\E bits \in 0..2 : \E y \in s.g : y = bits /\ y = e.l)
                                + Flag(\E witness \in 0..3 :
                                         (CHOOSE x \in 0..3 : x >= witness) = e.l)
                                + Flag(\E narrow \in 0..3 :
                                         [s EXCEPT !.n = narrow] = s /\ narrow = e.l)
                                + Flag(\E card \in 0..3 : Cardinality(s.g) = card /\ card = e.l)
                               ) % 4])
    [] e.tag = "Calls" -> Wrap(s, Flag(\E twice \in 0..1 : Twice(twice) = e.l))
    [] e.tag = "Keyword" -> Quiet([s EXCEPT !.n = IF \E loop \in 0..1 : loop = e.l
                                                THEN Inc(e.l) ELSE 0])
    [] e.tag = "Temps" -> Quiet([s EXCEPT !.n = R(@), !.f[e.l % 2] = Slot(Old(@))])
    [] e.tag = "Field" -> Quiet([s EXCEPT !.n = IF Val(s, e) THEN 1 ELSE 2])
    \* Functions and sets over the domains of the field types, written apart.
    [] e.tag = "Domains" ->
         Quiet([s EXCEPT !.f = IF e.l > 1 THEN [x \in 0..1 |-> e.l]
                               ELSE IF e.l = 1 THEN [x \in Two |-> x] ELSE @,
                         !.g = IF e.l = 0 THEN {y \in 0..2 : y > s.n}
                               ELSE IF e.l = 1 THEN {y \in Three : y < s.n} ELSE @])

\* Every node Load makes, as i = n + 4 * a + 16 * b + 64 * m, and every other event, as
\* 4 * tag + l; Expected holds what Step makes of each pair.
St(i) == [n |-> i % 4, f |-> [x \in 0..1 |-> IF x = 0 THEN (i \div 4) % 4 ELSE (i \div 16) % 4],
          g |-> {x \in 0..2 : ((i \div 64) \div W(x)) % 2 = 1}]
Tags == <<"Set", "Helpers", "Calls", "Keyword", "Temps", "Field", "Domains">>
Ev(j) == [tag |-> Tags[(j \div 4) + 1], l |-> j % 4]
Outcome(o) == <<o.node.n, o.node.f[0], o.node.f[1], o.node.g, Len(o.out)>>
Expected == [k \in 0..(512 * 28 - 1) |-> Outcome(Step(St(k \div 28), Ev(k % 28)))]
====
