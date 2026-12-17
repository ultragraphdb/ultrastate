--------------------------- MODULE RaftReadsFresh ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Why a confirmed read is fresh: the servers of RaftReads beside a Raft   *)
(* of which only the promises remain. No code is generated from this       *)
(* module.                                                                 *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering.                                             *)
(*                                                                         *)
(* Raft may report whatever Promised allows. Four more variables hold what *)
(* it promised and what the claim speaks of:                               *)
(* - terms: the latest term of each server's Raft, which a restart keeps;  *)
(* - commits: each commitIndex a leader reported, as <<its term, index>>;  *)
(* - asked: for each read begun, the indices committed anywhere by then,   *)
(*   as <<the leader's term, the read, index>>;                            *)
(* - answered: each read confirmed, as <<the leader's term, the read, its  *)
(*   index>>.                                                              *)
(***************************************************************************)
EXTENDS RaftReads

VARIABLES nodes, net, terms, commits, asked, answered
vars == <<nodes, net, terms, commits, asked, answered>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

\* What Raft promises when it reports term t and index i to server p.
Promised(p, t, i) ==
  \* A server's term never falls.
  /\ t >= terms[p]
  /\ i > 0 =>
       \* A majority has reached the term of a leader.
       /\ IsMajority({q \in Server : q = p \/ terms[q] >= t})
       \* A term has one leader, which leads it without a break.
       /\ (\E c \in commits : c[1] = t) => nodes[p].term = t /\ nodes[p].ready > 0
       \* A leader commits at or above all that earlier leaders ever commit.
       /\ \A c \in commits : (c[1] <= t => c[2] <= i) /\ (c[1] > t => i <= c[2])

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ terms \in [Server -> Term]
          /\ commits \subseteq Term \X Index
          /\ asked \subseteq Term \X Read \X Index
          /\ answered \subseteq Term \X Read \X Index

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ terms = [p \in Server |-> 0]
        /\ commits = {}
        /\ asked = {}
        /\ answered = {}

\* Server p goes to the node and sends the messages of Step.
Take(p, r) ==
  /\ nodes' = [nodes EXCEPT ![p] = r.node]
  /\ net' = net \cup Range(r.out)
  /\ asked' = IF r.node.sent > nodes[p].sent
              THEN asked \cup {<<r.node.term, r.node.sent, c[2]>> : c \in commits}
              ELSE asked
  /\ answered' = IF r.node.done > nodes[p].done
                 THEN answered \cup {<<r.node.term, r.node.done, r.node.index>>}
                 ELSE answered

Report(p, t, i) ==
  /\ Promised(p, t, i)
  /\ Take(p, Step(nodes[p], [tag |-> "Raft", term |-> t, ready |-> i]))
  /\ terms' = [terms EXCEPT ![p] = t]
  /\ commits' = IF i > 0 THEN commits \cup {<<t, i>>} ELSE commits

Next == \E p \in Server :
          \/ \E t \in Term, i \in Index : Report(p, t, i)
          \/ /\ \/ \E tag \in {"Ask", "Restart"} : Take(p, Step(nodes[p], [tag |-> tag]))
                \/ \E m \in net : m.to = p /\ Take(p, Step(nodes[p], m))
             /\ UNCHANGED <<terms, commits>>

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* A confirmed read began in the same term, and covers every entry that any
\* leader had committed when it began.
ReadsAreFresh ==
  \A a \in answered :
    /\ \E b \in asked : a[1] = b[1] /\ a[2] = b[2]
    /\ \A b \in asked : (a[1] = b[1] /\ a[2] = b[2]) => b[3] <= a[3]
=============================================================================
