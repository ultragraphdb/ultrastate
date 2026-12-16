\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE DenseNode ----
(* A node whose messages hold, below another field, each kind of value a dense index numbers:
   ranges with a negative and a positive lower bound, a set over a domain with a gap, {FALSE},
   and records with and without a sentinel. Sequences over different sets share a struct:
   IntSeq2 is met over Bit and then over Val, IntSeq1 over High and then over {5} and Bit. *)
EXTENDS Integers, Sequences, BoundedSeq
Id == 0..1
Bit == 0..1
Val == 0..2
Low == -2..1
High == 5..7
Gap == {2, 5}
Pair == [x : Bit, y : Val]
NoVote == [got |-> FALSE, v |-> 0]
Vote == {NoVote} \cup [got : {TRUE}, v : Bit]
Node == [me : Id, sent : BSeq(Bit, 2), got : Val, low : Low, seen : SUBSET Gap]
Message ==
       [tag : {"Range"}, to : Id, n : [Id -> Low], h : [Id -> High]]
  \cup [tag : {"Gaps"}, to : Id, s : SUBSET Gap, g : Gap]
  \cup [tag : {"Off"}, to : Id, off : {FALSE}, q : BSeq({FALSE}, 1)]
  \cup [tag : {"Pairs"}, to : Id, p : Pair, v : Vote, b : BOOLEAN]
  \cup [tag : {"Logs"}, to : Id, a : BSeq(Bit, 2), b : BSeq(Val, 2)]
  \cup [tag : {"Ones"}, to : Id, l : BSeq(High, 1), m : BSeq({5}, 1)]
  \cup [tag : {"Sets"}, to : Id, s : BSeq(SUBSET Bit, 1), t : BSeq(SUBSET Gap, 1)]
  \cup [tag : {"Nest"}, to : Id, r : BSeq(BSeq(Bit, 1), 1), f : [Id -> BSeq(Bit, 2)]]
LocalEvent == [tag : {"Grow", "Tell"}]
Event == LocalEvent \cup Message
NodeOut == [node : Node, out : BSeq(Message, 1)]
InitNode(p) == [me |-> p, sent |-> <<>>, got |-> 0, low |-> 1, seen |-> {}]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Grow" ->
         IF s.me = 0 /\ Len(s.sent) < 2
         THEN [node |-> [s EXCEPT !.sent = Append(@, 1)],
               out |-> <<[tag |-> "Logs", to |-> 1, a |-> s.sent, b |-> <<Len(s.sent) + 1>>]>>]
         ELSE Quiet(s)
    [] e.tag = "Tell" ->
         IF s.me = 0
         THEN [node |-> s,
               out |-> <<IF s.sent = <<>>
                         THEN [tag |-> "Range", to |-> 1, n |-> [x \in Id |-> x - 2],
                               h |-> [x \in Id |-> 7 - x]]
                         ELSE [tag |-> "Gaps", to |-> 1, s |-> {5}, g |-> 2]>>]
         ELSE Quiet(s)
    [] e.tag = "Logs" -> IF e.b = <<>> THEN Quiet(s) ELSE Quiet([s EXCEPT !.got = e.b[1]])
    [] e.tag = "Range" -> Quiet([s EXCEPT !.low = e.n[s.me]])
    [] e.tag = "Gaps" -> Quiet([s EXCEPT !.seen = e.s])
    [] e.tag = "Off" -> Quiet(s)
    [] e.tag = "Pairs" -> Quiet(s)
    [] e.tag = "Ones" -> Quiet(s)
    [] e.tag = "Sets" -> Quiet(s)
    [] e.tag = "Nest" -> Quiet(s)
====
