\* SPDX-License-Identifier: Apache-2.0
---- MODULE Queue ----
\* A machine whose integers stand in sequences, sets and records, with arithmetic over them. No
\* domain holds a negative value; the arm `Shift` computes one on the way.
EXTENDS Integers, Sequences, FiniteSets, BoundedSeq
CONSTANTS Max, Cap
Item == 0..Max
Even == {i \in Item : i % 2 = 0}
Node == [q : BSeq(Item, Cap), seen : SUBSET Item, last : Even, n : 0..(Max + 1)]
Message == [tag : {"Popped"}, item : Item] \cup [tag : {"Count"}, of : 0..(Max + 1), half : Item]
Event == [tag : {"Push"}, item : Item] \cup [tag : {"Pop"}] \cup [tag : {"Shift"}, by : Item]
           \cup [tag : {"Drop"}]
InitNode == [q |-> <<>>, seen |-> {}, last |-> 0, n |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Push" ->
         IF Len(s.q) < Cap
         THEN Quiet([s EXCEPT !.q = Append(@, e.item), !.seen = @ \cup {e.item},
                              !.n = Cardinality(s.seen \cup {e.item})])
         ELSE [node |-> s, out |-> <<[tag |-> "Count", of |-> s.n, half |-> s.n \div 2]>>]
    [] e.tag = "Pop" ->
         IF s.q = <<>>
         THEN Quiet(s)
         ELSE [node |-> [s EXCEPT !.q = Tail(@), !.last = Head(s.q) - (Head(s.q) % 2)],
               out |-> <<[tag |-> "Popped", item |-> Head(s.q)]>>]
    [] e.tag = "Shift" ->
         LET moved == s.last - e.by
         IN IF moved < 0
            THEN Quiet([s EXCEPT !.last = 0])
            ELSE IF moved \in Even THEN Quiet([s EXCEPT !.last = moved]) ELSE Quiet(s)
    [] e.tag = "Drop" -> Quiet([s EXCEPT !.seen = {i \in @ : i > s.last}, !.n = 0])
====
