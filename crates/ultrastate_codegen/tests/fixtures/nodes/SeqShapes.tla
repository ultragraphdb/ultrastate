\* SPDX-License-Identifier: Apache-2.0
---- MODULE SeqShapes ----
(* Sequences of every element type: Booleans, sets, strings, records with a function and a
   sequence, messages, functions and sequences. No expression builds a Rec, so only the filler
   of r names t's sequences. *)
EXTENDS Integers, Sequences, BoundedSeq

Two == 0..1
Level == {"lo", "hi"}
Rec == [f : [Two -> BOOLEAN], t : BSeq(0..1, 1), n : 0..1]
Node == [b : BSeq(BOOLEAN, 2), s : BSeq(SUBSET (0..2), 1), e : BSeq(Level, 1),
         r : BSeq(Rec, 1), n : 0..1, a : BSeq([Two -> 0..2], 2), w : BSeq(BSeq(0..1, 2), 2)]
Message == [tag : {"Put"}, l : 0..1]
Event == Message
NodeOut == [node : Node, out : BSeq(Message, 1)]

InitNode(p) == [b |-> <<>>, s |-> <<>>, e |-> <<>>, r |-> <<>>, n |-> 0, a |-> <<>>,
                w |-> <<>>]

Step(s, e) ==
  CASE e.tag = "Put" ->
    [node |-> [s EXCEPT !.b = IF Len(@) < 2 THEN Append(@, e.l = 1) ELSE @,
                        !.s = <<{e.l}>>,
                        !.e = <<IF e.l = 0 THEN "lo" ELSE "hi">>,
                        !.r = IF Len(@) = 1 THEN Tail(@) ELSE @,
                        !.n = IF s.r # <<>> THEN Head(s.r).n ELSE 0,
                        !.a = IF Len(@) < 2 THEN Append(@, [x \in Two |-> e.l]) ELSE @,
                        !.w = IF Len(@) < 2 THEN Append(@, <<e.l>>) ELSE @],
     out |-> IF s.b # <<>> /\ Head(s.b) THEN <<[tag |-> "Put", l |-> 1]>> ELSE <<>>]
====
