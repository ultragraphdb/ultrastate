\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE RichNode ----
(* A node whose messages carry Booleans, a set, functions, sets of strings, integers of one
   value and of a domain with gaps, a record with a sentinel, and sequences of integers and of
   records. Node 0 grows its
   log, raises its flag and asks; each step tells node 1, which takes what it is told. Mark is
   called with identities only, in a model whose integers reach -1; a set map collects the
   parities of a log. *)
EXTENDS Integers, Sequences, BoundedSeq
Id == 0..1
NoId == -1
OptId == Id \cup {NoId}
Val == 0..2
Odd == {1, 3}
Color == {"red", "blue"}
Kind == {"only"}
Entry == [t : 0..1, v : Val]
NoSlot == [b |-> -1, w |-> -1]
Slot == {NoSlot} \cup [b : {1}, w : Val]
Node == [me : Id, from : OptId, flag : BOOLEAN, seen : SUBSET Id, log : BSeq(Val, 2),
         last : Val, odd : Odd, slot : Slot]
Message ==
       [tag : {"Ask"}, to : Id, ok : BOOLEAN, q : SUBSET Id, s : Slot, one : {1}, yes : {TRUE},
        k : Kind]
  \cup [tag : {"Tell"}, to : Id, f : [Id -> Val], c : Color, g : [Id -> BOOLEAN]]
  \cup [tag : {"Log"}, to : Id, l : BSeq(Val, 2), e : BSeq(Entry, 1), n : Odd]
LocalEvent == [tag : {"Grow", "Flip", "Query"}]
Event == LocalEvent \cup Message
NodeOut == [node : Node, out : BSeq(Message, 1)]
InitNode(p) == [me |-> p, from |-> NoId, flag |-> FALSE, seen |-> {}, log |-> <<>>,
                last |-> 0, odd |-> 1, slot |-> NoSlot]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]
Mark(i) == {i}
Step(s, e) ==
  CASE e.tag = "Grow" ->
         IF s.me = 0 /\ Len(s.log) < 2
         THEN Send([s EXCEPT !.log = Append(@, Len(s.log))],
                   [tag |-> "Log", to |-> 1, l |-> Append(s.log, Len(s.log)),
                    e |-> IF s.flag THEN <<[t |-> 1, v |-> Len(s.log)]>> ELSE <<>>,
                    n |-> IF s.flag THEN 3 ELSE 1])
         ELSE Quiet(s)
    [] e.tag = "Flip" ->
         IF s.me = 0 /\ ~ s.flag
         THEN Send([s EXCEPT !.flag = TRUE],
                   [tag |-> "Tell", to |-> 1, f |-> [x \in Id |-> Len(s.log)], c |-> "blue",
                    g |-> [x \in Id |-> x = s.me]])
         ELSE Quiet(s)
    [] e.tag = "Query" ->
         IF s.me = 0
         THEN Send(s, [tag |-> "Ask", to |-> 1, ok |-> s.flag, q |-> Mark(s.me),
                       s |-> IF s.flag THEN [b |-> 1, w |-> Len(s.log)] ELSE NoSlot,
                       one |-> 1, yes |-> TRUE, k |-> "only"])
         ELSE Quiet(s)
    [] e.tag = "Ask" ->
         Quiet([s EXCEPT !.flag = e.ok, !.seen = @ \cup e.q, !.slot = e.s, !.from = 0])
    [] e.tag = "Tell" ->
         IF e.c = "blue" /\ ~ e.g[s.me] THEN Quiet([s EXCEPT !.last = e.f[s.me]]) ELSE Quiet(s)
    [] e.tag = "Log" ->
         IF Len(e.l) > Len(s.log)
         THEN Quiet([s EXCEPT !.log = e.l, !.odd = e.n,
                              !.seen = {e.l[k] % 2 : k \in 1..Len(e.l)},
                              !.last = IF e.e = <<>> THEN @ ELSE e.e[1].v])
         ELSE Quiet(s)
====
