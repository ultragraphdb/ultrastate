---------------------------- MODULE ElectionNode ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A node of a leader election, written in TLA-core: the running example   *)
(* of the book.                                                            *)
(*                                                                         *)
(* A node that campaigns votes for itself and asks another for its vote.   *)
(* Each node votes for one node only. A node with the votes of a majority  *)
(* becomes leader.                                                         *)
(*                                                                         *)
(* Step(s, e) takes the node s and the event e to the next node and the    *)
(* messages it sends, at most one.                                         *)
(***************************************************************************)
EXTENDS Integers, FiniteSets

CONSTANTS N,      \* the number of nodes
          Buggy   \* TRUE: the deliberate bug, a crash forgets the vote

Id == 0..(N - 1)
NoVote == -1

Node == [me : Id,
         \* kept across a crash
         vote : Id \cup {NoVote},
         \* lost in a crash
         backers : SUBSET Id, leader : BOOLEAN]

Message == [tag : {"Ask", "Grant"}, to : Id, from : Id]
LocalEvent == [tag : {"Campaign"}, to : Id] \cup [tag : {"Win", "Crash"}]
Event == LocalEvent \cup Message

InitNode(p) == [me |-> p, vote |-> NoVote, backers |-> {}, leader |-> FALSE]

IsMajority(q) == 2 * Cardinality(q) > N

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Campaign" ->
         IF s.vote = NoVote \/ s.vote = s.me
         THEN Send([s EXCEPT !.vote = s.me, !.backers = @ \cup {s.me}],
                   [tag |-> "Ask", to |-> e.to, from |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Ask" ->
         IF s.vote = NoVote \/ s.vote = e.from
         THEN Send([s EXCEPT !.vote = e.from],
                   [tag |-> "Grant", to |-> e.from, from |-> s.me])
         ELSE Quiet(s)
    [] e.tag = "Grant" ->
         Quiet([s EXCEPT !.backers = @ \cup {e.from}])
    [] e.tag = "Win" ->
         IF IsMajority(s.backers) THEN Quiet([s EXCEPT !.leader = TRUE])
         ELSE Quiet(s)
    [] e.tag = "Crash" ->
         Quiet([s EXCEPT !.vote = IF Buggy THEN NoVote ELSE @,
                         !.backers = {}, !.leader = FALSE])
=============================================================================
