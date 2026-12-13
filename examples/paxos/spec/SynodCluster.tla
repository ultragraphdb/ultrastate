---------------------------- MODULE SynodCluster ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N priests of SynodPriest and the network between them.                  *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering. A crash is the priest's Forget.             *)
(*                                                                         *)
(* votes is a history variable, the paper's B: the votes each priest       *)
(* cast. A priest keeps only his last vote; Voting needs all of them.      *)
(***************************************************************************)
EXTENDS SynodPriest, Sequences

VARIABLES nodes, net, votes
vars == <<nodes, net, votes>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

TypeOK == /\ nodes \in [Priest -> Node]
          /\ net \subseteq Message
          /\ votes \in [Priest -> SUBSET (Ballot \X Decree)]

Init == /\ nodes = [p \in Priest |-> InitNode(p)]
        /\ net = {}
        /\ votes = [p \in Priest |-> {}]

\* Priest p takes event e, when that changes his state or sends a message
\* not yet in net. A step that changes nothing is left out: it adds no state,
\* and every property checked here allows stuttering.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ votes' = IF r.node.prevBal # nodes[p].prevBal
                  THEN [votes EXCEPT ![p] = @ \cup {<<r.node.prevBal, r.node.prevDec>>}]
                  ELSE votes

Next == \E p \in Priest :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims.                                                             *)
(***************************************************************************)

\* Appendix A2: two written outcomes are equal.
Consistent == \A p, q \in Priest :
                (nodes[p].outcome # NoDecree /\ nodes[q].outcome # NoDecree)
                  => nodes[p].outcome = nodes[q].outcome

\* The cluster refines Lamport's Voting: a priest's nextBal is Voting's
\* maxBal, and his cast votes are Voting's votes.
V == INSTANCE Voting WITH Value <- Decree, Acceptor <- Priest,
       Quorum <- {Q \in SUBSET Priest : IsMajority(Q)},
       votes <- votes, maxBal <- [p \in Priest |-> nodes[p].nextBal]

VotingSpec == V!Spec

\* A written outcome is a decree Voting has chosen.
OutcomeChosen == \A p \in Priest :
                   nodes[p].outcome # NoDecree => nodes[p].outcome \in V!chosen
=============================================================================
