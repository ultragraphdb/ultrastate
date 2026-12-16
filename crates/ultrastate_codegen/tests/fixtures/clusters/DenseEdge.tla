\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE DenseEdge ----
(* A node whose messages' tags and fields print as names the index uses: tags whose
   constructors take the names of its methods and of a narrowing, and fields named after its
   helpers, its locals and a constructor's. One has one value, and one integers near the ends of 32
   bits, whose sequences share a struct with a node's. No expression reads a function. *)
EXTENDS Integers, Sequences, BoundedSeq
Id == 0..1
Ends == {-2147483647, 2147483647}
Far == 2147483640..2147483647
Node == [me : Id, ends : BSeq(Ends, 1)]
Message ==
       [tag : {"A"}, to : Id, s : SUBSET Id]
  \cup [tag : {"IndexA", "AtA", "AtIndex", "OfEvent"}, to : Id]
  \cup [tag : {"Index"}, to : Id, q : BSeq(Id, 2)]
  \cup [tag : {"lo-hi"}, s : SUBSET Id]
  \cup [tag : {"One"}, yes : {TRUE}, none : BSeq(Id, 0)]
  \cup [tag : {"Names"}, int_index : {2, 5}, set_index : SUBSET Id, digit : Id, int_at : {1, 4},
        set_at : Id, narrow : Id, valid : BOOLEAN, item0 : [Id -> Id]]
  \cup [tag : {"Far"}, f : BSeq(Far, 1)]
LocalEvent == [tag : {"Rest"}]
Event == LocalEvent \cup Message
NodeOut == [node : Node, out : BSeq(Message, 1)]
InitNode(p) == [me |-> p, ends |-> <<>>]
Quiet(s) == [node |-> s, out |-> <<>>]
Pass(s, e) == [node |-> s, out |-> <<e>>]
Step(s, e) ==
  CASE e.tag = "Rest" -> Quiet(s)
    [] e.tag = "A" -> Pass(s, e)
    [] e.tag = "IndexA" -> Pass(s, e)
    [] e.tag = "AtA" -> Pass(s, e)
    [] e.tag = "AtIndex" -> Pass(s, e)
    [] e.tag = "OfEvent" -> Pass(s, e)
    [] e.tag = "Index" -> Pass(s, e)
    [] e.tag = "lo-hi" -> Pass(s, e)
    [] e.tag = "One" -> Pass(s, e)
    [] e.tag = "Names" -> Pass(s, e)
    [] e.tag = "Far" -> Pass(s, e)
====
