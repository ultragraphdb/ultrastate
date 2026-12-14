\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE MixedNode ----
(* A node whose types hold what the other fixtures' do not: a sparse domain, a set of strings,
   Booleans restricted to TRUE, functions, and unions inside a union. It flips its flags, tells
   another node its id, and ignores the rest. *)
EXTENDS Integers
Id == 0..1
Odd == {1, 3}
Color == {"red", "blue"}
Note == [tag : {"Hue"}, c : Color] \cup [tag : {"Count"}, n : Odd]
Mark == [tag : {"Flags"}, f : [Id -> BOOLEAN]] \cup [tag : {"Wrap"}, note : Note]
Node == [me : Id, c : Color, flags : [Id -> BOOLEAN], n : Odd, tags : [Id -> Color],
         mark : Mark, peers : [Id -> SUBSET Id]]
Message == [tag : {"Paint"}, to : Id, v : Id]
      \cup [tag : {"Tell"}, to : Id]
LocalEvent == [tag : {"Flip"}, at : Id] \cup [tag : {"Send"}, to : Id, ok : {TRUE}]
         \cup [tag : {"Pick"}, q : SUBSET Id]
Event == LocalEvent \cup Message
InitNode(p) == [me |-> p, c |-> "red", flags |-> [x \in Id |-> FALSE], n |-> 1,
                tags |-> [x \in Id |-> "red"], mark |-> [tag |-> "Wrap", note |-> [tag |-> "Count", n |-> 3]],
                peers |-> [x \in Id |-> {}]]
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Flip" -> Quiet([s EXCEPT !.flags[e.at] = ~ s.flags[e.at]])
    [] e.tag = "Send" ->
         IF e.to # s.me
         THEN [node |-> s, out |-> <<[tag |-> "Paint", to |-> e.to, v |-> s.me]>>]
         ELSE Quiet(s)
    [] e.tag = "Paint" -> Quiet([s EXCEPT !.c = IF e.v = 1 THEN "blue" ELSE "red"])
    [] e.tag = "Tell" -> Quiet(s)
    [] e.tag = "Pick" -> Quiet(s)
====
