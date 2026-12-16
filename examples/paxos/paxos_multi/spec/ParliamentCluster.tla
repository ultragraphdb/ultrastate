-------------------------- MODULE ParliamentCluster --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N legislators of ParliamentLegislator and the network between them.     *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering. A crash is the legislator's Forget.         *)
(*                                                                         *)
(* votes is a history variable, the paper's B for every decree number:    *)
(* votes[p][k] holds the votes p cast for number k, as <<ballot, decree>>. *)
(* A legislator keeps only his last vote; Voting needs all of them.        *)
(***************************************************************************)
EXTENDS ParliamentLegislator, Sequences

VARIABLES nodes, net, votes
vars == <<nodes, net, votes>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

\* A decree other than the olive-day decree (section 3.1).
IsImportant(d) == d # NoDecree /\ d # OliveDay

\* The numbers for which a step from node s to node t proposes an important
\* decree that B3 does not fix: a new decree, proposed (section 3.2.1).
Proposed(s, t) == {k \in Number : /\ s.decree[k] = NoDecree
                                  /\ IsImportant(t.decree[k])
                                  /\ s.maxVote[k].dec = NoDecree}

TypeOK == /\ nodes \in [Legislator -> Node]
          /\ net \subseteq Message
          /\ votes \in [Legislator -> [Number -> SUBSET (Ballot \X Decree)]]

Init == /\ nodes = [p \in Legislator |-> InitNode(p)]
        /\ net = {}
        /\ votes = [p \in Legislator |-> [k \in Number |-> {}]]

\* Legislator p takes event e, when that changes his state or sends a
\* message not yet in net. A step that changes nothing is left out: it adds
\* no state, and every property checked here allows stuttering.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ votes' = IF /\ r.node.prevBal = nodes[p].prevBal
                     /\ r.node.prevDec = nodes[p].prevDec
                  THEN votes
                  ELSE [votes EXCEPT ![p] =
                          [k \in Number |->
                             IF \/ r.node.prevBal[k] # nodes[p].prevBal[k]
                                \/ r.node.prevDec[k] # nodes[p].prevDec[k]
                             THEN votes[p][k] \cup {<<r.node.prevBal[k], r.node.prevDec[k]>>}
                             ELSE votes[p][k]]]

Next == \E p \in Legislator :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims.                                                             *)
(***************************************************************************)

\* Sections 1.2 and 3.1: no two ledgers hold different decrees under one
\* decree number.
Consistent == \A p, q \in Legislator, i \in Number :
                (nodes[p].outcome[i] # NoDecree /\ nodes[q].outcome[i] # NoDecree)
                  => nodes[p].outcome[i] = nodes[q].outcome[i]

\* The votes cast for decree number i, as Voting's <<ballot, decree>>.
VotesAt(i) == [p \in Legislator |-> votes[p][i]]

Quorum == {Q \in SUBSET Legislator : IsMajority(Q)}

\* A quorum voted for decree d under number i in ballot b.
ChosenIn(i, b, d) == \E Q \in Quorum : \A p \in Q : <<b, d>> \in votes[p][i]

\* The decrees chosen under number i: Voting's chosen for that number.
Chosen(i) == {d \in Decree : \E b \in Ballot : ChosenIn(i, b, d)}

\* A written decree is one its decree number's votes chose.
OutcomeChosen == \A p \in Legislator, i \in Number :
                   nodes[p].outcome[i] # NoDecree => nodes[p].outcome[i] \in Chosen(i)

\* Section 3.2.1 as stated: "If decrees A and B are important and decree A
\* was passed before decree B was proposed, then A has a lower decree number
\* than B." A decree is passed when it is first written in a ledger. A step
\* that proposes a new important decree B for k does so while every other
\* important decree in a ledger has a number below k; B in a ledger under k
\* is the same decree. A president still polling an old ballot breaks it.
OrderingAsStated ==
  [][\A p \in Legislator : \A k \in Proposed(nodes[p], nodes'[p]) :
       \A q \in Legislator, i \in Number :
         LET a == nodes[q].outcome[i]
         IN  (IsImportant(a) /\ ~ (i = k /\ a = nodes'[p].decree[k])) => i < k]_vars

\* Section 3.2.1, as the protocol keeps it: while a president polls a new
\* important decree under number k in ballot b, no important decree is
\* chosen under a number at or above k in a ballot below b. A decree passed
\* before ballot b began was chosen in a ballot below b, so it has a lower
\* number than any new important decree that ballot proposes.
Ordering ==
  \A p \in Legislator, k \in Number :
    LET s == nodes[p]
    IN  (/\ s.status = "polling"
         /\ IsImportant(s.decree[k])
         /\ s.maxVote[k].dec = NoDecree)
        => \A i \in Number, c \in Ballot, d \in Decree :
             (i >= k /\ c < s.lastTried /\ IsImportant(d)) => ~ ChosenIn(i, c, d)

\* Section 3.2.1 within one ballot: a president proposes a new important
\* decree under a number above that of every important decree he proposed
\* before in this ballot, so above that of every one it passed.
OrderingInBallot ==
  [][\A p \in Legislator : \A k \in Proposed(nodes[p], nodes'[p]) :
       \A i \in Number : IsImportant(nodes[p].decree[i]) => i < k]_vars
=============================================================================
